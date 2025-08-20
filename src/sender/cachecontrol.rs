use std::time::SystemTime;

use flute::sender::CacheControl;

#[repr(u8)]
#[allow(dead_code)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CCacheControlMode {
    /// No caching is allowed.
    CacheControlNoCache = 0,
    /// The cache may be stale.
    CacheControlMaxStale = 1,
    /// The cache expires after a certain duration.
    CacheControlExpires = 2,
    /// The cache expires at a specific time.
    CacheControlExpiresAt = 3,
}

#[repr(C)]
pub struct CCacheControl {
    pub mode: CCacheControlMode,
    /// The parameter for the cache control mode, in milliseconds.
    /// For `CacheControlExpires`, this is the duration after which the cache expires.
    /// For `CacheControlExpiresAt`, this is the absolute UNIX time at which the cache expires.
    /// For `CacheControlNoCache` and `CacheControlMaxStale`, this is unused and should be set to 0.
    pub param: u64,
}

impl CCacheControl {
    pub fn to_cache_control(&self) -> Option<CacheControl> {
        match self.mode {
            CCacheControlMode::CacheControlNoCache => Some(CacheControl::NoCache),
            CCacheControlMode::CacheControlMaxStale => Some(CacheControl::MaxStale),
            CCacheControlMode::CacheControlExpires => Some(CacheControl::Expires(
                std::time::Duration::from_millis(self.param),
            )),
            CCacheControlMode::CacheControlExpiresAt => Some(CacheControl::ExpiresAt(
                SystemTime::UNIX_EPOCH + std::time::Duration::from_millis(self.param),
            )),
        }
    }
}
