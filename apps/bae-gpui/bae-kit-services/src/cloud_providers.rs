use bae_gpui_bae_kit::{
    available_cloud_providers, decode_code_info_for, usable_cloud_providers, BridgeCloudProvider,
    BridgeCodeInfo, BridgeError,
};

/// The cloud providers this app sets up a library on, in the order shown: this build's, without
/// iCloud. A build for macOS also offers the Mac itself, which this app has no setup for.
pub fn app_cloud_providers() -> Vec<BridgeCloudProvider> {
    let mut providers = without_icloud(available_cloud_providers());
    providers.retain(|provider| *provider != BridgeCloudProvider::OwnComputer);
    providers
}

/// `providers` without iCloud, which the app has no way to reach.
fn without_icloud(providers: Vec<BridgeCloudProvider>) -> Vec<BridgeCloudProvider> {
    providers.into_iter().filter(|provider| *provider != BridgeCloudProvider::CloudKit).collect()
}

/// What a restore code or invite says to this app, which refuses one for a library stored where
/// this app can't reach it.
pub fn decode_app_code(code: String) -> Result<BridgeCodeInfo, BridgeError> {
    decode_code_info_for(code, &without_icloud(usable_cloud_providers()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The app sets up no library on the computer it runs on, and uses one that another computer
    /// keeps.
    #[test]
    fn the_app_uses_a_library_on_a_computer_and_offers_none() {
        let offered = app_cloud_providers();
        assert!(!offered.contains(&BridgeCloudProvider::OwnComputer), "{offered:?}");
        let usable = without_icloud(usable_cloud_providers());
        assert!(usable.contains(&BridgeCloudProvider::OwnComputer), "{usable:?}");
    }
}
