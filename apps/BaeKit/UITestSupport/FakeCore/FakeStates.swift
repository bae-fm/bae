#if DEBUG
    import BaeKit
    import BaeKitServices

    // The states many tests share, as the bridge's own records, so a fake's
    // answers have the shape core sends.

    extension BridgeLibrary {
        /// A library on this device, closed unless `isActive`, which opens
        /// from its own storage unless `state` says otherwise.
        public static func fake(
            id: String = "library-1",
            name: String = "Library",
            state: BridgeLibraryState = .openable(storage: nil),
            isActive: Bool = false,
            offersOpen: Bool = true
        ) -> BridgeLibrary {
            BridgeLibrary(
                id: id,
                name: name,
                path: "/libraries/\(id)",
                state: state,
                isActive: isActive,
                offersOpen: offersOpen
            )
        }
    }

    extension FakeBridgeHost {
        /// A device with no library: the welcome's first screen.
        public static func emptyDevice(line: OwedAnswers = OwedAnswers())
            -> FakeBridgeHost
        {
            FakeBridgeHost(line: line)
        }

        /// A device with one library that opens.
        public static func deviceWithALibrary(
            line: OwedAnswers = OwedAnswers()
        ) -> FakeBridgeHost {
            FakeBridgeHost(line: line, libraries: [.fake()])
        }
    }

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
