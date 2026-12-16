#if DEBUG
    import BaeKit
    import BaeKitStore

    /// What core answers the people reads of a `FakeAppHandle`: the artists
    /// and composers lists, each person's page, and what the merge sheet and
    /// the catalog search list. A later area of the fake, such as a work's
    /// page, adds its state here.
    public struct FakePeopleState: Sendable {
        public var artists: [BridgeArtistSummary]
        public var composers: [BridgeComposerSummary]
        public var persons: [FakePerson]
        /// Everyone the merge sheet's field can find, each page's own person
        /// left out of its list.
        public var mergeCandidates: [BridgeMergeCandidate]
        /// What merging two people shows, for each pair the test names.
        public var mergePreviews: [BridgeMergePreview]
        /// The artists each catalog lists under any name.
        public var catalogMatches:
            [BridgeLookupCatalog: [BridgeCatalogArtistMatch]]

        public init(
            artists: [BridgeArtistSummary] = [],
            composers: [BridgeComposerSummary] = [],
            persons: [FakePerson] = [],
            mergeCandidates: [BridgeMergeCandidate] = [],
            mergePreviews: [BridgeMergePreview] = [],
            catalogMatches: [BridgeLookupCatalog: [BridgeCatalogArtistMatch]] =
                [:]
        ) {
            self.artists = artists
            self.composers = composers
            self.persons = persons
            self.mergeCandidates = mergeCandidates
            self.mergePreviews = mergePreviews
            self.catalogMatches = catalogMatches
        }

        /// The page the test gave for `personId`. A missing page is a mistake
        /// of the test's setup, so it stops the test and names the read.
        func person(_ personId: String, read: String) -> FakePerson {
            guard let person = persons.first(where: { $0.personId == personId })
            else {
                preconditionFailure(
                    "a fake core's \(read) read asked person \(personId), which its test gave no person page"
                )
            }
            return person
        }
    }
#endif
