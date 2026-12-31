//! Consumer runner library (`PF-T13`, plan §5.11.3 step 4; legacy K-09 T15/T16).
//!
//! Drives one [`Consumer`] with the normal poll interval, exponential backoff
//! (`DEC-PF-04`) while cycles keep failing, and a cooperative [`StopFlag`]
//! that interrupts an in-flight retry wait instead of blocking shutdown.
//! Wired into the `jobs` role in `PF-T19`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;

use crate::consumer::{Handler, PollOutcome};
use crate::Consumer;
use crate::MsgError;

/// Cooperative stop flag for [`Runner`]: setting it wakes any wait.
#[derive(Debug, Clone, Default)]
pub struct StopFlag {
    stopped: Arc<AtomicBool>,
    notify: Arc<Notify>,
}

impl StopFlag {
    /// A fresh, not-yet-stopped flag.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Request shutdown (idempotent; safe before or during a run).
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        self.notify.notify_waiters();
    }

    /// Whether shutdown has been requested.
    #[must_use]
    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }

    /// Wait up to `delay`, returning `true` when the delay elapsed and `false`
    /// when shutdown was requested (immediately if the flag is already set).
    pub async fn wait_for(&self, delay: Duration) -> bool {
        let notified = self.notify.notified();
        tokio::pin!(notified);
        // Register the waiter before re-checking the flag: `notify_waiters`
        // does not store a permit, so a `stop()` between the check and the
        // await would otherwise be lost and shutdown would sleep out the
        // whole delay.
        let _ = notified.as_mut().enable();
        if self.is_stopped() {
            return false;
        }
        tokio::select! {
            () = tokio::time::sleep(delay) => true,
            () = &mut notified => false,
        }
    }
}

/// Consumer loop driver with polling and backoff (`PF-T13`; `PF-T19` wiring).
pub struct Runner<H> {
    consumer: Consumer<H>,
    stop: StopFlag,
    consecutive_failures: u32,
}

impl<H> std::fmt::Debug for Runner<H> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Runner")
            .field("consumer", &self.consumer)
            .field("consecutive_failures", &self.consecutive_failures)
            .finish_non_exhaustive()
    }
}

impl<H: Handler> Runner<H> {
    /// Wrap a consumer in a runner.
    #[must_use]
    pub fn new(consumer: Consumer<H>) -> Self {
        Self {
            consumer,
            stop: StopFlag::new(),
            consecutive_failures: 0,
        }
    }

    /// A handle to stop this runner from another task.
    #[must_use]
    pub fn stop_flag(&self) -> StopFlag {
        self.stop.clone()
    }

    /// Effective sleep before the next poll (`DEC-PF-04`).
    #[must_use]
    pub fn next_poll_delay(&self, unit: f64) -> Duration {
        let config = self.consumer.config();
        config
            .backoff
            .poll_delay(self.consecutive_failures, config.poll_interval, unit)
    }

    /// One cycle: poll once and update the consecutive-failure streak. Only a
    /// cycle that left an event for retry (or threw) feeds the backoff.
    ///
    /// # Errors
    /// Returns [`MsgError::Db`] when the poll fails.
    pub async fn step(&mut self) -> Result<PollOutcome, MsgError> {
        match self.consumer.poll_once().await {
            Ok(outcome) => {
                if matches!(outcome, PollOutcome::Processed { retried, .. } if retried > 0) {
                    self.consecutive_failures = self.consecutive_failures.saturating_add(1);
                } else {
                    self.consecutive_failures = 0;
                }
                Ok(outcome)
            }
            Err(error) => {
                self.consecutive_failures = self.consecutive_failures.saturating_add(1);
                Err(error)
            }
        }
    }

    /// Run until [`StopFlag::stop`] is called.
    ///
    /// A subscribe failure is fatal and returned (legacy K09-T17); poll
    /// failures feed the backoff and keep the loop alive.
    ///
    /// # Errors
    /// Returns the subscribe error or [`MsgError::Db`] when the runner is stopped.
    pub async fn run(&mut self) -> Result<(), MsgError> {
        self.consumer.subscribe().await?;
        while !self.stop.is_stopped() {
            let _ = self.step().await;
            if !self.stop.wait_for(self.next_poll_delay(0.5)).await {
                break;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use std::time::{Duration, Instant};

    use tokio::runtime::Builder;

    use super::StopFlag;

    fn runtime() -> tokio::runtime::Runtime {
        Builder::new_current_thread()
            .enable_time()
            .build()
            .expect("runtime")
    }

    // trace: PF-T13, K09-T15, K09-T16, SAD-17.4
    #[test]
    fn stop_interrupts_a_long_wait_instead_of_waiting_it_out() {
        let rt = runtime();
        rt.block_on(async {
            let flag = StopFlag::new();
            let waiter = flag.clone();
            let task = tokio::spawn(async move { waiter.wait_for(Duration::from_secs(300)).await });
            tokio::time::sleep(Duration::from_millis(20)).await;
            let started = Instant::now();
            flag.stop();
            let elapsed = task.await.expect("join");
            assert!(!elapsed, "wait must report stopped");
            assert!(
                started.elapsed() < Duration::from_secs(1),
                "stop() waited out the backoff: {:?}",
                started.elapsed()
            );
        });
    }

    // trace: PF-T13, K09-T16, SAD-17.4
    #[test]
    fn stop_is_idempotent_and_wins_before_a_wait_or_during_a_delay() {
        let rt = runtime();
        rt.block_on(async {
            // stop() before the wait: returns at once, never sleeps.
            let flag = StopFlag::new();
            flag.stop();
            flag.stop();
            assert!(flag.is_stopped());
            let started = Instant::now();
            assert!(!flag.wait_for(Duration::from_secs(300)).await);
            assert!(started.elapsed() < Duration::from_millis(200));

            // A short wait elapses normally when not stopped.
            let healthy = StopFlag::new();
            assert!(healthy.wait_for(Duration::from_millis(10)).await);
            assert!(!healthy.is_stopped());
        });
    }
}
