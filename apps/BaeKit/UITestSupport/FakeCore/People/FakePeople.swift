#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore
    import Foundation

    /// The people area, which answers the reads of a person's page, its
    /// editor, the pictures sheet and the merge sheet from the state its test
    /// gives (`FakePeopleState`), and records each write.
    public final class FakePeople: BridgePeople, @unchecked Sendable {
        private let line: OwedAnswers
        private let state: FakePeopleState

        private let works: [WorkPageValue]
        private let mergeAnswers: [String: [BridgeMergeCandidate]]
        private let editor: FakePersonEditor?
        private let heads = Recorded<[String: BridgePersonHead]>([:])
        private let headReads = CallLog<FakePersonHeadRead>()
        private let changedPictures = Recorded<[String: BridgePersonPictures]>(
            [:])
        private let picturesReads = CallLog<
            (personId: String, read: FakePersonPicturesRead)
        >()
        private let keptReads = CallLog<
            (personId: String, url: String, read: FakeSourcePictureKeptRead)
        >()

        init(
            line: OwedAnswers,
            state: FakePeopleState,
            workPages: [WorkPageValue],
            mergeAnswers: [String: [BridgeMergeCandidate]],
            editor: FakePersonEditor?
        ) {
            self.line = line
            self.state = state
            works = workPages
            self.mergeAnswers = mergeAnswers
            self.editor = editor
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
            line.record("subscribePersonPictures", personId)
            let read = FakePersonPicturesRead(
                line: line,
                value: pictures(for: personId)
            )
            picturesReads.record((personId, read))
            return read
        }

        public override func subscribePersonPicture(
            personId: String,
            pictureId: String
        )
            -> PersonPictureSubscription
        {
            line.record("subscribePersonPicture", "\(personId), \(pictureId)")
            let picture = pictures(for: personId).pictures
                .first { $0.pictureId == pictureId }
            return FakePersonPictureRead(line: line, value: picture)
        }

        public override func subscribeSourcePictureKept(
            personId: String,
            url: String
        )
            -> SourcePictureKeptSubscription
        {
            line.record("subscribeSourcePictureKept", "\(personId), \(url)")
            let read = FakeSourcePictureKeptRead(
                line: line,
                value: pictures(for: personId).pictures
                    .contains { $0.originUrl == url }
            )
            keptReads.record((personId, url, read))
            return read
        }

        private func pictures(for id: String) -> BridgePersonPictures {
            changedPictures.value[id] ?? initialPictures(for: id)
        }

        private func initialPictures(for id: String) -> BridgePersonPictures {
            let person = state.person(id, read: "personPictures")
            return editor?.pictures ?? person.pictures
        }

        private func updatePictures(
            for id: String,
            change: (inout [BridgePersonPicture]) -> Void
        ) {
            let initial = initialPictures(for: id)
            let (previous, updated) = changedPictures.change { states in
                let previous = states[id] ?? initial
                var items = previous.pictures
                change(&items)
                let updated = BridgePersonPictures(
                    pictures: items,
                    count: UInt32(items.count)
                )
                states[id] = updated
                return (previous, updated)
            }
            for read in picturesReads.all where read.personId == id {
                read.read.owe(updated)
            }
            for read in keptReads.all where read.personId == id {
                let before = previous.pictures.contains {
                    $0.originUrl == read.url
                }
                let after = updated.pictures.contains {
                    $0.originUrl == read.url
                }
                if before != after { read.read.owe(after) }
            }
        }

        public override func keepPersonSourcePicture(
            personId: String,
            url: String
        )
            async throws -> String
        {
            try await line.call(
                "keepPersonSourcePicture",
                "\(personId), \(url)"
            ) { [self] in
                let id = "copied-source-picture"
                updatePictures(for: personId) { pictures in
                    pictures.append(
                        BridgePersonPicture(
                            pictureId: id,
                            image: nil,
                            isMain: pictures.isEmpty,
                            originUrl: url
                        )
                    )
                }
                return id
            }
        }

        public override func removePersonPicture(
            personId: String,
            pictureId: String
        )
            async throws
        {
            try await line.call(
                "removePersonPicture",
                "\(personId), \(pictureId)"
            ) { [self] in
                updatePictures(for: personId) { pictures in
                    pictures.removeAll { $0.pictureId == pictureId }
                    if !pictures.contains(where: \.isMain), !pictures.isEmpty {
                        pictures[0].isMain = true
                    }
                }
            }
        }

        public override func setMainPersonPicture(
            personId: String,
            pictureId: String
        )
            async throws
        {
            try await line.call(
                "setMainPersonPicture",
                "\(personId), \(pictureId)"
            ) { [self] in
                updatePictures(for: personId) { pictures in
                    for index in pictures.indices {
                        pictures[index].isMain =
                            pictures[index].pictureId == pictureId
                    }
                }
            }
        }

        public override func subscribePersonSourceMenus(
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

        public override func sourcePictureBytes(url: String) async throws
            -> Data
        {
            try await line.call("sourcePictureBytes", url) { [editor] in
                guard let image = editor?.sourceImage else {
                    preconditionFailure("the test gave no bytes for \(url)")
                }
                return image
            }
        }

        public override func subscribePersonSourcePictures(personId: String)
            async throws -> PersonSourcePicturesSubscription
        {
            let person = state.person(personId, read: "personSourcePictures")
            return try await line.callOnMainActor(
                "subscribePersonSourcePictures",
                personId
            ) {
                FakePersonSourcePicturesRead(
                    line: line,
                    value: editor?.sourcePictures ?? person.sourcePictures
                )
            }
        }

        public override func subscribeMergePreview(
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

        public override func subscribeCatalogArtistSearch(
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

        public override func subscribeListView(
            list: BridgePeopleList,
            first: UInt64,
            last: UInt64
        ) throws -> PeopleListViewSubscription {
            line.record(
                "people.subscribeListView",
                "\(list), \(first), \(last)"
            )
            return FakePeopleListView(
                line: line,
                value: BridgePeopleListView(start: 0, rows: rows(of: list))
            )
        }

        public override func subscribeListCount(list: BridgePeopleList) throws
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

        private func publishHead(_ head: BridgePersonHead, for id: String) {
            heads.change { $0[id] = head }
            for read in headReads.all { read.changed(id: id) }
        }

        private func work(_ id: String) -> WorkPageValue {
            guard let work = works.first(where: { $0.work.workId == id }) else {
                preconditionFailure("the test gave no work page for \(id)")
            }
            return work
        }

        public override func subscribeWorkHead() -> WorkHeadSubscription {
            FakeWorkHeadRead(line: line) { [self] id in work(id).work }
        }

        public override func subscribeWorkParts() -> WorkPartsSubscription {
            FakeWorkPartsRead(line: line) { [self] id in work(id).parts }
        }

        public override func subscribeWorkReleases() -> WorkReleasesSubscription
        {
            FakeWorkReleasesRead(line: line) { [self] id in work(id).releases }
        }

        public override func subscribeWorkTracks() -> WorkTracksSubscription {
            FakeWorkTracksRead(line: line) { [self] id in work(id).tracks }
        }

        public override func subscribeWorkSections() -> WorkSectionsSubscription
        {
            FakeWorkSectionsRead(line: line) { [self] id in work(id).sections }
        }

        // MARK: Lists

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
    private final class FakeWorkHeadRead: WorkHeadSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let answer: @Sendable (String) -> BridgeWorkSummary
        private let values: PullQueue<BridgeWorkHeadSnapshot>

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) -> BridgeWorkSummary
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(line: line, name: "WorkHeadSubscription")
            super.init(noHandle: WorkHeadSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("workHead.setId", id)
            values.owe(BridgeWorkHeadSnapshot(id: id, value: answer(id)))
        }

        override func next() async throws -> BridgeWorkHeadSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

    private final class FakeWorkPartsRead: WorkPartsSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let answer: @Sendable (String) -> [BridgeWorkSummary]
        private let values: PullQueue<BridgeWorkPartsSnapshot>

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) -> [BridgeWorkSummary]
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(line: line, name: "WorkPartsSubscription")
            super.init(noHandle: WorkPartsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("workParts.setId", id)
            values.owe(BridgeWorkPartsSnapshot(id: id, value: answer(id)))
        }

        override func next() async throws -> BridgeWorkPartsSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

    private final class FakeWorkReleasesRead: WorkReleasesSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let answer: @Sendable (String) -> [BridgeWorkReleaseSummary]
        private let values: PullQueue<BridgeWorkReleasesSnapshot>

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) -> [BridgeWorkReleaseSummary]
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(line: line, name: "WorkReleasesSubscription")
            super.init(noHandle: WorkReleasesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("workReleases.setId", id)
            values.owe(BridgeWorkReleasesSnapshot(id: id, value: answer(id)))
        }

        override func next() async throws -> BridgeWorkReleasesSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

    private final class FakeWorkTracksRead: WorkTracksSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let answer: @Sendable (String) -> [BridgeListedTrack]
        private let values: PullQueue<BridgeWorkTracksSnapshot>

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) -> [BridgeListedTrack]
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(line: line, name: "WorkTracksSubscription")
            super.init(noHandle: WorkTracksSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("workTracks.setId", id)
            values.owe(BridgeWorkTracksSnapshot(id: id, value: answer(id)))
        }

        override func next() async throws -> BridgeWorkTracksSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

    private final class FakeWorkSectionsRead: WorkSectionsSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let answer: @Sendable (String) -> BridgeWorkSections
        private let values: PullQueue<BridgeWorkSectionsSnapshot>

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) -> BridgeWorkSections
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(line: line, name: "WorkSectionsSubscription")
            super.init(noHandle: WorkSectionsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("workSections.setId", id)
            values.owe(BridgeWorkSectionsSnapshot(id: id, value: answer(id)))
        }

        override func next() async throws -> BridgeWorkSectionsSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

#endif
