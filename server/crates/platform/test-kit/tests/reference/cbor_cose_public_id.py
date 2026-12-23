#!/usr/bin/env python3
"""Independent reference generator for the PF-M2 test-vector families.

Generates (or checks, with ``--check``) the three families owned by PF-T04
(``ums-crypto``) and PF-T05 (``ums-public-id``):

  * contracts/test-vectors/cbor-deterministic/cases.json
  * contracts/test-vectors/cose-sign1/cases.json
  * contracts/test-vectors/public-id/cases.json

Sources:
  * SAD v3.2 §6.5 (sync item deterministic CBOR + COSE_Sign1 ES256), §12.3
    rule 3 (AC-039 public identifier), §15.10 (TD-07 non-rotatable key).
  * RFC 8949 §4.2.1 core deterministic CBOR encoding (shortest-form arguments,
    definite lengths, map keys sorted bytewise by encoded key, shortest-exact
    floats, canonical NaN 0xf97e00).
  * RFC 9052 COSE_Sign1 (CBOR tag 18, ES256 alg -7), RFC 7638 JWK thumbprint
    (jkt) as ``kid``.
  * DEC-08 (approved 2026-12-16: hmac8) and the product-owner wire-format
    decision of 2026-12-23
    (docs/where_we_are/others/decisions/public-id-wire-format-2026-12-23.md):
    base32 13-char MAC encoding, raw 16+16-byte HMAC input, 41-char id.
  * DEC-PF-01 / ADR-39: independent reference stack (Python cryptography and
    pycose) different from the Rust implementation under test.

TEST-ONLY KEYS: every key constant in this file is a fixed, public test
fixture. None of them may be used in production; production keys live in
OpenBao (SAD §15.10).

Dependencies: Python standard library + ``cryptography``. ``cbor2`` is an
optional cross-check for non-map encodings only (its ``canonical=True`` uses
the length-first map ordering of RFC 8949 §4.2.3, not the §4.2.1 bytewise
ordering required by these vectors). ``pycose`` is not imported here; it is
used only for an optional external verification of the COSE vectors.

Usage:
  python cbor_cose_public_id.py --contracts <repo>/contracts/test-vectors
  python cbor_cose_public_id.py --contracts <repo>/contracts/test-vectors --check
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import hmac
import importlib.metadata
import json
import math
import struct
import sys
import uuid
from pathlib import Path
from typing import Any

from cryptography.hazmat.primitives import hashes
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.asymmetric.utils import (
    decode_dss_signature,
    encode_dss_signature,
)

# ---------------------------------------------------------------------------
# Reference environment record (printed on every run)
# ---------------------------------------------------------------------------

PYTHON_VERSION = sys.version.split()[0]
CRYPTOGRAPHY_VERSION = importlib.metadata.version("cryptography")


def _optional_dist_version(name: str) -> str | None:
    try:
        return importlib.metadata.version(name)
    except importlib.metadata.PackageNotFoundError:
        return None


CBOR2_VERSION = _optional_dist_version("cbor2")
PYCOSE_VERSION = _optional_dist_version("pycose")

try:  # optional cross-check only
    import cbor2  # type: ignore
except Exception:  # pragma: no cover - optional dependency
    cbor2 = None

REFERENCE_IMPL = "server/crates/platform/test-kit/tests/reference/cbor_cose_public_id.py"


def environment_versions() -> dict[str, str | None]:
    return {
        "python": PYTHON_VERSION,
        "cryptography": CRYPTOGRAPHY_VERSION,
        "cbor2": CBOR2_VERSION,
        "pycose": PYCOSE_VERSION,
    }


# ---------------------------------------------------------------------------
# Deterministic CBOR (RFC 8949 §4.2.1 core deterministic encoding)
# ---------------------------------------------------------------------------


class CborTag:
    """A CBOR tagged item (major type 6)."""

    __slots__ = ("tag", "value")

    def __init__(self, tag: int, value: Any) -> None:
        self.tag = tag
        self.value = value


class CborMap:
    """A CBOR map as an ordered list of pairs.

    Python dicts cannot carry array keys (RFC 8949 §4.2.1's example includes
    ``[100]`` and ``[-1]`` as map keys), so maps are represented explicitly.
    """

    __slots__ = ("pairs",)

    def __init__(self, pairs: list[tuple[Any, Any]] | None = None) -> None:
        self.pairs = list(pairs or [])


def _cbor_head(major: int, arg: int) -> bytes:
    """Shortest-form CBOR head for ``major`` and non-negative ``arg``."""
    if arg < 0 or arg > 0xFFFFFFFFFFFFFFFF:
        raise ValueError(f"CBOR argument out of 64-bit range: {arg}")
    prefix = major << 5
    if arg < 24:
        return bytes([prefix | arg])
    if arg <= 0xFF:
        return bytes([prefix | 24, arg])
    if arg <= 0xFFFF:
        return bytes([prefix | 25]) + arg.to_bytes(2, "big")
    if arg <= 0xFFFFFFFF:
        return bytes([prefix | 26]) + arg.to_bytes(4, "big")
    return bytes([prefix | 27]) + arg.to_bytes(8, "big")


def _encode_float(value: float) -> bytes:
    """RFC 8949 §4.2.1 preferred (shortest exact) floating-point encoding.

    Binary16 is used when it round-trips bit-for-bit, else binary32 when it
    round-trips bit-for-bit, else binary64. Comparison uses the binary64 bit
    pattern so ``-0.0`` keeps its sign. Any NaN encodes as canonical NaN
    ``f97e00``; infinities are exact in binary16 (``f97c00`` / ``f9fc00``).
    """
    if math.isnan(value):
        return bytes.fromhex("f97e00")
    original = struct.pack(">d", value)
    for fmt, prefix in ((">e", b"\xf9"), (">f", b"\xfa")):
        try:
            packed = struct.pack(fmt, value)
        except (OverflowError, struct.error):
            continue
        unpacked = struct.unpack(fmt, packed)[0]
        if struct.pack(">d", unpacked) == original:
            return prefix + packed
    return b"\xfb" + original


def encode_cbor(value: Any, *, sort_maps: bool = True) -> bytes:
    """Encode ``value`` using RFC 8949 §4.2.1 core deterministic encoding.

    ``sort_maps=False`` is used only to build deliberately unsorted *input*
    fixtures; expected outputs always use the default sorted encoding.
    """
    if isinstance(value, bool):  # before int: bool is a subclass of int
        return b"\xf5" if value else b"\xf4"
    if value is None:
        return b"\xf6"
    if isinstance(value, int):
        if value >= 0:
            return _cbor_head(0, value)
        return _cbor_head(1, -1 - value)
    if isinstance(value, float):
        return _encode_float(value)
    if isinstance(value, (bytes, bytearray)):
        data = bytes(value)
        return _cbor_head(2, len(data)) + data
    if isinstance(value, str):
        data = value.encode("utf-8")
        return _cbor_head(3, len(data)) + data
    if isinstance(value, list):
        return _cbor_head(4, len(value)) + b"".join(
            encode_cbor(item, sort_maps=sort_maps) for item in value
        )
    if isinstance(value, CborMap):
        encoded = [
            (
                encode_cbor(key, sort_maps=sort_maps),
                encode_cbor(val, sort_maps=sort_maps),
            )
            for key, val in value.pairs
        ]
        if sort_maps:
            # RFC 8949 §4.2.1: bytewise lexicographic order of the encoded keys.
            encoded.sort(key=lambda pair: pair[0])
        return _cbor_head(5, len(encoded)) + b"".join(
            key_bytes + val_bytes for key_bytes, val_bytes in encoded
        )
    if isinstance(value, CborTag):
        return _cbor_head(6, value.tag) + encode_cbor(
            value.value, sort_maps=sort_maps
        )
    raise TypeError(f"unsupported CBOR value: {type(value)!r}")


def _read_arg(buf: bytes, pos: int, ai: int) -> tuple[int | None, int]:
    """Read a CBOR argument; returns (None, pos) for the indefinite marker 31."""
    if ai < 24:
        return ai, pos
    if ai == 24:
        return buf[pos], pos + 1
    if ai == 25:
        return int.from_bytes(buf[pos : pos + 2], "big"), pos + 2
    if ai == 26:
        return int.from_bytes(buf[pos : pos + 4], "big"), pos + 4
    if ai == 27:
        return int.from_bytes(buf[pos : pos + 8], "big"), pos + 8
    if ai == 31:
        return None, pos
    raise ValueError(f"reserved additional information {ai}")


def _decode_at(buf: bytes, pos: int) -> tuple[Any, int]:
    """Decode one CBOR item, tolerating non-minimal and indefinite inputs."""
    if pos >= len(buf):
        raise ValueError("truncated CBOR")
    initial = buf[pos]
    pos += 1
    major = initial >> 5
    ai = initial & 0x1F

    if major == 7:
        if ai == 20:
            return False, pos
        if ai == 21:
            return True, pos
        if ai == 22:
            return None, pos
        if ai == 25:
            return struct.unpack(">e", buf[pos : pos + 2])[0], pos + 2
        if ai == 26:
            return struct.unpack(">f", buf[pos : pos + 4])[0], pos + 4
        if ai == 27:
            return struct.unpack(">d", buf[pos : pos + 8])[0], pos + 8
        # Other simple values are not used by these fixtures.
        raise ValueError(f"unsupported CBOR simple value {ai}")

    if major in (0, 1):
        arg, pos = _read_arg(buf, pos, ai)
        if arg is None:
            raise ValueError("indefinite integer is invalid")
        return (arg if major == 0 else -1 - arg), pos

    if major in (2, 3):
        arg, pos = _read_arg(buf, pos, ai)
        if arg is None:
            chunks: list[bytes] = []
            while True:
                if pos >= len(buf):
                    raise ValueError("truncated indefinite string")
                if buf[pos] == 0xFF:
                    return (b"".join(chunks) if major == 2 else b"".join(chunks).decode("utf-8")), pos + 1
                chunk, pos = _decode_at(buf, pos)
                if major == 2:
                    chunks.append(bytes(chunk))
                else:
                    chunks.append(chunk.encode("utf-8"))
        chunk = buf[pos : pos + arg]
        if len(chunk) != arg:
            raise ValueError("truncated definite string")
        pos += arg
        return (chunk if major == 2 else chunk.decode("utf-8")), pos

    if major == 4:
        arg, pos = _read_arg(buf, pos, ai)
        items: list[Any] = []
        if arg is None:
            while True:
                if pos >= len(buf):
                    raise ValueError("truncated indefinite array")
                if buf[pos] == 0xFF:
                    return items, pos + 1
                item, pos = _decode_at(buf, pos)
                items.append(item)
        for _ in range(arg):
            item, pos = _decode_at(buf, pos)
            items.append(item)
        return items, pos

    if major == 5:
        arg, pos = _read_arg(buf, pos, ai)
        pairs: list[tuple[Any, Any]] = []
        if arg is None:
            while True:
                if pos >= len(buf):
                    raise ValueError("truncated indefinite map")
                if buf[pos] == 0xFF:
                    return CborMap(pairs), pos + 1
                key, pos = _decode_at(buf, pos)
                val, pos = _decode_at(buf, pos)
                pairs.append((key, val))
        for _ in range(arg):
            key, pos = _decode_at(buf, pos)
            val, pos = _decode_at(buf, pos)
            pairs.append((key, val))
        return CborMap(pairs), pos

    if major == 6:
        arg, pos = _read_arg(buf, pos, ai)
        if arg is None:
            raise ValueError("indefinite tag is invalid")
        inner, pos = _decode_at(buf, pos)
        return CborTag(arg, inner), pos

    raise ValueError(f"unknown major type {major}")


def decode_cbor(data: bytes) -> Any:
    value, pos = _decode_at(data, 0)
    if pos != len(data):
        raise ValueError(f"trailing bytes after CBOR item: {len(data) - pos}")
    return value


def _contains_map(value: Any) -> bool:
    if isinstance(value, CborMap):
        return True
    if isinstance(value, list):
        return any(_contains_map(item) for item in value)
    if isinstance(value, CborTag):
        return _contains_map(value.value)
    return False


# ---------------------------------------------------------------------------
# cbor-deterministic family
# ---------------------------------------------------------------------------


def _cbor_case(
    case_id: str,
    input_bytes: bytes,
    why: str,
) -> dict[str, Any]:
    value = decode_cbor(input_bytes)
    expected = encode_cbor(value)
    # Optional cbor2 cross-check for non-map values. Map ordering is skipped
    # because cbor2 canonical=True implements RFC 8949 §4.2.3 length-first
    # ordering, not the §4.2.1 bytewise ordering required here.
    if cbor2 is not None and not _contains_map(value):
        plain = cbor2.loads(expected)
        reencoded = cbor2.dumps(plain, canonical=True)
        if reencoded != expected:
            raise RuntimeError(
                f"cbor2 cross-check drifted for {case_id}: "
                f"{reencoded.hex()} != {expected.hex()}"
            )
    return {
        "id": case_id,
        "input_cbor_hex": input_bytes.hex(),
        "expect": {"cbor_hex": expected.hex()},
        "why": why,
    }


def build_cbor_family() -> dict[str, Any]:
    # RFC 8949 §4.2.1 example map keys in the published sorted order:
    # 10, 100, -1, "z", "aa", [100], [-1], false. Input is scrambled.
    rfc_map = CborMap(
        [
            (False, "false"),
            ([-1], "minus-one-array"),
            ("aa", "aa"),
            (100, "hundred"),
            ("z", "z"),
            (10, "ten"),
            ([100], "hundred-array"),
            (-1, "minus-one"),
        ]
    )
    rfc_map_input = encode_cbor(rfc_map, sort_maps=False)

    int_boundaries = [
        0,
        23,
        24,
        255,
        256,
        65535,
        65536,
        4294967295,
        4294967296,
        18446744073709551615,
        -1,
        -24,
        -25,
        -256,
        -257,
        -65536,
        -65537,
        -4294967296,
        -4294967297,
        -9223372036854775808,
    ]

    text_24 = "abcdefghijklmnopqrstuvwx"  # 24 bytes
    text_256 = "a" * 256
    bytes_24 = bytes(range(24))
    bytes_256 = bytes(range(256))
    strings = [
        "",
        "a",
        "z",
        "aa",
        "ü",
        "水",
        "مرحبا",
        text_24,
        text_256,
        b"",
        b"\x00",
        b"\x01\x02\x03",
        bytes_24,
        bytes_256,
    ]

    nested_unsorted = CborMap(
        [
            (
                "z",
                CborMap(
                    [
                        (2, "two"),
                        (1, "one"),
                        ("b", False),
                        ("a", True),
                    ]
                ),
            ),
            (
                10,
                [
                    CborMap([("y", 1), ("x", 2)]),
                    CborMap([(3, None), (-1, [1, 2])]),
                ],
            ),
            (-1, "neg"),
            (b"key", CborMap([("inner", 1)])),
        ]
    )
    nested_input = encode_cbor(nested_unsorted, sort_maps=False)

    # Floats enter as binary64 (0xfb) so the encoder must shorten them.
    float_bits = [
        "0000000000000000",  # 0.0
        "8000000000000000",  # -0.0
        "3ff8000000000000",  # 1.5
        struct.pack(">d", 1000000.5).hex(),
        struct.pack(">d", 1.1).hex(),
        struct.pack(">d", 65504.0).hex(),
        "7ff0000000000000",  # +Infinity
        "fff0000000000000",  # -Infinity
        "fff8000000000001",  # negative NaN with a non-zero payload
    ]
    float_input = _cbor_head(4, len(float_bits)) + b"".join(
        b"\xfb" + bytes.fromhex(bits) for bits in float_bits
    )

    cases = [
        _cbor_case(
            "cbor-rfc8949-map-key-order",
            rfc_map_input,
            "RFC 8949 §4.2.1 example keys must sort bytewise by encoded key "
            "(10, 100, -1, 'z', 'aa', [100], [-1], false); catches "
            "length-first ordering (RFC 8949 §4.2.3) and insertion order.",
        ),
        _cbor_case(
            "cbor-int-shortest",
            encode_cbor(int_boundaries),
            "Every integer boundary must use the shortest head (inline 0..23, "
            "uint8, uint16, uint32, uint64) for both major type 0 and 1.",
        ),
        _cbor_case(
            "cbor-nonminimal-int-input",
            bytes.fromhex("1817"),
            "Non-minimal 23 encoded with uint8 (18 17) re-encodes as 17.",
        ),
        _cbor_case(
            "cbor-nonminimal-int-input-uint16",
            bytes.fromhex("190018"),
            "Non-minimal 24 encoded with uint16 (19 00 18) re-encodes as 18 18.",
        ),
        _cbor_case(
            "cbor-indefinite-array-input",
            bytes.fromhex("9f0102ff"),
            "Indefinite-length array input must re-encode with a definite "
            "length (82 01 02).",
        ),
        _cbor_case(
            "cbor-strings-utf8",
            encode_cbor(strings),
            "UTF-8 text and byte strings at the 0/23/24/255/256 length "
            "boundaries must use shortest definite heads and preserve bytes.",
        ),
        _cbor_case(
            "cbor-map-nested-unsorted",
            nested_input,
            "Nested maps with unsorted mixed-type keys (text, uint, negative "
            "int, bytes) must sort recursively.",
        ),
        _cbor_case(
            "cbor-empty-containers",
            encode_cbor([[], CborMap(), b"", ""]),
            "Empty array, map, byte string and text string encode as 80 a0 40 60.",
        ),
        _cbor_case(
            "cbor-bool-null",
            encode_cbor([False, True, None]),
            "Simple values encode as f4 (false), f5 (true), f6 (null).",
        ),
        _cbor_case(
            "cbor-float-shortest",
            float_input,
            "Floats enter as binary64 (fb) and must shrink to the shortest "
            "exact form: 0.0->f90000, -0.0->f98000, 1.5->f93e00, "
            "1000000.5->fa49742408, 1.1->fb3ff199999999999a, 65504.0->f97bff, "
            "+Inf->f97c00, -Inf->f9fc00, NaN->f97e00.",
        ),
        _cbor_case(
            "cbor-tag-canonical",
            encode_cbor(CborTag(18, [1, 2])),
            "A tagged value keeps its tag and canonicalises its content "
            "(tag 18 + [1, 2] = d2 82 01 02).",
        ),
    ]

    # Hard assertions on the values the task pins explicitly.
    assert cases[0]["expect"]["cbor_hex"].startswith(
        "a80a"  # key 10 (0a) first
    )
    assert cases[2]["expect"]["cbor_hex"] == "17"
    assert cases[3]["expect"]["cbor_hex"] == "1818"
    assert cases[4]["expect"]["cbor_hex"] == "820102"
    assert cases[10]["expect"]["cbor_hex"] == "d2820102"
    # Float expected tail, in the same order as `float_bits`.
    float_expected = [
        "f90000",
        "f98000",
        "f93e00",
        "fa49742408",
        "fb3ff199999999999a",
        "f97bff",
        "f97c00",
        "f9fc00",
        "f97e00",
    ]
    assert cases[9]["expect"]["cbor_hex"] == "89" + "".join(float_expected)

    tools = [f"Python {PYTHON_VERSION}"]
    if cbor2 is not None:
        tools.append(
            f"cbor2 {CBOR2_VERSION} (optional cross-check, non-map values only)"
        )

    return {
        "family": "cbor-deterministic",
        "implemented": True,
        "decisions_pending": [],
        "source": (
            "SAD v3.2 §6.5 (sync item uses deterministic CBOR, RFC 8949 §4.2); "
            "RFC 8949 §4.2.1 core deterministic encoding; DEC-PF-01 / ADR-39 "
            "independent reference stack; PF plan CRY-01/CRY-02."
        ),
        "rule": (
            "RFC 8949 §4.2.1 core deterministic encoding: shortest-form "
            "arguments, definite lengths only, map keys sorted in bytewise "
            "lexicographic order of their deterministically encoded keys, and "
            "the shortest exact floating-point width (binary16, else binary32, "
            "else binary64; canonical NaN f97e00; -0.0 remains f98000). Inputs "
            "may be non-canonical; the expected value is the encoding of the "
            "decoded value."
        ),
        "reference": {
            "implementation": REFERENCE_IMPL,
            "tools": tools,
        },
        "cases": cases,
    }


# ---------------------------------------------------------------------------
# cose-sign1 family (RFC 9052 COSE_Sign1, ES256, deterministic CBOR)
# ---------------------------------------------------------------------------

# TEST-ONLY fixed P-256 private scalars. Public fixtures; never use in
# production. Both scalars are below the P-256 group order.
TEST_ONLY_COSE_KEY1_D_HEX = (
    "1f1e1d1c1b1a191817161514131211100f0e0d0c0b0a09080706050403020100"
)
TEST_ONLY_COSE_KEY2_D_HEX = (
    "2f2e2d2c2b2a292827262524232221201f1e1d1c1b1a19181716151413121110"
)

# NIST P-256 group order (FIPS 186-4) used only to normalize s to low-S.
P256_ORDER = 0xFFFFFFFF00000000FFFFFFFFFFFFFFFFBCE6FAADA7179E84F3B9CAC2FC632551


def _b64url_nopad(data: bytes) -> str:
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode("ascii")


def _load_p256(priv_hex: str) -> tuple[ec.EllipticCurvePrivateKey, bytes, bytes]:
    scalar = int(priv_hex, 16)
    if not 1 <= scalar < P256_ORDER:
        raise ValueError("test key scalar is outside P-256 range")
    private = ec.derive_private_key(scalar, ec.SECP256R1())
    numbers = private.public_key().public_numbers()
    return (
        private,
        numbers.x.to_bytes(32, "big"),
        numbers.y.to_bytes(32, "big"),
    )


def _jwk_thumbprint(x: bytes, y: bytes) -> str:
    """RFC 7638 SHA-256 JWK thumbprint (jkt) for an EC P-256 public key."""
    # Required members for EC keys are crv, kty, x, y, in lexicographic order,
    # with no whitespace.
    jwk_json = json.dumps(
        {
            "crv": "P-256",
            "kty": "EC",
            "x": _b64url_nopad(x),
            "y": _b64url_nopad(y),
        },
        separators=(",", ":"),
        sort_keys=True,
    ).encode("ascii")
    return _b64url_nopad(hashlib.sha256(jwk_json).digest())


def _sign_es256_low_s(private: ec.EllipticCurvePrivateKey, message: bytes) -> bytes:
    """ES256 signature as raw 64-byte r||s with s normalized to low-S.

    ``deterministic_signing=True`` selects RFC 6979 so regenerating the
    vectors is reproducible. Low-S normalization (s = min(s, n - s)) keeps the
    signature valid under ECDSA verification.
    """
    der = private.sign(
        message,
        ec.ECDSA(hashes.SHA256(), deterministic_signing=True),
    )
    r, s = decode_dss_signature(der)
    if s > P256_ORDER // 2:
        s = P256_ORDER - s
    signature = r.to_bytes(32, "big") + s.to_bytes(32, "big")
    # Reference self-check: the normalized signature verifies.
    private.public_key().verify(
        encode_dss_signature(r, s),
        message,
        ec.ECDSA(hashes.SHA256()),
    )
    return signature


def _cose_sign1(
    private: ec.EllipticCurvePrivateKey,
    payload: bytes,
    *,
    alg: int | None,
    kid: str,
) -> bytes:
    """Build a tagged COSE_Sign1 (tag 18) with canonical CBOR encoding."""
    header_pairs: list[tuple[Any, Any]] = []
    if alg is not None:
        header_pairs.append((1, alg))
    # RFC 9052 §3.1: the kid header parameter is a bstr. The value is the
    # ASCII bytes of the base64url JWK thumbprint (jkt).
    header_pairs.append((4, kid.encode("ascii")))
    protected = encode_cbor(CborMap(header_pairs))
    sig_structure = encode_cbor(["Signature1", protected, b"", payload])
    signature = _sign_es256_low_s(private, sig_structure)
    cose_sign1 = CborTag(
        18,
        [protected, CborMap(), payload, signature],
    )
    return encode_cbor(cose_sign1)


def _cose_case(
    case_id: str,
    message: bytes,
    public_key: dict[str, str],
    expected_kid: str,
    expect: dict[str, str],
    why: str,
) -> dict[str, Any]:
    return {
        "id": case_id,
        "message_hex": message.hex(),
        "public_key": public_key,
        "expected_kid": expected_kid,
        "expect": expect,
        "why": why,
    }


def build_cose_family() -> dict[str, Any]:
    key1, x1, y1 = _load_p256(TEST_ONLY_COSE_KEY1_D_HEX)
    key2, x2, y2 = _load_p256(TEST_ONLY_COSE_KEY2_D_HEX)
    kid1 = _jwk_thumbprint(x1, y1)
    kid2 = _jwk_thumbprint(x2, y2)
    assert kid1 != kid2

    pub1 = {"x_hex": x1.hex(), "y_hex": y1.hex()}
    pub2 = {"x_hex": x2.hex(), "y_hex": y2.hex()}

    # Deterministic CBOR sync payloads per contracts/sync/sync-item.cddl.
    paper_pairs: list[tuple[Any, Any]] = [
        ("op_id", "019a6f0b-7c31-7d2e-9b41-3f2c8a5d7001"),
        ("op_type", "answer.upsert"),
        ("op_version", 2),
        ("tenant_id", "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6104"),
        ("paper_id", "019a6f0b-7c31-7d2e-9b41-3f2c8a5d8001"),
        ("client_monotonic_ms", 123456),
        ("boot_count", 3),
        ("prev_hash", bytes(range(32))),
    ]
    session_pairs: list[tuple[Any, Any]] = [
        ("op_id", "019a6f0b-7c31-7d2e-9b41-3f2c8a5d7002"),
        ("op_type", "session.heartbeat"),
        ("op_version", 2),
        ("tenant_id", "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6104"),
        ("session_id", "019a6f0b-7c31-7d2e-9b41-3f2c8a5d8101"),
        ("client_monotonic_ms", 9876543210),
        ("boot_count", 7),
        ("prev_hash", bytes(range(0x20, 0x40))),
    ]
    paper_payload = encode_cbor(CborMap(paper_pairs))
    session_payload = encode_cbor(CborMap(session_pairs))

    paper_message = _cose_sign1(key1, paper_payload, alg=-7, kid=kid1)
    session_message = _cose_sign1(key1, session_payload, alg=-7, kid=kid1)

    # Tampered signature: flip the last signature byte.
    tampered_sig = paper_message[:-1] + bytes([paper_message[-1] ^ 0x01])

    # Tampered payload: flip one byte inside the payload bstr content, keeping
    # the original signature bytes. Decode/re-encode is canonical so only the
    # payload byte changes.
    decoded = decode_cbor(paper_message)
    assert isinstance(decoded, CborTag) and decoded.tag == 18
    outer = decoded.value
    assert isinstance(outer, list) and len(outer) == 4
    original_payload = outer[2]
    assert isinstance(original_payload, bytes)
    mutated_payload = bytes([original_payload[0] ^ 0x01]) + original_payload[1:]
    outer[2] = mutated_payload
    tampered_payload = encode_cbor(CborTag(18, outer))
    assert tampered_payload != paper_message
    assert len(tampered_payload) == len(paper_message)

    # Wrong alg (-35 = ES384) and missing alg, but signed with ES256 over the
    # corresponding protected header so an alg-checking verifier must reject
    # before accepting the signature.
    non_es256_message = _cose_sign1(key1, paper_payload, alg=-35, kid=kid1)
    missing_alg_message = _cose_sign1(key1, paper_payload, alg=None, kid=kid1)

    # Strip tag 18 (d2), replace tag 18 with tag 17 (d1), and truncate 4 bytes.
    assert paper_message[:1] == b"\xd2"
    untagged_message = paper_message[1:]
    wrong_tag_message = b"\xd1" + paper_message[1:]
    truncated_message = paper_message[:-4]

    cases = [
        _cose_case(
            "cose-sign1-valid-paper",
            paper_message,
            pub1,
            kid1,
            {"payload_hex": paper_payload.hex()},
            "Valid tagged COSE_Sign1 ES256 over a deterministic CBOR paper "
            "payload; unprotected header is empty and the signature is low-S "
            "r||s.",
        ),
        _cose_case(
            "cose-sign1-valid-session",
            session_message,
            pub1,
            kid1,
            {"payload_hex": session_payload.hex()},
            "Valid tagged COSE_Sign1 ES256 over a deterministic CBOR session "
            "payload (session_id instead of paper_id).",
        ),
        _cose_case(
            "cose-sign1-tampered-signature",
            tampered_sig,
            pub1,
            kid1,
            {"error": "bad_signature"},
            "One signature byte flipped: ECDSA verification must fail.",
        ),
        _cose_case(
            "cose-sign1-tampered-payload",
            tampered_payload,
            pub1,
            kid1,
            {"error": "bad_signature"},
            "One byte inside the payload bstr changed while the original "
            "signature and protected header stay intact: Sig_structure "
            "verification must fail.",
        ),
        _cose_case(
            "cose-sign1-wrong-kid",
            paper_message,
            pub1,
            kid2,
            {"error": "wrong_kid"},
            "Signature and embedded kid (jkt of key 1) are valid, but the "
            "caller expects kid2: the kid mismatch must be rejected as "
            "wrong_kid.",
        ),
        _cose_case(
            "cose-sign1-non-es256-alg",
            non_es256_message,
            pub1,
            kid1,
            {"error": "unsupported_alg"},
            "Protected header alg is -35 (ES384) even though the signature is "
            "a valid ES256 signature over that Sig_structure; only alg -7 is "
            "accepted.",
        ),
        _cose_case(
            "cose-sign1-missing-alg",
            missing_alg_message,
            pub1,
            kid1,
            {"error": "unsupported_alg"},
            "Protected header omits alg; a missing alg maps to "
            "unsupported_alg (only ES256 -7 is accepted).",
        ),
        _cose_case(
            "cose-sign1-untagged",
            untagged_message,
            pub1,
            kid1,
            {"error": "malformed"},
            "The outer array is not wrapped in CBOR tag 18: malformed.",
        ),
        _cose_case(
            "cose-sign1-wrong-tag",
            wrong_tag_message,
            pub1,
            kid1,
            {"error": "malformed"},
            "The outer tag is 17 instead of 18 (COSE_Sign1): malformed.",
        ),
        _cose_case(
            "cose-sign1-truncated",
            truncated_message,
            pub1,
            kid1,
            {"error": "malformed"},
            "The last 4 bytes are removed: CBOR decoding of the COSE_Sign1 "
            "must fail as malformed.",
        ),
        _cose_case(
            "cose-sign1-wrong-public-key",
            paper_message,
            pub2,
            kid1,
            {"error": "bad_signature"},
            "The message was signed by key 1 (and embeds kid1) but the caller "
            "supplies key 2: signature verification must fail as "
            "bad_signature.",
        ),
    ]

    return {
        "family": "cose-sign1",
        "implemented": True,
        "decisions_pending": [],
        "source": (
            "SAD v3.2 §6.5 signed sync item; contracts/sync/sync-item.cddl; "
            "RFC 9052 COSE_Sign1 (CBOR tag 18), ES256 (alg -7); RFC 7638 JWK "
            "thumbprint (kid = jkt); DEC-PF-01 / ADR-39 independent reference; "
            "PF plan CRY-03."
        ),
        "rule": (
            "Verify a tagged COSE_Sign1 (tag 18) over deterministic CBOR "
            "payloads. The protected header is deterministic CBOR {1: alg, "
            "4: kid} with kid as the bstr of the base64url jkt ASCII bytes; "
            "alg must be ES256 (-7) and kid must equal expected_kid. "
            "Sig_structure is deterministic CBOR ['Signature1', protected_bstr, "
            "b'', payload_bstr]. ES256 is ECDSA P-256 SHA-256, signature = "
            "r || s (64 bytes, low-S). Error mapping: tampered signature, "
            "tampered payload or wrong public key -> bad_signature; kid "
            "mismatch -> wrong_kid; non-ES256 alg or missing alg -> "
            "unsupported_alg; untagged, wrong tag or truncated -> malformed. "
            "All keys and signatures in these fixtures are TEST-ONLY."
        ),
        "reference": {
            "implementation": REFERENCE_IMPL,
            "tools": [
                f"Python {PYTHON_VERSION}",
                f"cryptography {CRYPTOGRAPHY_VERSION} (ECDSA P-256 SHA-256, "
                "deterministic RFC 6979 signing)",
            ],
        },
        "cases": cases,
    }


# ---------------------------------------------------------------------------
# public-id family (SAD §12.3 rule 3 / AC-039 + owner decision 2026-12-23)
# ---------------------------------------------------------------------------

# TEST-ONLY 32-byte HMAC key. Public fixture; never use in production.
TEST_ONLY_PLATFORM_KEY_HEX = (
    "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"
)

B32_ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"
B32_LOOKUP = {ch: idx for idx, ch in enumerate(B32_ALPHABET)}


def _b32_encode(data: bytes) -> str:
    """RFC 4648 base32, uppercase, no padding."""
    return base64.b32encode(data).decode("ascii").rstrip("=")


def _b32_decode_strict(segment: str, nbytes: int) -> bytes:
    """Strict RFC 4648 base32 decode for a segment of exact length.

    Rejects any character outside A-Z2-7 (lowercase included) and rejects
    non-zero unused tail bits, which would give a second spelling for the
    same bytes (ISSUE-014).
    """
    for ch in segment:
        if ch not in B32_LOOKUP:
            raise PublicIdError("bad_base32_char")
    bits = 0
    for ch in segment:
        bits = (bits << 5) | B32_LOOKUP[ch]
    total_bits = 5 * len(segment)
    unused = total_bits - 8 * nbytes
    if unused < 0:
        raise PublicIdError("bad_length")
    if bits & ((1 << unused) - 1):
        raise PublicIdError("non_canonical_padding")
    return (bits >> unused).to_bytes(nbytes, "big")


class PublicIdError(Exception):
    """Reference decode failure with a stable error code."""

    def __init__(self, code: str) -> None:
        super().__init__(code)
        self.code = code


def _hmac8(key: bytes, tenant_id: uuid.UUID, entity_id: uuid.UUID) -> bytes:
    """First 8 bytes of HMAC-SHA256(key, raw tenant_id || raw entity_id)."""
    data = tenant_id.bytes + entity_id.bytes  # raw 16 + 16 bytes, no text/hex
    return hmac.new(key, data, hashlib.sha256).digest()[:8]


def encode_public_id(
    key: bytes,
    tenant: dict[str, str],
    entity_uuid: str,
) -> tuple[str, str, str]:
    """Return (full public id, 26-char UUID base32 segment, 13-char MAC segment)."""
    tenant_id = uuid.UUID(tenant["id"])
    entity_id = uuid.UUID(entity_uuid)
    code = tenant["code"]
    if len(code) != 2 or any(ch not in "ABCDEFGHIJKLMNOPQRSTUVWXYZ" for ch in code):
        raise ValueError("tenant code must be two uppercase ASCII letters")
    uuid_segment = _b32_encode(entity_id.bytes)
    mac_segment = _b32_encode(_hmac8(key, tenant_id, entity_id))
    full_id = code + uuid_segment + mac_segment
    if len(uuid_segment) != 26 or len(mac_segment) != 13 or len(full_id) != 41:
        raise AssertionError("unexpected public id length")
    return full_id, uuid_segment, mac_segment


def decode_public_id(key: bytes, tenant: dict[str, str], text: str) -> str:
    """Decode a full public id for ``tenant``, returning the entity UUID string."""
    if len(text) != 41:
        raise PublicIdError("bad_length")
    code = text[:2]
    if len(code) != 2 or any(ch not in "ABCDEFGHIJKLMNOPQRSTUVWXYZ" for ch in code):
        raise PublicIdError("bad_tenant_code")
    uuid_bytes = _b32_decode_strict(text[2:28], 16)
    mac_bytes = _b32_decode_strict(text[28:41], 8)
    if code != tenant["code"]:
        raise PublicIdError("cross_tenant")
    tenant_id = uuid.UUID(tenant["id"])
    entity_id = uuid.UUID(bytes=uuid_bytes)
    expected_mac = _hmac8(key, tenant_id, entity_id)
    if not hmac.compare_digest(mac_bytes, expected_mac):
        raise PublicIdError("cross_tenant")
    return str(entity_id)


TENANT_A = {"code": "SD", "id": "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6104"}
TENANT_B = {"code": "SD", "id": "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6199"}
TENANT_KH = {"code": "KH", "id": "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6200"}
TENANT_HIGH = {"code": "SD", "id": "f0e1d2c3-b4a5-9687-897a-6b5c4d3e2f10"}


def build_public_id_family() -> dict[str, Any]:
    key = bytes.fromhex(TEST_ONLY_PLATFORM_KEY_HEX)

    def encode_case(
        case_id: str,
        entity_uuid: str,
        expected_uuid_segment: str,
        why: str,
        tenant: dict[str, str] = TENANT_A,
    ) -> dict[str, Any]:
        full_id, segment, _ = encode_public_id(key, tenant, entity_uuid)
        if segment != expected_uuid_segment:
            raise AssertionError(
                f"{case_id}: UUID base32 drifted: {segment} != {expected_uuid_segment}"
            )
        return {
            "id": case_id,
            "key_hex": TEST_ONLY_PLATFORM_KEY_HEX,
            "tenant": dict(tenant),
            "uuid": entity_uuid,
            "expect": {
                "base32": segment,
                "public_id": full_id,
            },
            "why": why,
        }

    def decode_case(
        case_id: str,
        text: str,
        expect: dict[str, str],
        why: str,
        tenant: dict[str, str] = TENANT_A,
    ) -> dict[str, Any]:
        # Self-check the constructed vector against the reference decoder.
        try:
            decoded = decode_public_id(key, tenant, text)
            actual: dict[str, str] = {"uuid": decoded}
        except PublicIdError as error:
            actual = {"error": error.code}
        if actual != expect:
            raise AssertionError(
                f"{case_id}: decode self-check failed: {actual} != {expect}"
            )
        return {
            "id": case_id,
            "key_hex": TEST_ONLY_PLATFORM_KEY_HEX,
            "tenant": dict(tenant),
            "decode": text,
            "expect": expect,
            "why": why,
        }

    uuid_v7 = "019a6f0b-7c31-7d2e-9b41-3f2c8a5d6104"
    uuid_zero = "00000000-0000-7000-8000-000000000000"
    uuid_max = "ffffffff-ffff-ffff-ffff-ffffffffffff"
    uuid_tenant_a = "00000000-0000-7000-8000-0000000000aa"
    uuid_high = "ffeeddcc-bbaa-9988-7766-554433221100"

    # Carried-over base32 cases, now asserting the full 41-char id too.
    cases: list[dict[str, Any]] = [
        encode_case(
            "public-id-b32-uuidv7",
            uuid_v7,
            "AGNG6C34GF6S5G2BH4WIUXLBAQ",
            "UUIDv7 bytes encode as 26 uppercase base32 chars; full id is "
            "tenant code + UUID segment + 13-char hmac8 segment (41 chars).",
        ),
        encode_case(
            "public-id-b32-zero",
            uuid_zero,
            "AAAAAAAAABYABAAAAAAAAAAAAA",
            "Mostly-zero UUID pins segment boundaries; tenant id differs from "
            "the entity UUID, so an id||tenant HMAC input fails this case.",
        ),
        encode_case(
            "public-id-b32-max",
            uuid_max,
            "77777777777777777777777774",
            "All-ones UUID: the last base32 char carries 2 unused tail bits "
            "that must be zero (canonical spelling ends in 4, not 5-7).",
        ),
        encode_case(
            "public-id-b32-tenant-a",
            uuid_tenant_a,
            "AAAAAAAAABYABAAAAAAAAAAAVI",
            "Small UUID ending in 0xaa pins the final base32 character.",
        ),
    ]

    # Decode canonical full id.
    canonical_full, canonical_segment, canonical_mac = encode_public_id(
        key, TENANT_A, uuid_v7
    )
    cases.append(
        decode_case(
            "public-id-decode-canonical",
            canonical_full,
            {"uuid": uuid_v7},
            "A canonical 41-char public id decodes to its entity UUID when the "
            "tenant code and recomputed hmac8 match.",
        )
    )

    # Reject short (41 -> 40 chars).
    cases.append(
        decode_case(
            "public-id-reject-short",
            canonical_full[:-1],
            {"error": "bad_length"},
            "A 40-char id is the wrong length; the codec must not pad or "
            "truncate (full id length is exactly 41).",
        )
    )

    # Non-canonical UUID tail: valid chars, non-zero unused tail bit, same MAC.
    zero_full, zero_segment, zero_mac = encode_public_id(key, TENANT_A, uuid_zero)
    noncanonical_segment = "AAAAAAAAABYABAAAAAAAAAAAAB"
    assert len(noncanonical_segment) == 26
    assert noncanonical_segment[:-1] == zero_segment[:-1]
    assert noncanonical_segment[-1] != zero_segment[-1]
    cases.append(
        decode_case(
            "public-id-reject-noncanonical-tail",
            TENANT_A["code"] + noncanonical_segment + zero_mac,
            {"error": "non_canonical_padding"},
            "Non-zero unused tail bits in the UUID base32 segment give a "
            "second spelling for the same bytes (ISSUE-014); MAC kept intact.",
        )
    )

    # Lowercase UUID segment (tenant prefix and MAC unchanged).
    lower_segment = canonical_segment.lower()
    cases.append(
        decode_case(
            "public-id-reject-lowercase",
            canonical_full[:2] + lower_segment + canonical_mac,
            {"error": "bad_base32_char"},
            "Base32 alphabet is uppercase A-Z2-7; folding case would make the "
            "id case-insensitive and collide.",
        )
    )

    # Lowercase tenant code.
    cases.append(
        decode_case(
            "public-id-reject-bad-tenant-code",
            canonical_full[:2].lower() + canonical_full[2:],
            {"error": "bad_tenant_code"},
            "Tenant code must be two uppercase ASCII letters; lowercase 'sd' "
            "is rejected as bad_tenant_code.",
        )
    )

    # Same tenant code, different tenant id in the MAC input.
    full_b, _, _ = encode_public_id(key, TENANT_B, uuid_v7)
    cases.append(
        decode_case(
            "public-id-decode-foreign-tenant-same-code",
            full_b,
            {"error": "cross_tenant"},
            "Valid id encoded for tenant B (code SD, different tenant id) "
            "decoded as tenant A (same code): recomputed hmac8 over tenant A "
            "disagrees, so cross_tenant.",
            tenant=TENANT_A,
        )
    )

    # Different tenant code.
    full_kh, _, _ = encode_public_id(key, TENANT_KH, uuid_v7)
    cases.append(
        decode_case(
            "public-id-decode-foreign-tenant-other-code",
            full_kh,
            {"error": "cross_tenant"},
            "Valid id encoded for tenant KH decoded as tenant SD: tenant code "
            "mismatch is cross_tenant.",
            tenant=TENANT_A,
        )
    )

    # Multi-block, high-byte HMAC input: raw bytes, not text/hex.
    cases.append(
        encode_case(
            "public-id-mac-multi-block-slash",
            uuid_high,
            _b32_encode(uuid.UUID(uuid_high).bytes),
            "Tenant and entity UUIDs with high bytes set (0xf0.. and 0xff..) "
            "pin HMAC-SHA256 input as raw 16+16 bytes with no hex/string "
            "rendering and slash separators; catches text-based MAC inputs.",
            tenant=TENANT_HIGH,
        )
    )
    full_high, _, _ = encode_public_id(key, TENANT_HIGH, uuid_high)
    cases.append(
        decode_case(
            "public-id-mac-multi-block-slash-decode",
            full_high,
            {"uuid": uuid_high},
            "Round-trip decode of the high-byte multi-block MAC case.",
            tenant=TENANT_HIGH,
        )
    )

    tools = [f"Python {PYTHON_VERSION} (stdlib hashlib/hmac/base64)"]
    return {
        "family": "public-id",
        "implemented": True,
        "decisions_pending": [],
        "source": (
            "SAD v3.2 §12.3 rule 3 (AC-039) and §15.10 (TD-07); DEC-08 "
            "(approved 2026-12-16: hmac8); product-owner wire-format decision "
            "of 2026-12-23 "
            "(docs/where_we_are/others/decisions/public-id-wire-format-2026-12-23.md); "
            "PF plan §5.5 PID-01..PID-05."
        ),
        "rule": (
            "public id = {tenantCode}{base32(UUID bytes)}{base32(hmac8)}: "
            "2 uppercase ASCII letters + 26 RFC 4648 base32 chars (no "
            "padding, 2 unused tail bits zero) for the 16 raw entity UUID "
            "bytes + 13 RFC 4648 base32 chars (no padding, 1 unused tail bit "
            "zero) for hmac8 = first 8 bytes of HMAC-SHA256(platform_key, "
            "tenant_id_raw_16_bytes || entity_id_raw_16_bytes). Alphabet is "
            "uppercase A-Z2-7; full length is 41. Decode validates length, "
            "tenant code, base32 characters and canonical tail bits, then "
            "recomputes hmac8 using the caller's tenant id and the decoded "
            "UUID and compares in constant time; tenant code or MAC mismatch "
            "is cross_tenant (403 + SECURITY.CROSS_TENANT_ACCESS). The "
            "platform key and ids in these fixtures are TEST-ONLY."
        ),
        "reference": {
            "implementation": REFERENCE_IMPL,
            "tools": tools,
        },
        "cases": cases,
    }


# ---------------------------------------------------------------------------
# CLI
# ---------------------------------------------------------------------------


def _render_json(document: dict[str, Any]) -> str:
    return json.dumps(document, indent=2, ensure_ascii=False) + "\n"


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(
        description=(
            "Generate or check the PF-M2 cbor-deterministic, cose-sign1 and "
            "public-id test vectors with an independent Python reference."
        )
    )
    parser.add_argument(
        "--contracts",
        required=True,
        help="path to <repo>/contracts/test-vectors",
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="recompute and diff; exit non-zero on drift (writes nothing)",
    )
    args = parser.parse_args(argv)

    contracts = Path(args.contracts)
    if not contracts.is_dir():
        print(f"error: not a directory: {contracts}", file=sys.stderr)
        return 2

    print(f"reference versions: {json.dumps(environment_versions(), sort_keys=True)}")
    if cbor2 is None:
        print("cbor2 not installed: skipping optional non-map CBOR cross-check")

    outputs: list[tuple[Path, str]] = [
        (contracts / "cbor-deterministic" / "cases.json", _render_json(build_cbor_family())),
        (contracts / "cose-sign1" / "cases.json", _render_json(build_cose_family())),
        (contracts / "public-id" / "cases.json", _render_json(build_public_id_family())),
    ]

    drifted = False
    for path, rendered in outputs:
        if args.check:
            existing = path.read_text(encoding="utf-8") if path.exists() else None
            if existing != rendered:
                drifted = True
                print(f"DRIFT: {path}")
            else:
                print(f"OK: {path}")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(rendered, encoding="utf-8", newline="\n")
            print(f"wrote: {path}")

    if args.check and drifted:
        print("vector drift detected; regenerate with the script (no --check)", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
