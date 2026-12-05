use std::{collections::HashMap, net::IpAddr, sync::Mutex, time::Instant};
use super::error::{Error, ErrorKind, Result};

const CLEANUP_EVERY: u32 = 1000;

pub struct RateLimiter {
    capacity: f64,
    refill_per_sec: f64,
    state: Mutex<State>,
}

struct State {
    buckets: HashMap<IpAddr, Bucket>,
    calls: u32,
}

struct Bucket {
    tokens: f64,
    last: Instant,
}

impl RateLimiter {
    pub fn new(capacity: f64, refill_per_sec: f64) -> Self {
        Self {
            capacity,
            refill_per_sec,
            state: Mutex::new(State { buckets: HashMap::new(), calls: 0 }),
        }
    }

    // Takes a token from the IP's bucket and returns 
    // TooManyRequests if the bucket is empty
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
