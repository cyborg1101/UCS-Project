//! `relay:wake` notification port (`PF-T12`, plan §5.11.2 step 3; `E-10`).
//!
//! After a relay cycle commits, the relay may publish `relay:wake` to Valkey.
//! A Valkey failure must not affect correctness (`E-10`), so the notifier is a
//! best-effort side channel: its error is ignored by the relay.

/// Valkey channel/key carrying the relay wake signal.
pub const RELAY_WAKE_CHANNEL: &str = "relay:wake";

/// Best-effort `relay:wake` publisher.
pub trait WakeNotifier: Send + Sync {
    /// Publish one wake signal; the error is informational only.
    fn notify(&self) -> Result<(), String>;
}

/// A notifier that never fails (used when no Valkey is configured).
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopWake;

impl WakeNotifier for NoopWake {
    fn notify(&self) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{NoopWake, WakeNotifier, RELAY_WAKE_CHANNEL};

    // trace: PF-T12, SAD-17.2, E-10
    #[test]
    fn wake_channel_is_relay_wake_and_noop_notifier_succeeds() {
        assert_eq!(RELAY_WAKE_CHANNEL, "relay:wake");
        assert_eq!(NoopWake.notify(), Ok(()));
    }
}
