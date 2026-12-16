#if DEBUG
    import BaeKit

    extension BridgeRatingSystems {
        /// Stars for albums and Heart for tracks.
        public static func fake(canChange: Bool) -> BridgeRatingSystems {
            BridgeRatingSystems(
                albums: .stars,
                tracks: .heart,
                canChange: canChange
            )
        }
    }
#endif
