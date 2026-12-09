//! A stand-in for the `web-time` crate, which tex-fmt only uses to order its log messages.
//!
//! On `wasm32-unknown-unknown`, `web-time` calls JavaScript's `performance.now()` through
//! wasm-bindgen, and dprint doesn't provide those imports, so the plugin would fail to load.
//! A counter keeps the order the messages were logged in, which is all tex-fmt needs.

use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

static NEXT: AtomicU64 = AtomicU64::new(0);

/// A point in the order of calls to [`Instant::now`], not in time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant(u64);

impl Instant {
  /// Returns an instant later than every one returned before it.
  pub fn now() -> Self {
    Self(NEXT.fetch_add(1, Ordering::Relaxed))
  }
}
