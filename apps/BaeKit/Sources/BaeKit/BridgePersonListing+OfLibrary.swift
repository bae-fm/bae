#if DEBUG
    import Foundation

    extension BridgePersonListing {
        /// The listing of a page whose catalogs list nothing beyond the
        /// library's `sections`, with each list saved whole, for tests and
        /// shots. Debug builds only.
        public static func ofLibrary(_ sections: [BridgePersonSection]) -> Self
        {
            BridgePersonListing(
                sections: sections.map { section in
                    BridgeListedSection(
                        kind: section.kind,
                        count: section.count,
                        held: section.count,
                        shown: section.shown,
                        most: section.most,
                        showsSeeAll: section.showsSeeAll,
                        discogsPages: BridgeMembershipDiscogsPages(
                            personPage: nil,
                            seeAll: nil
                        )
                    )
                },
                albums: .whole,
                works: .whole,
                roles: .whole
            )
        }
    }
#endif
