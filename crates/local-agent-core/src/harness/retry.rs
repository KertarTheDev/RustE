//! Agent policy is independent of provider transport attempts and tool actions.
use crate::{Result, fail};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    pub enabled: bool,
    pub max_retries: u32,
    pub base_delay_ms: u32,
    pub max_delay_ms: u32,
}
impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            enabled: false,
            max_retries: 3,
            base_delay_ms: 2000,
            max_delay_ms: 60_000,
        }
    }
}
impl RetryPolicy {
    pub fn validate(self) -> Result<()> {
        if self.max_retries > 10
            || self.base_delay_ms > 86_400_000
            || self.max_delay_ms > 86_400_000
        {
            return fail("Invalid agent retry policy");
        }
        Ok(())
    }
    /// Retry indices start at one; the original attempt is not a retry.
    pub fn delay_ms(self, retry: u32) -> u32 {
        self.base_delay_ms
            .saturating_mul(
                1_u32
                    .checked_shl(retry.saturating_sub(1))
                    .unwrap_or(u32::MAX),
            )
            .min(self.max_delay_ms)
    }
}
#[derive(Debug, Clone, Copy)]
pub enum RetryState {
    Scheduled {
        retry: u32,
        max_retries: u32,
        delay_ms: u32,
    },
    Starting {
        retry: u32,
    },
    Finished {
        retries: u32,
        success: bool,
    },
}
