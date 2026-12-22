// Independent JOSE reference for TK-04 (DEC-PF-01): verifies an ES256 JWT and a
// DPoP proof with the `jose` package and reports the RFC 7638 JWK thumbprint.
//
// Reads a JSON document on stdin:
//   { jwk, jwk_thumbprint, token, dpop, unsigned,
//     tampered: { name: token }, dpop_tampered: { name: token } }
// Prints a JSON document on stdout with one entry per input.

import fs from "node:fs";
import {
  calculateJwkThumbprint,
  decodeProtectedHeader,
  importJWK,
  jwtVerify,
} from "jose";

const input = JSON.parse(fs.readFileSync(0, "utf8"));
const out = {};

async function verifyWithJwk(token, jwk) {
  const key = await importJWK(jwk, "ES256");
  const { payload, protectedHeader } = await jwtVerify(token, key, {
    algorithms: ["ES256"],
  });
  return { ok: true, payload, protectedHeader };
}

async function attempt(name, fn) {
  try {
    out[name] = await fn();
  } catch (error) {
    out[name] = { ok: false, error: String((error && error.message) || error) };
  }
}

if (input.jwk_thumbprint !== undefined) {
  await attempt("jkt", async () => ({
    ok: true,
    value: await calculateJwkThumbprint(input.jwk, "SHA-256"),
  }));
}

if (input.token !== undefined) {
  await attempt("token", () => verifyWithJwk(input.token, input.jwk));
}

if (input.dpop !== undefined) {
  await attempt("dpop", async () => {
    const header = decodeProtectedHeader(input.dpop);
    if (!header.jwk) throw new Error("DPoP header carries no jwk");
    return verifyWithJwk(input.dpop, header.jwk);
  });
}

if (input.unsigned !== undefined) {
  await attempt("unsigned", () => verifyWithJwk(input.unsigned, input.jwk));
}

for (const [name, token] of Object.entries(input.tampered || {})) {
  await attempt(`tampered_${name}`, () => verifyWithJwk(token, input.jwk));
}

for (const [name, token] of Object.entries(input.dpop_tampered || {})) {
  await attempt(`dpop_tampered_${name}`, async () => {
    const header = decodeProtectedHeader(token);
    if (!header.jwk) throw new Error("DPoP header carries no jwk");
    return verifyWithJwk(token, header.jwk);
  });
}

console.log(JSON.stringify(out));
