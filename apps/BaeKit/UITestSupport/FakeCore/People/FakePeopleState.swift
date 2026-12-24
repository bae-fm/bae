#if DEBUG
    import BaeKit
    import BaeKitStore

    /// What core answers the people reads of a `FakeAppHandle`: the artists
    /// and composers lists, each person's page, and what the merge sheet and
    /// the catalog search list.
    public struct FakePeopleState: Sendable {
        public var artists: [BridgeArtistSummary]
        public var composers: [BridgeComposerSummary]
        public var persons: [FakePerson]
        /// The pages of the works the library lists, each answering the work
        /// page's reads.
        public var works: [FakeWorkPage]
        /// Everyone the merge sheet's field can find, each page's own person
        /// left out of its list.
        public var mergeCandidates: [BridgeMergeCandidate]
        /// What merging two people shows, for each pair the test names.
        public var mergePreviews: [BridgeMergePreview]
        /// The artists each catalog lists under any name.
        public var catalogMatches:
            [BridgeLookupCatalog: [BridgeCatalogArtistMatch]]
        /// The artist picker results for each text the test types.
        public var artistMatches: [String: [BridgeArtistSearchResult]] = [:]
        /// What the two catalogs' combined read for a name typed into an artist
        /// picker answers, in turn: an answer or a failed read.
        public var catalogPeople:
            [String: [Result<BridgeCatalogPeopleState, BridgeError>]] = [:]

        public init(
            artists: [BridgeArtistSummary] = [],
            composers: [BridgeComposerSummary] = [],
            persons: [FakePerson] = [],
            works: [FakeWorkPage] = [],
            mergeCandidates: [BridgeMergeCandidate] = [],
            mergePreviews: [BridgeMergePreview] = [],
            catalogMatches: [BridgeLookupCatalog: [BridgeCatalogArtistMatch]] =
                [:]
        ) {
            self.artists = artists
            self.composers = composers
            self.persons = persons
            self.works = works
            self.mergeCandidates = mergeCandidates
            self.mergePreviews = mergePreviews
            self.catalogMatches = catalogMatches
        }

        /// The page the test gave for `workId`; none answers as core does for
        /// a work the library lacks.
        func work(_ workId: String) -> FakeWorkPage? {
            works.first(where: { $0.work.workId == workId })
        }

        static func require(_ state: Self?, for call: String, line: OwedAnswers)
            throws -> Self
        {
            guard let state else {
                throw line.fail("The test gave no people fixture for \(call)")
            }
            return state
        }

        /// The page the test gave for `personId`. A missing page is a mistake
        /// of the test's setup, so it stops the test and names the read.
        func person(_ personId: String, read: String, line: OwedAnswers) throws
            -> FakePerson
        {
            guard let person = persons.first(where: { $0.personId == personId })
            else {
                throw line.fail(
                    "The \(read) read requested person \(personId), but the test gave no page for that person"
                )
            }
            return person
        }
    }
#endif
