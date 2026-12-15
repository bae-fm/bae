#if DEBUG
    import BaeKit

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
#endif
