//! `Secret<T>` — zeroizing wrapper for secret material (plan §5.2).
//!
//! Zeroization rules (plan §5.2): no `Debug`, `Display`, `Serialize` or `Clone`;
//! `zeroize()` wipes the owned value; drop calls `zeroize()` exactly once.

use zeroize::{Zeroize, ZeroizeOnDrop};

/// Wraps secret material; only `expose()` gives access (`CFG-10` allowlist).
#[allow(missing_debug_implementations)] // deliberately no Debug/Display/Serialize/Clone (CFG-07)
pub struct Secret<T: Zeroize> {
    value: T,
}

impl<T: Zeroize> Secret<T> {
    /// Wrap `value`.
    pub fn new(value: T) -> Self {
        Self { value }
    }

    /// Expose the secret; call sites are restricted by `CFG-10`.
    #[must_use]
    pub fn expose(&self) -> &T {
        &self.value
    }
}

impl<T: Zeroize> Zeroize for Secret<T> {
    fn zeroize(&mut self) {
        self.value.zeroize();
    }
}

impl<T: Zeroize> ZeroizeOnDrop for Secret<T> {}

impl<T: Zeroize> Drop for Secret<T> {
    fn drop(&mut self) {
        self.value.zeroize();
    }
}
