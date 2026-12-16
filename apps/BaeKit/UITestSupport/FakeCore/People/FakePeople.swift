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

        private let mergeAnswers: [String: [BridgeMergeCandidate]]
        private let editor: FakePersonEditor?
        private let heads = Recorded<[String: BridgePersonHead]>([:])
        private let headReads = CallLog<FakePersonHeadRead>()
        private let pictures: FakePersonPictures

        init(
            line: OwedAnswers,
            state: FakePeopleState,
            mergeAnswers: [String: [BridgeMergeCandidate]],
            editor: FakePersonEditor?
        ) {
            self.line = line
            self.state = state
            self.mergeAnswers = mergeAnswers
            self.editor = editor
            pictures = FakePersonPictures(
                line: line,
                state: state,
                editor: editor
            )
            super.init(noHandle: BridgePeople.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:state:)")
        }

        public override func subscribePersonHead() -> PersonHeadSubscription {
            let read = FakePersonHeadRead(line: line) { [state, heads] id in
                heads.value[id] ?? state.person(id, read: "personHead").head
            }
            headReads.record(read)
            return read
        }

        public override func subscribePersonSections(
            personId: String,
            tilesPerRow: UInt64
        ) -> PersonSectionsSubscription {
            personSections(personId: personId, tilesPerRow: tilesPerRow)
        }

        public override func subscribePersonShownText(
            personId: String,
            deviceLanguage: String
        ) throws -> PersonShownTextSubscription {
            line.record(
                "subscribePersonShownText",
                "\(personId), \(deviceLanguage)"
            )
            return FakePersonShownTextRead(
                line: line,
                value: state.person(personId, read: "personShownText")
                    .shownText
            )
        }

        public override func subscribePersonEditText()
            -> PersonEditTextSubscription
        {
            FakePersonEditTextRead(line: line) { [state, editor] request in
                let person = state.person(
                    request.personId,
                    read: "personEditText"
                )
                return editor?.text(request.language) ?? person.editText
            }
        }

        public override func subscribePersonPictures(personId: String)
            -> PersonPicturesSubscription
        {
            pictures.subscribePersonPictures(personId: personId)
        }

        public override func subscribePersonPicture(
            personId: String,
            pictureId: String
        )
            -> PersonPictureSubscription
        {
            pictures.subscribePersonPicture(
                personId: personId,
                pictureId: pictureId
            )
        }

        public override func subscribeSourcePictureKept(
            personId: String,
            url: String
        )
            -> SourcePictureKeptSubscription
        {
            pictures.subscribeSourcePictureKept(personId: personId, url: url)
        }

        public override func keepPersonSourcePicture(
            personId: String,
            url: String
        )
            async throws -> String
        {
            try await pictures.keepPersonSourcePicture(
                personId: personId,
                url: url
            )
        }

        public override func removePersonPicture(
            personId: String,
            pictureId: String
        )
            async throws
        {
            try await pictures.removePersonPicture(
                personId: personId,
                pictureId: pictureId
            )
        }

        public override func setMainPersonPicture(
            personId: String,
            pictureId: String
        )
            async throws
        {
            try await pictures.setMainPersonPicture(
                personId: personId,
                pictureId: pictureId
            )
        }

        public override func subscribePersonSourceMenus(
            personId: String,
            language: String?
        )
            async throws -> PersonSourceMenusSubscription
        {
            try await personSourceMenus(personId: personId, language: language)
        }

        public override func sourcePictureBytes(url: String) async throws
            -> Data
        {
            try await pictures.sourcePictureBytes(url: url)
        }

        public override func subscribePersonSourcePictures(personId: String)
            async throws -> PersonSourcePicturesSubscription
        {
            try await pictures.subscribePersonSourcePictures(personId: personId)
        }

        public override func subscribeMergePreview(
            firstId: String,
            secondId: String
        ) -> MergePreviewSubscription {
            mergePreview(firstId: firstId, secondId: secondId)
        }

        public override func subscribeCatalogArtistSearch(
            catalog: BridgeLookupCatalog,
            name: String
        ) async throws -> CatalogArtistSearchSubscription {
            try await catalogArtistSearch(catalog: catalog, name: name)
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
            peopleListView(list: list, first: first, last: last)
        }

        public override func subscribeListCount(list: BridgePeopleList) throws
            -> PeopleListCountSubscription
        {
            peopleListCount(list: list)
        }

        public override func editPerson(
            personId: String,
            edit: BridgePersonEdit
        ) async throws {
            try await line.call("editPerson", "\(personId), \(edit)") {
                if let editor { publishHead(editor.editedHead, for: personId) }
            }
        }

        public override func mergePeople(
            personId: String,
            otherPersonId: String,
            kept: BridgeKeptName
        ) async throws {
            try await line.call(
                "mergePeople",
                "\(personId), \(otherPersonId), \(kept)"
            ) {
                if let editor { publishHead(editor.mergedHead, for: personId) }
            }
        }

        public override func linkPersonCatalogRecord(
            personId: String,
            catalog: BridgeLookupCatalog,
            recordId: String
        )
            async throws
        {
            try await line.call(
                "linkPersonCatalogRecord",
                "\(personId), \(catalog), \(recordId)"
            ) { [self] in
                guard let editor else {
                    preconditionFailure(
                        "the test gave no link answer for \(personId)"
                    )
                }
                publishHead(editor.linkedHead, for: personId)
            }
        }
    }

    extension FakePeople {
        private func personSections(
            personId: String,
            tilesPerRow: UInt64
        ) -> PersonSectionsSubscription {
            line.record(
                "subscribePersonSections",
                "\(personId), \(tilesPerRow)"
            )
            return FakePersonSectionsRead(
                line: line,
                value: BridgePersonSections(
                    sections: state.person(personId, read: "personSections")
                        .sections
                )
            )
        }

        private func peopleListView(
            list: BridgePeopleList,
            first: UInt64,
            last: UInt64
        ) -> PeopleListViewSubscription {
            line.record(
                "people.subscribeListView",
                "\(list), \(first), \(last)"
            )
            return FakePeopleListView(
                line: line,
                value: BridgePeopleListView(start: 0, rows: rows(of: list))
            )
        }

        private func peopleListCount(list: BridgePeopleList)
            -> PeopleListCountSubscription
        {
            line.record("people.subscribeListCount", "\(list)")
            let count = UInt64(rowCount(of: list))
            return FakePeopleListCount(
                line: line,
                value: BridgePeopleListCount(
                    rows: count,
                    items: {
                        if case .personWorks(let rows) = rows(of: list) {
                            return UInt64(rows.count { !$0.part })
                        }
                        return count
                    }()
                )
            )
        }

        private func mergeCandidates(_ personId: String, _ text: String)
            -> [BridgeMergeCandidate]
        {
            if editor != nil {
                _ = state.person(personId, read: "personMerge")
                guard let rows = mergeAnswers[text] else {
                    preconditionFailure(
                        "the test gave no merge candidates for \(personId), \(text)"
                    )
                }
                return rows
            }
            return state.mergeCandidates.filter {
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

    extension FakePeople {
        private func personSourceMenus(
            personId: String,
            language: String?
        )
            async throws -> PersonSourceMenusSubscription
        {
            _ = state.person(personId, read: "personSourceMenus")
            guard let editor else {
                preconditionFailure(
                    "the test gave no source menus for \(personId)"
                )
            }
            return try await line.callOnMainActor(
                "subscribePersonSourceMenus",
                "\(personId), \(language ?? "")"
            ) {
                FakePersonSourceMenusRead(line: line, value: editor.sourceMenus)
            }
        }

        private func mergePreview(
            firstId: String,
            secondId: String
        ) -> MergePreviewSubscription {
            line.record("subscribeMergePreview", "\(firstId), \(secondId)")
            return FakeMergePreviewRead(
                line: line,
                value: (editor?.mergePreview)
                    .flatMap { preview in
                        preview.first.head.personId == firstId
                            && preview.second.head.personId == secondId
                            ? preview : nil
                    }
                    ?? state.mergePreviews.first {
                        $0.first.head.personId == firstId
                            && $0.second.head.personId == secondId
                    }
            )
        }

        private func catalogArtistSearch(
            catalog: BridgeLookupCatalog,
            name: String
        ) async throws -> CatalogArtistSearchSubscription {
            let matches = state.catalogMatches[catalog] ?? []
            return try await line.callOnMainActor(
                "subscribeCatalogArtistSearch",
                "\(catalog), \(name)"
            ) {
                FakeCatalogArtistSearchRead(
                    line: line,
                    value: catalogAnswer(catalog, name: name, matches: matches)
                )
            }
        }

        private func catalogAnswer(
            _ catalog: BridgeLookupCatalog,
            name: String,
            matches: [BridgeCatalogArtistMatch]
        ) -> BridgeCatalogSearchState {
            if let editor {
                if catalog == .discogs { return .needsKey }
                guard let value = editor.catalog[name] else {
                    preconditionFailure(
                        "the test gave no search answer for \(name)"
                    )
                }
                return value
            }
            return .found(
                matches: matches,
                selectedRecordId: matches.first?.recordId
            )
        }

        private func publishHead(_ head: BridgePersonHead, for id: String) {
            heads.change { $0[id] = head }
            for read in headReads.all { read.changed(id: id) }
        }
    }
#endif
