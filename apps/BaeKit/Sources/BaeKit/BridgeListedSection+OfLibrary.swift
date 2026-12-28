#if DEBUG
    import Foundation

    extension BridgeListedSection {
        /// A section whose catalogs list nothing beyond what the library
        /// holds, for tests and shots. Debug builds only.
        public static func ofLibrary(
            kind: BridgePersonSectionKind,
            count: UInt64,
            shown: UInt64,
            most: UInt64,
            showsSeeAll: Bool
        ) -> Self {
            BridgeListedSection(
                kind: kind,
                count: count,
                held: count,
                shown: shown,
                most: most,
                showsSeeAll: showsSeeAll,
                discogsPage: nil
            )
        }
    }
#endif
