use bae_gpui_bae_kit::{
    available_cloud_providers, decode_code_info_for, BridgeCloudProvider, BridgeCodeInfo,
    BridgeError,
};

/// The cloud providers this app sets up and opens a library on, in the order shown: this
/// build's, without iCloud, which the app has no way to reach.
pub fn app_cloud_providers() -> Vec<BridgeCloudProvider> {
    available_cloud_providers()
        .into_iter()
        .filter(|provider| *provider != BridgeCloudProvider::CloudKit)
        .collect()
}

/// What a restore code or invite says to this app, which refuses one for a
/// provider that [`app_cloud_providers`] leaves out.
pub fn decode_app_code(code: String) -> Result<BridgeCodeInfo, BridgeError> {
    decode_code_info_for(code, &app_cloud_providers())
}
