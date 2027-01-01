//! Concurrency quota (`DEC-PF-16`, ADR-52; SAD v3.2 §5.2, §7.1).
//!
//! Per instance: 512 in-flight requests, of which 256 are reserved for the exam
//! group and the remaining paths share 256. When the relevant pool is empty the
//! layer answers `503` with `Retry-After` (SAD v3.2 §11.3).
//!
//! trace: PF-T17, KRN-04, DEC-PF-16, ADR-52, SAD-7.1

use std::sync::Arc;

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::middleware::{CONCURRENCY_QUOTA_TOTAL, EXAM_QUOTA_RESERVED};

/// The two permit pools of one instance: the exam group and everything else.
#[derive(Debug)]
pub struct ConcurrencyQuota {
    exam: Arc<Semaphore>,
    general: Arc<Semaphore>,
    total: usize,
    exam_reserved: usize,
}

impl Default for ConcurrencyQuota {
    fn default() -> Self {
        Self::new(CONCURRENCY_QUOTA_TOTAL, EXAM_QUOTA_RESERVED)
    }
}

impl ConcurrencyQuota {
    /// `total` in-flight permits, `exam_reserved` of them for the exam group and
    /// the remainder shared by every other path.
    #[must_use]
    pub fn new(total: usize, exam_reserved: usize) -> Self {
        let reserved = exam_reserved.min(total);
        Self {
            exam: Arc::new(Semaphore::new(reserved)),
            general: Arc::new(Semaphore::new(total.saturating_sub(reserved))),
            total,
            exam_reserved: reserved,
        }
    }

    /// Total in-flight permits of the instance.
    #[must_use]
    pub fn total_capacity(&self) -> usize {
        self.total
    }

    /// Permits reserved for the exam group.
    #[must_use]
    pub fn exam_capacity(&self) -> usize {
        self.exam_reserved
    }

    /// Permits shared by every non-exam path.
    #[must_use]
    pub fn general_capacity(&self) -> usize {
        self.total.saturating_sub(self.exam_reserved)
    }

    /// Take one permit for an exam-group (`true`) or a general (`false`) request.
    /// Returns `None` when the pool is empty: the caller answers `503`.
    #[must_use]
    pub fn try_acquire(&self, exam: bool) -> Option<OwnedSemaphorePermit> {
        let pool = if exam { &self.exam } else { &self.general };
        pool.clone().try_acquire_owned().ok()
    }

    /// Permits still available in the exam (`true`) or general (`false`) pool.
    #[must_use]
    pub fn available(&self, exam: bool) -> usize {
        let pool = if exam { &self.exam } else { &self.general };
        pool.available_permits()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::ConcurrencyQuota;

    // trace: PF-T17, KRN-04, DEC-PF-16, SAD-5.2
    #[test]
    fn default_quota_is_512_total_with_256_reserved_for_the_exam_group() {
        let quota = ConcurrencyQuota::default();
        assert_eq!(quota.total_capacity(), 512);
        assert_eq!(quota.exam_capacity(), 256);
        assert_eq!(quota.general_capacity(), 256);
        assert_eq!(quota.available(true), 256);
        assert_eq!(quota.available(false), 256);
    }

    // trace: PF-T17, KRN-04, DEC-PF-16, ADR-52
    #[test]
    fn general_pool_saturates_without_touching_the_exam_pool() {
        let quota = ConcurrencyQuota::new(4, 2);
        let held: Vec<_> = (0..2)
            .map(|_| quota.try_acquire(false).expect("general permit"))
            .collect();
        assert_eq!(quota.available(false), 0);
        assert!(quota.try_acquire(false).is_none(), "the 257th request is refused");
        assert_eq!(quota.available(true), 2, "the exam group keeps its reservation");
        assert!(quota.try_acquire(true).is_some());
        drop(held);
        assert_eq!(quota.available(false), 2, "permits return when the requests end");
    }

    // trace: PF-T17, KRN-04, DEC-PF-16, SAD-7.1
    #[test]
    fn an_exam_reservation_larger_than_the_total_is_clamped() {
        let quota = ConcurrencyQuota::new(3, 9);
        assert_eq!(quota.exam_capacity(), 3);
        assert_eq!(quota.general_capacity(), 0);
        assert!(quota.try_acquire(false).is_none());
    }
}
