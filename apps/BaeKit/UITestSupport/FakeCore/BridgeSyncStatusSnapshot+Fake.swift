#if DEBUG
    import BaeKit

    extension BridgeSyncStatusSnapshot {
        /// A sync status of a library whose sync has nothing left to do.
        public static func fakeSynced() -> BridgeSyncStatusSnapshot {
            BridgeSyncStatusSnapshot(
                shown: .fixtureSynced,
                setupRunning: false,
                hasCloudHome: true,
                undoneSetup: nil
            )
        }
    }
#endif
