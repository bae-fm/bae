use bae_gpui_bae_kit::{available_cloud_providers, BridgeCloudProvider};

/// The cloud providers this app sets up and opens a library on, in the order shown: this
/// build's, without iCloud, which the app has no way to reach.
pub fn app_cloud_providers() -> Vec<BridgeCloudProvider> {
    available_cloud_providers()
        .into_iter()
        .filter(|provider| *provider != BridgeCloudProvider::CloudKit)
        .collect()
}
