//! File:           server/rate_limit.rs
//! Description:    Defines RateLimiter struct 
//! Programmer:     Caleb Neil, Claude Opus 5.5
//! Created:        2026-11-05
//!
//! # Revisions
//! None
use std::{collections::HashMap, net::IpAddr, sync::Mutex, time::Instant};
use super::error::{Error, ErrorKind, Result};

const CLEANUP_EVERY: u32 = 1000;
/// Rate limiter implementation
/// [`new`]: RateLimiter::new
/// [`check`]: RateLimiter::check
pub struct RateLimiter {
    capacity: f64,
    refill_per_sec: f64,
    state: Mutex<State>,
}
/// State struct
struct State {
    buckets: HashMap<IpAddr, Bucket>,
    calls: u32,
}
/// Bucket struct
struct Bucket {
    tokens: f64,
    last: Instant,
}

impl RateLimiter {
	/// RateLimiter::new: build a rate limiter
	///
	/// # Preconditions
	/// valid capity and refill per second
	///
	/// # Postconditions
	/// RateLimiter is build
	///
	/// # Errors
	/// None
	///
	/// # Panics
	/// Never panics.
    pub fn new(capacity: f64, refill_per_sec: f64) -> Self {
        Self {
            capacity,
            refill_per_sec,
            state: Mutex::new(State { buckets: HashMap::new(), calls: 0 }),
        }
    }


	/// RateLimiter::check: Takes a token from IP's bucket and returns too many requests if bucket is empty
	///
	/// # Preconditions
	/// Valid RateLimiter and IP address
	///
	/// # Postconditions
	/// RateLimiter is checked
	///
	/// # Errors
	/// TooManyRequests error build if IPs bucket is empty
	///
	/// # Panics
	/// Never panics.
    pub fn check(&self, ip: IpAddr) -> Result<()> {
        let now = Instant::now();
        let (capacity, rate) = (self.capacity, self.refill_per_sec);
        let mut state = self.state.lock().unwrap();

        state.calls += 1;
        if state.calls >= CLEANUP_EVERY {
            state.calls = 0;
            state.buckets.retain(|_, b| {
                b.tokens + now.duration_since(b.last).as_secs_f64() * rate < capacity
            });
        }

        let bucket = state.buckets.entry(ip)
            .or_insert(Bucket { tokens: capacity, last: now });

        let elapsed = now.duration_since(bucket.last).as_secs_f64();
        bucket.tokens = (bucket.tokens + elapsed * rate).min(capacity);
        bucket.last = now;

        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            Ok(())
        } else {
            let retry_after = ((1.0 - bucket.tokens) / rate).ceil() as u64;
            Err(Error::new(ErrorKind::TooManyRequests { retry_after }))
        }
    }
}
