//! A release's gallery as a live read on [`AppServices`].

use super::*;

impl AppServices {
    /// The gallery of the release the subscription is set to, as it changes;
    /// see [`crate::live_reads::subscribe_release_gallery`].
    pub fn subscribe_release_gallery(&self) -> crate::live_reads::LiveReleaseGallery {
        crate::live_reads::subscribe_release_gallery(&self.library.manager(), &self.library.views())
    }
}
