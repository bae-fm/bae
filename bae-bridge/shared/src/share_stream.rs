//! The stream of how far running work has got, from 0 to 1, that a ring
//! fills from: a release save's measuring, a picture's read and a track's
//! save.

use std::sync::Arc;

use crate::fast_value_stream::StreamPulls;

crate::fast_value_stream! {
    ShareStream => f64, change: ShareChange
}

/// The stream over `pulls`, for the feed that writes it.
pub fn share_stream(pulls: StreamPulls<f64>) -> Arc<ShareStream> {
    ShareStream::over(pulls)
}
