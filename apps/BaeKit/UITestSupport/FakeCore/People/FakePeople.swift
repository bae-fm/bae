#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The people area, which answers the reads of a person's page, its
    /// editor, the pictures sheet and the merge sheet from the state its test
    /// gives (`FakePeopleState`), and records each write.
    public final class FakePeople: BridgePeople, @unchecked Sendable {
        private let line: OwedAnswers
        private let state: FakePeopleState

        public init(line: OwedAnswers, state: FakePeopleState) {
            self.line = line
            self.state = state
            super.init(noHandle: BridgePeople.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:state:)")
        }

        public override func subscribePersonHead() -> PersonHeadSubscription {
            let state = state
            return FakePersonHeadRead(line: line) { id in
                state.person(id, read: "personHead").head
            }
        }

        public override func subscribePersonSections(
            personId: String,
            tilesPerRow: UInt64
        ) -> PersonSectionsSubscription {
            FakePersonSectionsRead(
                line: line,
                value: BridgePersonSections(
                    sections: state.person(personId, read: "personSections")
                        .sections
                )
            )
        }

        public override func subscribePersonShownText(
            personId: String,
            deviceLanguage: String
        ) throws -> PersonShownTextSubscription {
            FakePersonShownTextRead(
                line: line,
                value: state.person(personId, read: "personShownText")
                    .shownText
            )
        }

        public override func subscribePersonEditText()
            -> PersonEditTextSubscription
        {
            let state = state
            return FakePersonEditTextRead(line: line) { request in
                state.person(request.personId, read: "personEditText").editText
            }
        }

        public override func subscribePersonPictures(personId: String)
            -> PersonPicturesSubscription
        {
            FakePersonPicturesRead(
                line: line,
                value: state.person(personId, read: "personPictures").pictures
            )
        }

        public override func subscribePersonSourcePictures(personId: String)
            async throws -> PersonSourcePicturesSubscription
        {
            let person = state.person(personId, read: "personSourcePictures")
            return try await line.call(
                "subscribePersonSourcePictures",
                personId
            ) {
                let read = FakePersonSourcePicturesRead(
                    line: line,
                    value: person.sourcePictures
                )
                read.subscriptionMade()
                return read
            }
        }

        public override func subscribeMergePreview(
            firstId: String,
            secondId: String
        ) -> MergePreviewSubscription {
            FakeMergePreviewRead(
                line: line,
                value: state.mergePreviews.first {
                    $0.first.head.personId == firstId
                        && $0.second.head.personId == secondId
                }
            )
        }

        public override func subscribeCatalogArtistSearch(
            catalog: BridgeLookupCatalog,
            name: String
        ) async throws -> CatalogArtistSearchSubscription {
            let matches = state.catalogMatches[catalog] ?? []
            return try await line.call(
                "subscribeCatalogArtistSearch",
                "\(catalog), \(name)"
            ) {
                let read = FakeCatalogArtistSearchRead(
                    line: line,
                    value: .found(
                        matches: matches,
                        selectedRecordId: matches.first?.recordId
                    )
                )
                read.subscriptionMade()
                return read
            }
        }

        public override func subscribeWorkHead() -> WorkHeadSubscription {
            let state = state
            return FakeWorkHeadRead(line: line) { id in state.work(id)?.work }
        }

        public override func subscribeWorkParts() -> WorkPartsSubscription {
            let state = state
            return FakeWorkPartsRead(line: line) { id in state.work(id)?.parts }
        }

        public override func subscribeWorkReleases() -> WorkReleasesSubscription
        {
            let state = state
            return FakeWorkReleasesRead(line: line) { id in
                state.work(id)?.releases
            }
        }

        public override func subscribeWorkTracks() -> WorkTracksSubscription {
            let state = state
            return FakeWorkTracksRead(line: line) { id in state.work(id)?.tracks
            }
        }

        public override func subscribeWorkSections() -> WorkSectionsSubscription
        {
            let state = state
            return FakeWorkSectionsRead(line: line) { id in
                state.work(id)?.sections
            }
        }

        public override func subscribeListView(
            list: BridgePeopleList,
            first: UInt64,
            last: UInt64
        ) throws -> PeopleListViewSubscription {
            FakePeopleListView(
                line: line,
                value: BridgePeopleListView(start: 0, rows: rows(of: list))
            )
        }

        public override func subscribeListCount(list: BridgePeopleList) throws
            -> PeopleListCountSubscription
        {
            let count = UInt64(rowCount(of: list))
            return FakePeopleListCount(
                line: line,
                value: BridgePeopleListCount(rows: count, items: count)
            )
        }

        public override func editPerson(
            personId: String,
            edit: BridgePersonEdit
        ) async throws {
            try await line.call("editPerson", "\(personId), \(edit)") {}
        }

        public override func mergePeople(
            personId: String,
            otherPersonId: String,
            kept: BridgeKeptName
        ) async throws {
            try await line.call(
                "mergePeople",
                "\(personId), \(otherPersonId), \(kept)"
            ) {}
        }

        // MARK: Lists

        private func mergeCandidates(_ personId: String, _ text: String)
            -> [BridgeMergeCandidate]
        {
            state.mergeCandidates.filter {
                $0.found.artist.personId != personId
                    && (text.isEmpty
                        || $0.found.artist.name
                            .localizedCaseInsensitiveContains(
                                text
                            ))
            }
        }

        private func rows(of list: BridgePeopleList) -> BridgePeopleListRows {
            switch list {
            case .personSection(let personId, let section):
                let person = state.person(personId, read: "personSection")
                switch section {
                case .works:
                    return .personWorks(rows: person.works)
                case .members, .memberOf:
                    return .personMembers(rows: person.members[section] ?? [])
                case .albums, .role:
                    return .albums(rows: person.albums[section] ?? [])
                }
            case .personMerge(let personId, let text):
                return .personMerge(rows: mergeCandidates(personId, text))
            case .composerPage, .artistSearch:
                preconditionFailure(
                    "a fake core's people list \(list) is not faked yet"
                )
            }
        }

        private func rowCount(of list: BridgePeopleList) -> Int {
            switch rows(of: list) {
            case .albums(let rows): rows.count
            case .personWorks(let rows): rows.count
            case .personMembers(let rows): rows.count
            case .personMerge(let rows): rows.count
            default:
                preconditionFailure(
                    "a fake core's people list \(list) has no row count"
                )
            }
        }
    }
#endif
