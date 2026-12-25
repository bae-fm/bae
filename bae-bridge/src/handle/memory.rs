//! Giving back the memory the open library's store keeps cached.

use super::*;

forward! { AppHandle: read this => {
    /// Give back the memory the library's store keeps cached. Phones call it
    /// when the OS warns of low memory and when the app leaves the screen:
    /// Android from `onTrimMemory`, and the iPhone app on a memory warning and
    /// as it goes to the background. Safe at any time; it never waits for a
    /// write. Reads after it load what they need again.
    fn release_memory() -> () {
        Ok(this.library.store().release_memory().await.map_err(bae_app_base::LibraryError::from)?)
    }
} }
