//! An open, a setup call or a close reports its steps through these
//! objects. The app makes them on the host, so that it pulls their streams
//! on the host's runtime.

use std::sync::Arc;

use super::BridgeHost;
use crate::{BridgeLibraryClosing, BridgeLibraryLoading, BridgeLibraryOpening, BridgeLibrarySetup};

#[uniffi::export]
impl BridgeLibraryOpening {
    /// An opening whose stream the app pulls on `host`'s runtime.
    #[uniffi::constructor]
    pub fn new(host: Arc<BridgeHost>) -> Arc<Self> {
        crate::screens::library_opening(host.operations.clone())
    }
}

#[uniffi::export]
impl BridgeLibrarySetup {
    /// A setup whose stream the app pulls on `host`'s runtime.
    #[uniffi::constructor]
    pub fn new(host: Arc<BridgeHost>) -> Arc<Self> {
        crate::screens::library_setup(host.operations.clone())
    }
}

#[uniffi::export]
impl BridgeLibraryLoading {
    /// A loading whose streams the app pulls on `host`'s runtime.
    #[uniffi::constructor]
    pub fn new(host: Arc<BridgeHost>) -> Arc<Self> {
        crate::screens::library_loading(host.operations.clone())
    }
}

#[uniffi::export]
impl BridgeLibraryClosing {
    /// A closing whose stream the app pulls on `host`'s runtime, which runs
    /// on after the library's own has ended.
    #[uniffi::constructor]
    pub fn new(host: Arc<BridgeHost>) -> Arc<Self> {
        crate::screens::library_closing(host.operations.clone())
    }
}
