#if DEBUG
    extension BridgeLibraryListing {
        /// The listing core answers on a device with `libraries`, for a stub
        /// or fake that stands in for core.
        public static func stub(_ libraries: [BridgeLibrary]) -> Self {
            Self(
                libraries: libraries,
                hasLibraries: !libraries.isEmpty,
                activeNeighbors: nil
            )
        }
    }
#endif
