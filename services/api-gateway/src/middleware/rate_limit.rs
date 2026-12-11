use std::time::Duration;

use tower::limit::RateLimitLayer;

use crate::config::RateLimitConfig;

pub fn layer(config: &RateLimitConfig) -> RateLimitLayer {
    // TODO: add token-bucket burst support (e.g. governor) as traffic patterns mature.
    let requests_per_second = if config.enabled {
        config.requests_per_second.max(1)
    } else {
        // Effectively disabled but still keeps the layer in place for easy rollout.
        u64::MAX / 2
    };

    let _ = config.burst;
    RateLimitLayer::new(requests_per_second, Duration::from_secs(1))
}
