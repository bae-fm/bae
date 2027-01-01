use bae_gpui_bae_kit::{
    available_cloud_providers, decode_code_info_for, usable_cloud_providers, BridgeCloudProvider,
    BridgeCodeInfo, BridgeError,
};

/// Where this app offers to keep a library, in the order shown: this build's places, without
/// iCloud.
pub fn app_cloud_providers() -> Vec<BridgeCloudProvider> {
    without_icloud(available_cloud_providers())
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

    /// The person can choose between two places or more in each edition, the last of which is this
    /// computer.
    #[test]
    fn the_app_offers_this_computer_after_the_cloud_providers() {
        let offered = app_cloud_providers();
        assert!(offered.len() > 1, "{offered:?}");
        assert_eq!(offered.last(), Some(&BridgeCloudProvider::OwnComputer));
        assert!(!offered.contains(&BridgeCloudProvider::CloudKit), "{offered:?}");
    }
}
