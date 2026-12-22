//! `Secret<T>` — zeroizing wrapper for secret material (plan §5.2).
//!
//! RED STUB for PF-T03: the compile-fail surface is intentionally broken here
//! (Debug/Display/Serialize/Clone exist and zeroize is a no-op) so the red tests
//! fail until the green commit removes them and implements zeroization.

use std::fmt;

use serde::{Serialize, Serializer};
use zeroize::Zeroize;

/// Wraps secret material; the green implementation has no `Debug`, `Display`,
/// `Serialize` or `Clone` and zeroizes on drop.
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
        // RED STUB: does not zeroize yet.
        let _ = &mut self.value;
    }
}

// RED STUB: ZeroizeOnDrop is not implemented until the green commit.

impl<T: Zeroize> Drop for Secret<T> {
    fn drop(&mut self) {
        // RED STUB: does not zeroize on drop yet.
    }
}

impl<T: Zeroize + fmt::Debug> fmt::Debug for Secret<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.value.fmt(f)
    }
}

impl<T: Zeroize + fmt::Display> fmt::Display for Secret<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.value.fmt(f)
    }
}

impl<T: Zeroize + Clone> Clone for Secret<T> {
    fn clone(&self) -> Self {
        Self {
            value: self.value.clone(),
        }
    }
}

impl<T: Zeroize + Serialize> Serialize for Secret<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value.serialize(serializer)
    }
}
