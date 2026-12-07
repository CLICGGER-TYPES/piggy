//! Per-connection token-bucket rate limiter.

use std::time::Instant;

/// Token bucket with a fractional refill.
#[derive(Debug, Clone)]
pub struct RateLimiter {
    capacity: f64,
    refill_per_sec: f64,
    tokens: f64,
    last: Instant,
}

impl RateLimiter {
    /// Start with a full bucket.
    pub fn new(capacity: u32, refill_per_sec: u32) -> Self {
        let capacity = capacity.max(1) as f64;
        Self {
            capacity,
            refill_per_sec: refill_per_sec.max(1) as f64,
            tokens: capacity,
            last: Instant::now(),
        }
    }

    /// Try to spend one token at `now`.
    ///
    /// `Err(retry_after_ms)` tells the caller how long until a token exists
    /// (rounded up, at least 1ms).
    pub fn check_at(&mut self, now: Instant) -> Result<(), u64> {
        let elapsed = now.saturating_duration_since(self.last).as_secs_f64();
        self.last = now;
        if elapsed > 0.0 {
            self.tokens = (self.tokens + elapsed * self.refill_per_sec).min(self.capacity);
        }
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            Ok(())
        } else {
            let missing = 1.0 - self.tokens;
            let ms = (missing / self.refill_per_sec * 1000.0).ceil() as u64;
            Err(ms.max(1))
        }
    }

    pub fn check(&mut self) -> Result<(), u64> {
        self.check_at(Instant::now())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn bursts_up_to_capacity_then_limits() {
        let mut limiter = RateLimiter::new(3, 1);
        let now = Instant::now();
        assert!(limiter.check_at(now).is_ok());
        assert!(limiter.check_at(now).is_ok());
        assert!(limiter.check_at(now).is_ok());
        let retry = limiter.check_at(now).unwrap_err();
        assert!((900..=1000).contains(&retry), "{retry}");
    }

    #[test]
    fn refills_over_time() {
        let mut limiter = RateLimiter::new(2, 10);
        let start = Instant::now();
        assert!(limiter.check_at(start).is_ok());
        assert!(limiter.check_at(start).is_ok());
        assert!(limiter.check_at(start).is_err());

        // 100ms at 10/sec is one token.
        let later = start + Duration::from_millis(100);
        assert!(limiter.check_at(later).is_ok());
        assert!(limiter.check_at(later).is_err());
    }

    #[test]
    fn never_exceeds_capacity() {
        let mut limiter = RateLimiter::new(2, 10);
        let start = Instant::now();
        let later = start + Duration::from_secs(10);
        assert!(limiter.check_at(later).is_ok());
        assert!(limiter.check_at(later).is_ok());
        assert!(limiter.check_at(later).is_err());
    }
}
