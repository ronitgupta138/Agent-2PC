//! Exponential backoff retry policy for transient tool execution failures.

/// Retry policy governing bounded exponential backoff with deterministic jitter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 5,
            base_delay_ms: 100,
            max_delay_ms: 10_000,
        }
    }
}

impl RetryPolicy {
    /// Returns `true` if another attempt is permitted after `attempt` (0-indexed).
    pub fn should_retry(&self, attempt: u32) -> bool {
        attempt < self.max_attempts
    }

    /// Computes the clamped exponential backoff delay in milliseconds for `attempt`.
    pub fn compute_delay_ms(&self, attempt: u32) -> u64 {
        if self.base_delay_ms == 0 || self.max_delay_ms == 0 {
            return 0;
        }
        let shift = attempt.min(31);
        let factor = 1u64.checked_shl(shift).unwrap_or(u64::MAX);
        self.base_delay_ms.saturating_mul(factor).min(self.max_delay_ms)
    }
}
