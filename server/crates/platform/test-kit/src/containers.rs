//! Pinned container images for the test kit (SAD §15.7, plan §7.2).
//!
//! Every image is pinned by repository, tag and digest. The digest selects the
//! content; the tag stays descriptive. All images are pulled through
//! `mirror.gcr.io` to avoid the anonymous Docker Hub rate limit observed in CI.

use testcontainers::core::ImageSelection;
use testcontainers::GenericImage;

/// One digest-pinned image reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImagePin {
    /// Registry repository (including the `mirror.gcr.io/` mirror), no tag/digest.
    pub repository: &'static str,
    /// Descriptive tag kept next to the digest.
    pub tag: &'static str,
    /// Content digest (`sha256:<64 hex>`).
    pub digest: &'static str,
}

impl ImagePin {
    /// The fully qualified reference `repository:tag@digest`.
    #[must_use]
    pub fn reference(&self) -> String {
        format!("{}:{}@{}", self.repository, self.tag, self.digest)
    }

    /// A `testcontainers` image selected by tag and authoritative digest.
    pub fn image(&self) -> GenericImage {
        GenericImage::new_with_selection(
            self.repository,
            ImageSelection::TagAndDigest {
                tag: self.tag.to_string(),
                digest: self.digest.to_string(),
            },
        )
    }
}

/// PostgreSQL 17 (`DEC-07`).
pub const POSTGRES: ImagePin = ImagePin {
    repository: "mirror.gcr.io/library/postgres",
    tag: "17",
    digest: "sha256:2c8b5bd9fc09bfde001dd6a6f7cd19294a20be098d555b64c945a1de8a233a49",
};

/// PgBouncer 1.23.1 (`DEC-07`; per-user `[users] pool_size` verified by `SP-01`).
pub const PGBOUNCER: ImagePin = ImagePin {
    repository: "mirror.gcr.io/edoburu/pgbouncer",
    tag: "v1.23.1-p3",
    digest: "sha256:377dec3c0e4a66a1077ec043e16a26ed5702a6d954011a7983a1457c2e070b1d",
};

/// Valkey (`DEC-PF-02` Rust client; container pinned by digest).
pub const VALKEY: ImagePin = ImagePin {
    repository: "mirror.gcr.io/valkey/valkey",
    tag: "8.1.13-alpine",
    digest: "sha256:082126f460d612af52b7266ca1b20e870a2f03487c680fabd1d6c053f6d2d6b1",
};

/// OpenBao in real sealed mode (SAD §15.4; not dev mode).
pub const OPENBAO: ImagePin = ImagePin {
    repository: "mirror.gcr.io/openbao/openbao",
    tag: "2.7.4",
    digest: "sha256:6e7c059d654591ae0bc342e9d86d7f8e8c63ecc3353d1b7ea9087da302969908",
};

/// SeaweedFS, the S3-compatible container for PF development and test (`DEC-PF-09`).
pub const SEAWEEDFS: ImagePin = ImagePin {
    repository: "mirror.gcr.io/chrislusf/seaweedfs",
    tag: "4.59",
    digest: "sha256:99e4fa17c0e5e449e75faa67957a6216b4c342f9c5ab868474c25d5f028c3aef",
};

/// OpenTelemetry Collector with the OTLP receiver.
pub const OTEL_COLLECTOR: ImagePin = ImagePin {
    repository: "mirror.gcr.io/otel/opentelemetry-collector-contrib",
    tag: "0.167.0",
    digest: "sha256:f563e1c93442c64c14b6922c9ec92ef611b74af509987e17014e685d64f2b8d0",
};

/// All six container images the test kit starts (plan §7.2).
#[must_use]
pub fn all() -> [ImagePin; 6] {
    [
        POSTGRES,
        PGBOUNCER,
        VALKEY,
        OPENBAO,
        SEAWEEDFS,
        OTEL_COLLECTOR,
    ]
}
