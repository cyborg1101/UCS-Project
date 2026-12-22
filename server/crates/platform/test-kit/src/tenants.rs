//! Development tenant fixtures (`Tenants::aa_bb()`, plan §7.2).
//!
//! RED STUB: the values mirroring `db/seeds/dev/V202612061000__dev_tenants.sql`
//! land in the green commit.

/// One tenant row mirroring the development seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TenantFixture {
    /// Fixed tenant UUID.
    pub id: &'static str,
    /// Short tenant code (`AA` / `BB`).
    pub code: &'static str,
    /// Arabic display name.
    pub name_ar: &'static str,
    /// English display name.
    pub name_en: &'static str,
    /// Lifecycle status.
    pub status: &'static str,
}

/// The development tenant fixtures.
#[derive(Debug)]
pub struct Tenants;

impl Tenants {
    /// The two development tenants (`AA` and `BB`) from `db/seeds/dev`.
    #[must_use]
    pub fn aa_bb() -> [TenantFixture; 2] {
        // RED STUB: values do not match the development seed yet.
        [
            TenantFixture {
                id: "",
                code: "",
                name_ar: "",
                name_en: "",
                status: "",
            },
            TenantFixture {
                id: "",
                code: "",
                name_ar: "",
                name_en: "",
                status: "",
            },
        ]
    }
}
