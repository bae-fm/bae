#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The merge sheet's search as the fake answers it: the people each text
    /// finds, or the failure a test sets.
    public struct FakeMergeFind: Sendable {
        /// The people each text finds.
        let answers: [String: [BridgeMergeCandidate]]
        /// What the read of the found people fails with, when a test sets it.
        public let error = Recorded<BridgeError?>(nil)
    }

    // One override for each call of the bridge's people object that the
    // tests use.
    // swiftlint:disable type_body_length
    /// The people area, which answers the reads of a person's page, its
    /// editor, the pictures sheet and the merge sheet from the state its test
    /// gives (`FakePeopleState`), and records each write.
    public final class FakePeople: BridgePeople, @unchecked Sendable {
        private let line: OwedAnswers
        private let state: FakePeopleState?

        /// What the merge sheet's search answers.
        public let mergeFind: FakeMergeFind
        private let editor: FakePersonEditor?
        private let heads = Recorded<[String: BridgePersonHead?]>([:])
        private let previewReads = CallLog<FakeMergePreviewRead>()
        private let headReads = CallLog<FakePersonHeadRead>()
        private let sourceMenusReads = CallLog<FakePersonSourceMenusRead>()
        private let artistSearchReads = CallLog<FakeCatalogArtistSearchRead>()
        private let catalogPeopleReads = FakeCatalogPeopleReads()
        private let lists: FakePeopleListReads
        private let sectionReads = CallLog<FakePersonSectionsRead>()
        private let listingReads: FakePersonListingReads
        private let workPartsReads = CallLog<FakeWorkPartsRead>()
        let workTrackReads = CallLog<FakeWorkTracksRead>()
        private let workHeadReads = CallLog<FakeWorkHeadRead>()
        private let removedWorks = Recorded<Set<String>>([])
        /// The pages of the works the library lacks, by MusicBrainz id.
        public let lackedWorks = Recorded<[String: BridgeLackedWork]>([:])
        let currentTrack = Recorded<FakeCurrentTrack?>(nil)
        private let pictures: FakePersonPictures
        /// What a save of a person's editor fails with, when a test sets it.
        public let editPersonError = Recorded<BridgeError?>(nil)
        /// What linking a catalog record fails with, when a test sets it.
        public let linkRecordError = Recorded<BridgeError?>(nil)
        /// What a merge of two people fails with, when a test sets it.
        public let mergePeopleError = Recorded<BridgeError?>(nil)
        /// What the read of a merge preview fails with, when a test sets it.
        public let mergePreviewError = Recorded<BridgeError?>(nil)
        /// What keeping a picture, a picked file or a source's, fails with,
        /// when a test sets it.
        public let keepPictureError = Recorded<BridgeError?>(nil)
        /// What the read of a work's head fails with, when a test sets it.
        public let workHeadError = Recorded<BridgeError?>(nil)
        /// What the read of a section's rows fails with, when a test sets it.
        public let personSectionError = Recorded<BridgeError?>(nil)

        init(
            line: OwedAnswers,
            state: FakePeopleState?,
            mergeAnswers: [String: [BridgeMergeCandidate]],
            editor: FakePersonEditor?
        ) {
            self.line = line
            self.state = state
            mergeFind = FakeMergeFind(answers: mergeAnswers)
            self.editor = editor
            pictures = .init(
                line: line,
                state: state,
                editor: editor,
                keepError: keepPictureError
            )
            lists = .init(line: line)
            listingReads = .init(line: line)
            super.init(noHandle: BridgePeople.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:state:)")
        }

        public override func openPersonPage(
            personId: String
        ) -> BridgeOpenPersonPage {
            line.record("openPersonPage", personId)
            return FakeOpenPersonPage(line: line, personId: personId)
        }

        public override func subscribePersonHead() -> PersonHeadSubscription {
            line.record("subscribePersonHead")
            let read = FakePersonHeadRead(line: line, answer: answerHead)
            headReads.record(read)
            return read
        }

        public override func subscribePersonSections(
            personId: String,
            albumLayout: BridgeAlbumLayout
        ) -> PersonSectionsSubscription {
            line.record(
                "subscribePersonSections",
                "\(personId), \(albumLayout)"
            )
            return sectionsRead(personId, albumLayout: albumLayout)
        }

        public override func subscribePersonListing(
            personId: String,
            albumLayout: BridgeAlbumLayout
        ) -> PersonListingSubscription {
            line.record(
                "subscribePersonListing",
                "\(personId), \(albumLayout)"
            )
            return listingReads.listing(
                personId: personId,
                albumLayout: albumLayout,
                result: Result { try listing(for: personId) }
            )
        }

        public override func subscribePersonListingView(
            personId: String,
            section: BridgeCataloguedSection,
            rows: BridgeRowsOnScreen
        ) throws -> PersonListingViewSubscription {
            let list = FakeListedSection(personId: personId, section: section)
            line.record(
                "people.subscribePersonListingView",
                "\(list), \(rows.recorded)"
            )
            return listingReads.view(of: list, answer: listingAnswer(of: list))
        }

        public override func subscribePersonListingCount(
            personId: String,
            section: BridgeCataloguedSection
        ) throws -> PeopleListCountSubscription {
            let list = FakeListedSection(personId: personId, section: section)
            line.record("people.subscribePersonListingCount", "\(list)")
            return listingReads.count(
                of: list,
                value: try listingView(of: list).rows.listCount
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
            return try shownTextRead(personId, deviceLanguage: deviceLanguage)
        }

        public override func subscribePersonEditText()
            -> PersonEditTextSubscription
        {
            line.record("subscribePersonEditText")
            return FakePersonEditTextRead(line: line, answer: editText)
        }

        public override func subscribePersonPictures(personId: String)
            -> PersonPicturesSubscription
        {
            pictures.subscribePersonPictures(personId: personId)
        }

        public override func subscribePersonPicture(
            personId: String,
            pictureId: String
        ) -> PersonPictureSubscription {
            pictures.subscribePersonPicture(
                personId: personId,
                pictureId: pictureId
            )
        }

        public override func subscribeSourcePictureKept(
            personId: String,
            url: String
        ) -> SourcePictureKeptSubscription {
            pictures.subscribeSourcePictureKept(
                personId: personId,
                url: url
            )
        }

        public override func keepPersonPicture(
            personId: String,
            bytes: Data,
            originUrl: String?
        ) async throws -> String {
            try await pictures.keepPersonPicture(
                personId: personId,
                bytes: bytes,
                originUrl: originUrl
            )
        }

        public override func keepPersonSourcePicture(
            personId: String,
            url: String
        ) async throws -> String {
            try await pictures.keepPersonSourcePicture(
                personId: personId,
                url: url
            )
        }

        public override func removePersonPicture(
            personId: String,
            pictureId: String
        ) async throws {
            try await pictures.removePersonPicture(
                personId: personId,
                pictureId: pictureId
            )
        }

        public override func setMainPersonPicture(
            personId: String,
            pictureId: String
        ) async throws {
            try await pictures.setMainPersonPicture(
                personId: personId,
                pictureId: pictureId
            )
        }

        public override func subscribePersonSourceMenus(
            personId: String,
            language: String?
        ) async throws -> PersonSourceMenusSubscription {
            try await line.readOnMainActor(
                "subscribePersonSourceMenus",
                "\(personId), \(language ?? "")"
            ) {
                try sourceMenusRead(personId, language: language)
            }
        }

        /// No address of a catalog's cover serves an image, so a lacked
        /// album shows the plain tile.
        public override func fetchCatalogCoverBytes(url: String) async throws
            -> Data?
        {
            try await line.cancellableCall(
                "fetchCatalogCoverBytes",
                url,
                isCommand: false
            ) { nil }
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
            line.record("subscribeMergePreview", "\(firstId), \(secondId)")
            return mergePreviewRead(firstId: firstId, secondId: secondId)
        }

        public override func subscribeCatalogArtistSearch(
            catalog: BridgeLookupCatalog,
            name: String
        ) async throws -> CatalogArtistSearchSubscription {
            try await catalogArtistSearch(catalog, name: name)
        }

        public override func subscribeCatalogPeople(name: String) async throws
            -> CatalogPeopleSubscription
        {
            try await catalogPeople(named: name)
        }

        public override func subscribeLackedWork() -> LackedWorkSubscription {
            line.record("subscribeLackedWork")
            return FakeLackedWorkRead(line: line, pages: lackedWorks)
        }

        public override func subscribeLackedWorkTitle()
            -> LackedWorkTitleSubscription
        {
            line.record("subscribeLackedWorkTitle")
            return FakeLackedWorkTitleRead(line: line, pages: lackedWorks)
        }

        public override func subscribeWorkHead() -> WorkHeadSubscription {
            line.record("subscribeWorkHead")
            return workHeadRead()
        }

        public override func subscribeWorkParts() -> WorkPartsSubscription {
            line.record("subscribeWorkParts")
            let read = FakeWorkPartsRead(line: line) {
                try self.work($0, read: "workParts")?.parts
            }
            workPartsReads.record(read)
            return read
        }

        public override func subscribeWorkReleases() -> WorkReleasesSubscription
        {
            line.record("subscribeWorkReleases")
            return FakeWorkReleasesRead(line: line) { id in
                try self.work(id, read: "workReleases")?.releases
            }
        }

        public override func subscribeWorkTracks() -> WorkTracksSubscription {
            line.record("subscribeWorkTracks")
            return workTracksRead()
        }

        public override func subscribeWorkSections() -> WorkSectionsSubscription
        {
            line.record("subscribeWorkSections")
            return FakeWorkSectionsRead(line: line) { id in
                try self.work(id, read: "workSections")?.sections
            }
        }

        public override func subscribeListView(
            list: BridgePeopleList,
            rows: BridgeRowsOnScreen
        ) throws -> PeopleListViewSubscription {
            let arguments = "\(list), \(rows.recorded)"
            line.record("people.subscribeListView", arguments)
            return lists.view(of: list, answer: try viewAnswer(of: list))
        }

        public override func subscribeListCount(list: BridgePeopleList) throws
            -> PeopleListCountSubscription
        {
            line.record("people.subscribeListCount", "\(list)")
            return lists.count(of: list, value: try listCount(of: list))
        }

        public override func editPerson(
            personId: String,
            edit: BridgePersonEdit
        ) async throws {
            try await line.write("editPerson", "\(personId), \(edit)") {
                _ = try fixture(for: "editPerson(\(personId))")
                if let error = editPersonError.value { throw error }
                if let editor { publishHead(editor.editedHead, for: personId) }
            }
        }

        public override func mergePeople(
            personId: String,
            otherPersonId: String,
            kept: BridgeKeptName
        ) async throws {
            try await line.write(
                "mergePeople",
                "\(personId), \(otherPersonId), \(kept)"
            ) {
                _ = try fixture(
                    for: "mergePeople(\(personId), \(otherPersonId))"
                )
                if let error = mergePeopleError.value { throw error }
                if let editor { publishHead(editor.mergedHead, for: personId) }
            }
        }

        public override func linkPersonCatalogRecord(
            personId: String,
            catalog: BridgeLookupCatalog,
            recordId: String
        ) async throws {
            try await line.write(
                "linkPersonCatalogRecord",
                "\(personId), \(catalog), \(recordId)"
            ) { [self] in
                _ = try fixture(for: "linkPersonCatalogRecord(\(personId))")
                if let error = linkRecordError.value { throw error }
                guard let editor else {
                    preconditionFailure(
                        "the test gave no link answer for \(personId)"
                    )
                }
                publishHead(editor.linkedHead, for: personId)
            }
        }
    }
    // swiftlint:enable type_body_length

    extension FakePeople {
        /// What the view of `list` answers: its rows, or the failure the
        /// test set for the merge sheet's search.
        private func viewAnswer(of list: BridgePeopleList) throws
            -> Result<BridgePeopleListView, any Error>
        {
            if case .personMerge = list, let error = mergeFind.error.value {
                return .failure(error)
            }
            if case .personSection = list, let error = personSectionError.value
            {
                return .failure(error)
            }
            return .success(
                BridgePeopleListView(
                    start: 0,
                    rows: try rows(of: list),
                    topRowMovedBy: 0
                )
            )
        }

        private func sectionsRead(
            _ personId: String,
            albumLayout: BridgeAlbumLayout
        )
            -> FakePersonSectionsRead
        {
            let read = FakePersonSectionsRead(
                line: line,
                personId: personId,
                arguments: .of("\(personId), \(albumLayout)"),
                result: Result { try sections(for: personId) }
            )
            sectionReads.record(read)
            return read
        }

        private func listing(for id: String) throws -> BridgePersonListing {
            let person = try person(id, read: "personListing")
            return person.listing ?? .ofLibrary(person.sections)
        }

        private func listingAnswer(of list: FakeListedSection)
            -> Result<BridgePersonListingView, any Error>
        {
            if let error = personSectionError.value { return .failure(error) }
            return Result { try listingView(of: list) }
        }

        private func listingView(of list: FakeListedSection)
            throws -> BridgePersonListingView
        {
            if let changed = listingReads.changedView(of: list) {
                return changed
            }
            let person = try person(list.personId, read: "personListingView")
            guard
                let section = person.sections.first(where: {
                    $0.kind.catalogued == list.section
                })
            else {
                throw line.fail(
                    "The test gave \(list.personId) no section \(list.section)"
                )
            }
            let rows: BridgeListedRows
            if section.kind == .works {
                rows = .works(
                    rows: person.listedWorks
                        ?? person.works.map { .credited(work: $0) },
                    shown: section.shown
                )
            }
            else {
                let albums =
                    person.listedAlbums[section.kind]
                    ?? (person.albums[section.kind] ?? [])
                    .map { .held(album: $0) }
                rows = .albums(
                    rows: albums,
                    count: UInt64(albums.count),
                    discogsPage: person.wholeListDiscogsPage
                )
            }
            return BridgePersonListingView(
                start: 0,
                rows: rows,
                topRowMovedBy: 0
            )
        }

        private func mergePreviewRead(firstId: String, secondId: String)
            -> FakeMergePreviewRead
        {
            let read = FakeMergePreviewRead(
                line: line,
                pair: [firstId, secondId],
                result: Result {
                    try mergePreview(firstId: firstId, secondId: secondId)
                }
            )
            previewReads.record(read)
            return read
        }

        private func shownTextRead(
            _ personId: String,
            deviceLanguage: String
        ) throws -> FakePersonShownTextRead {
            FakePersonShownTextRead(
                line: line,
                arguments: .of("\(personId), \(deviceLanguage)"),
                value: try person(personId, read: "personShownText").shownText
            )
        }

        private func sourceMenusRead(_ personId: String, language: String?)
            throws -> FakePersonSourceMenusRead
        {
            let read = FakePersonSourceMenusRead(
                line: line,
                personId: personId,
                arguments: .of("\(personId), \(language ?? "")"),
                value: try sourceMenus(for: personId, language: language)
            )
            sourceMenusReads.record(read)
            return read
        }

        private func mergeCandidates(_ personId: String, _ text: String)
            throws -> [BridgeMergeCandidate]
        {
            let state = try fixture(for: "personMerge(\(personId), \(text))")
            if let editor {
                guard editor.personId == personId,
                    let rows = mergeFind.answers[text]
                else {
                    throw line.fail(
                        "The test gave no merge candidates for \(personId), \(text)"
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

        private func rows(of list: BridgePeopleList) throws
            -> BridgePeopleListRows
        {
            if let changed = lists.changedRows(of: list) { return changed }
            switch list {
            case .personSection(let personId, let section):
                let person = try person(personId, read: "personSection")
                switch section {
                case .works:
                    guard
                        let works = person.sections
                            .first(where: { $0.kind == .works })
                    else {
                        throw line.fail(
                            "The test gave \(personId) no Works section"
                        )
                    }
                    return .personWorks(rows: person.works, shown: works.shown)
                case .members, .memberOf:
                    let members = person.members[section] ?? []
                    return .personMembers(
                        rows: members,
                        count: UInt64(members.count),
                        discogsPages: BridgeMembershipDiscogsPages(
                            personPage: nil,
                            seeAll: nil
                        )
                    )
                case .albums, .role:
                    let albums = person.albums[section] ?? []
                    return .albums(rows: albums, count: UInt64(albums.count))
                }
            case .personMerge(let personId, let text):
                return .personMerge(rows: try mergeCandidates(personId, text))
            case .artistSearch(let text):
                let state = try fixture(for: "artistSearch(\(text))")
                guard let matches = state.artistMatches[text] else {
                    throw line.fail(
                        "The test gave no artist results for \(text)"
                    )
                }
                return .artistSearch(rows: matches)
            case .composerPage:
                throw line.fail(
                    "The test gave no answer for the people list \(list)"
                )
            }
        }

        private func listCount(of list: BridgePeopleList)
            throws -> BridgePeopleListCount
        {
            try rows(of: list).listCount
        }
    }

    extension FakePeople {
        private func workHeadRead() -> FakeWorkHeadRead {
            let read = FakeWorkHeadRead(line: line) {
                if let error = self.workHeadError.value { throw error }
                return try self.work($0, read: "workHead")?.work
            }
            workHeadReads.record(read)
            return read
        }

        /// A read of a work's tracks, each row marked as playback stands.
        private func workTracksRead() -> FakeWorkTracksRead {
            let read = FakeWorkTracksRead(
                line: line,
                currentTrack: { [currentTrack] in currentTrack.value },
                answer: { id in try self.work(id, read: "workTracks")?.tracks }
            )
            workTrackReads.record(read)
            return read
        }

        func accessed() -> FakePeople {
            line.record("people")
            if state == nil {
                line.fail(
                    "The app requested the people area, but the test gave no people fixture"
                )
            }
            return self
        }

        // The head read is retained by this area. Its answer uses the fixture
        // and edited heads without retaining the area.
        private var answerHead: @Sendable (String) throws -> BridgePersonHead? {
            { [state, heads, line] id in
                let fixture = try FakePeopleState.require(
                    state,
                    for: "personHead(\(id))",
                    line: line
                )
                if let published = heads.value[id] { return published }
                return try fixture.person(id, read: "personHead", line: line)
                    .head
            }
        }

        private func fixture(for call: String) throws -> FakePeopleState {
            try FakePeopleState.require(state, for: call, line: line)
        }

        private func person(_ id: String, read: String) throws -> FakePerson {
            try fixture(for: "\(read)(\(id))")
                .person(id, read: read, line: line)
        }

        private func work(_ id: String, read: String) throws -> FakeWorkPage? {
            let fixture = try fixture(for: "\(read)(\(id))")
            return removedWorks.value.contains(id) ? nil : fixture.work(id)
        }

        private func sections(for id: String) throws -> BridgePersonSections {
            BridgePersonSections(
                sections: try person(id, read: "personSections").sections
            )
        }

        private func editText(_ request: BridgePersonEditTextRequest) throws
            -> BridgePersonEditText
        {
            let person = try person(request.personId, read: "personEditText")
            guard let editor, editor.personId == request.personId else {
                return person.editText
            }
            return editor.text(request.language)
        }

        private func sourceMenus(for personId: String, language: String?)
            throws -> BridgePersonSourceMenus
        {
            _ = try fixture(for: "personSourceMenus(\(personId))")
            guard let editor, editor.personId == personId else {
                throw line.fail("The test gave no source menus for \(personId)")
            }
            return editor.sourceMenus(language)
        }

        private func mergePreview(
            firstId: String,
            secondId: String
        ) throws -> BridgeMergePreview? {
            if let error = mergePreviewError.value { throw error }
            func matches(_ preview: BridgeMergePreview) -> Bool {
                preview.first.head.personId == firstId
                    && preview.second.head.personId == secondId
            }
            return try fixture(for: "mergePreview(\(firstId), \(secondId))")
                .mergePreviews.first(where: matches)
        }

        private func catalogArtistSearch(
            _ catalog: BridgeLookupCatalog,
            name: String
        ) async throws -> CatalogArtistSearchSubscription {
            try await line.readOnMainActor(
                "subscribeCatalogArtistSearch",
                "\(catalog), \(name)"
            ) {
                let read = FakeCatalogArtistSearchRead(
                    line: line,
                    arguments: .of("\(catalog), \(name)"),
                    value: try catalogAnswer(catalog, name: name)
                )
                artistSearchReads.record(read)
                return read
            }
        }

        /// Makes every open search of a catalog's artists stand at `state`,
        /// which the reads then owe.
        public func publishArtistSearch(_ state: BridgeCatalogSearchState) {
            for read in artistSearchReads.all { read.owe(state) }
        }

        /// Makes every open search of a catalog's artists fail with `error`,
        /// which the reads then owe.
        public func failArtistSearch(_ error: any Error) {
            for read in artistSearchReads.all { read.owe(failure: error) }
        }

        private func catalogPeople(named name: String) async throws
            -> CatalogPeopleSubscription
        {
            try await line.readOnMainActor(
                "subscribeCatalogPeople",
                name
            ) {
                let fixture = try fixture(
                    for: "subscribeCatalogPeople(\(name))"
                )
                return try catalogPeopleReads.open(
                    line: line,
                    name: name,
                    fixtureAnswer: fixture.catalogPeople[name]
                )
            }
        }

        private func catalogAnswer(
            _ catalog: BridgeLookupCatalog,
            name: String
        ) throws -> BridgeCatalogSearchState {
            let state = try fixture(
                for: "catalogArtistSearch(\(catalog), \(name))"
            )
            if let editor {
                if catalog == .discogs { return .needsKey }
                guard let value = editor.catalog[name] else {
                    preconditionFailure(
                        "the test gave no search answer for \(name)"
                    )
                }
                return value
            }
            let matches = state.catalogMatches[catalog] ?? []
            return .found(
                matches: matches,
                selectedRecordId: matches.first?.recordId,
                discogsPage: nil
            )
        }

        /// Makes the page opened under `id` read as `head`, which names
        /// another person once core has merged the two, or as `nil` once the
        /// library no longer has the person. An open merge preview that names
        /// the person then reads as `nil` too.
        public func publishHead(_ head: BridgePersonHead?, for id: String) {
            heads.change { $0.updateValue(head, forKey: id) }
            for read in headReads.all { read.changed(id: id) }
            guard head == nil else { return }
            for read in previewReads.all where read.pair.contains(id) {
                read.owePersonGone()
            }
        }

        /// Makes the open source menus of `personId` offer `menus`, which
        /// their reads then owe.
        public func publishSourceMenus(
            _ menus: BridgePersonSourceMenus,
            for personId: String
        ) {
            for read in sourceMenusReads.all where read.personId == personId {
                read.owe(menus)
            }
        }

        /// Makes the open pictures sheet of `personId` show `sourcePictures`,
        /// which its reads then owe.
        public func publishSourcePictures(
            _ sourcePictures: BridgePersonSourcePictures,
            for personId: String
        ) {
            pictures.publishSourcePictures(sourcePictures, for: personId)
        }

        /// Makes the page of `personId` have the sections `sections`, which
        /// its open reads then owe.
        public func publishSections(
            _ sections: [BridgePersonSection],
            for personId: String
        ) {
            for read in sectionReads.all where read.personId == personId {
                read.owe(BridgePersonSections(sections: sections))
            }
            listingReads.publish(.ofLibrary(sections), personId: personId)
        }

        /// Makes the open reads of the listing of the page of `personId` owe
        /// `listing`, as the catalogs' lists change.
        public func publishListing(
            _ listing: BridgePersonListing,
            for personId: String
        ) {
            listingReads.publish(listing, personId: personId)
        }

        /// Makes the Works section of the page of `personId` list `works`, of
        /// which the page shows the first `shown`, which its open reads then
        /// owe.
        public func publishPersonWorks(
            _ works: [BridgePersonWork],
            shown: Int,
            personId: String
        ) {
            lists.publish(
                .personWorks(rows: works, shown: UInt64(shown)),
                of: .personSection(personId: personId, section: .works),
                topRowMovedBy: 0
            )
            listingReads.publish(
                BridgePersonListingView(
                    start: 0,
                    rows: .works(
                        rows: works.map { .credited(work: $0) },
                        shown: UInt64(shown)
                    ),
                    topRowMovedBy: 0
                ),
                of: FakeListedSection(personId: personId, section: .works)
            )
        }

        /// Makes the section `section` of the page of `personId`, Members or
        /// Member of, list `members`, which its open reads then owe. `count`
        /// is how many people the section has where `members` are only its
        /// first ones. `discogsPage` and `seeAllDiscogsPage` are where the
        /// section's Discogs notice leads on the page and over the whole list.
        public func publishPersonMembers(
            _ members: [BridgePersonMember],
            of section: BridgePersonSectionKind,
            personId: String,
            count: Int? = nil,
            discogsPage: URL? = nil,
            seeAllDiscogsPage: URL? = nil
        ) {
            lists.publish(
                .personMembers(
                    rows: members,
                    count: UInt64(count ?? members.count),
                    discogsPages: BridgeMembershipDiscogsPages(
                        personPage: discogsPage,
                        seeAll: seeAllDiscogsPage
                    )
                ),
                of: .personSection(personId: personId, section: section),
                topRowMovedBy: 0
            )
        }

        /// Makes the open reads of the rows of the section `section` of the
        /// page of `personId` owe the failure `error`.
        public func failPersonSection(
            _ section: BridgePersonSectionKind,
            personId: String,
            with error: BridgeError
        ) {
            lists.fail(
                error,
                of: .personSection(personId: personId, section: section)
            )
            guard let catalogued = section.catalogued else { return }
            listingReads.fail(
                error,
                of: FakeListedSection(
                    personId: personId,
                    section: catalogued
                )
            )
        }

        /// Makes the open reads of a work's parts owe the failure `error`.
        public func failWorkParts(_ error: BridgeError) {
            for read in workPartsReads.all { read.fail(with: error) }
        }

        /// Takes the work `workId` from the library, as a change on any device
        /// does: the open reads of its head answer that the library has no
        /// such work.
        public func removeWorkFromLibrary(_ workId: String) {
            removedWorks.change { $0.insert(workId) }
            for read in workHeadReads.all { read.changed(id: workId) }
        }

        /// Makes the catalogs' read for `name` answer `answer`, which its open
        /// reads then owe.
        public func publishCatalogPeople(
            _ answer: Result<BridgeCatalogPeopleState, BridgeError>,
            for name: String
        ) {
            catalogPeopleReads.publish(answer, for: name)
        }

        /// Makes the artist picker's search for `text` match `matches`, which
        /// its open reads then owe, with core's move of the top row
        /// (`FakePeopleListReads.publish`).
        public func publishArtistMatches(
            _ matches: [BridgeArtistSearchResult],
            for text: String,
            topRowMovedBy: Int64
        ) {
            lists.publish(
                .artistSearch(rows: matches),
                of: .artistSearch(text: text),
                topRowMovedBy: topRowMovedBy
            )
        }

        /// Makes the albums of `section` on the page of `personId` read as
        /// `albums`, which the section's open reads then owe.
        public func publishPersonSection(
            _ albums: [BridgeAlbumAppearance],
            of section: BridgePersonSectionKind,
            personId: String
        ) {
            lists.publish(
                .albums(rows: albums, count: UInt64(albums.count)),
                of: .personSection(personId: personId, section: section),
                topRowMovedBy: 0
            )
            guard let catalogued = section.catalogued else { return }
            listingReads.publish(
                BridgePersonListingView(
                    start: 0,
                    rows: .albums(
                        rows: albums.map { .held(album: $0) },
                        count: UInt64(albums.count),
                        discogsPage: nil
                    ),
                    topRowMovedBy: 0
                ),
                of: FakeListedSection(
                    personId: personId,
                    section: catalogued
                )
            )
        }

        /// Makes the merge sheet's search for `text` on the page of
        /// `personId` find `candidates`, which its open reads then owe, with
        /// core's move of the top row (`FakePeopleListReads.publish`).
        public func publishMergeCandidates(
            _ candidates: [BridgeMergeCandidate],
            personId: String,
            for text: String,
            topRowMovedBy: Int64
        ) {
            lists.publish(
                .personMerge(rows: candidates),
                of: .personMerge(personId: personId, text: text),
                topRowMovedBy: topRowMovedBy
            )
        }
    }
#endif
