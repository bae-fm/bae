#if DEBUG
    import BaeKit

    extension BridgeMessage {
        /// What a restore over this device's copy of a library in the cloud
        /// does.
        public static let restoreFromCloudWarning = BridgeMessage(
            key: "core.sync.restore_device.warning",
            args: []
        )
    }
#endif
