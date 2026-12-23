import AppKit
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Edit a library release", .serialized)
struct ReleaseEditorInteractionTests {
    @Test("Edit opens the release's form")
    func opensEditRelease() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditMenu(in: run)
            let over = try await run.overBudget(
                .releaseEditor(.openLibraryReleaseEditor)
            ) {
                try OpenMenu.press("Edit…")
            }
            let sheet = try #require(run.window.attachedSheet)
            let words = try run.layerWords(in: sheet)
            #expect(words.contains("Edit release"))
            let fields = try AccessibilityTree.layerNodes(in: sheet)
            try EditorFixture.expectTitle(
                EditorFixture.album.album.title,
                in: sheet,
                run: run
            )
            #expect(
                fields.contains {
                    run.names($0).contains("Cancel") && !$0.enabled
                }
            )
            #expect(words.contains { $0.contains(EditorFixture.kept[0]) })
            #expect(
                run.calls("openReleaseEdit") == [EditorFixture.album.release.id]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Removing an artist updates the dropdown and the field")
    func removesReleaseArtist() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let (field, remove) = try await EditorFixture.creditToRemove(
                in: run
            )
            #expect(field.window !== remove.window)
            let rows = try run.layerWords(in: remove.window)
            for name in EditorFixture.kept {
                #expect(rows.contains("Remove \(name)"))
            }

            let over = try await run.overBudget(
                .releaseEditor(.removeLibraryReleaseArtist)
            ) {
                try run.press(remove)
            }
            let dropdown = try run.layerWords(in: remove.window)
            let credits = try run.layerWords(in: field.window)
            for words in [dropdown, credits] {
                #expect(!words.contains { $0.contains(EditorFixture.removed) })
                for name in EditorFixture.kept {
                    #expect(words.contains { $0.contains(name) })
                }
            }
            let assignments = EditorFixture.credits(EditorFixture.kept)
                .map(\.credited)
            #expect(
                run.calls("releaseEdit.withAlbumPeople") == ["\(assignments)"]
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

extension ReleaseEditorInteractionTests {
    @Test("Close dismisses the editor without saving")
    func closesEditRelease() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let close = try await run.layerControl(
                named: "Close",
                "the editor's Close button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.closeLibraryReleaseEditor),
                settling: "the editor to close",
                until: { run.window.attachedSheet == nil }
            ) {
                try run.press(close)
            }
            #expect(try run.enabledElement(named: "Album options").enabled)
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Return commits the album title to the form")
    func commitsAlbumTitle() async throws {
        let clock = ManualClock()
        try await EditorFixture.open(
            handle: EditorFixture.handle(),
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try await EditorFixture.typeTitle(in: run)
            let over = try await run.overBudget(
                .releaseEditor(.editReleaseAlbumTitle)
            ) {
                try #require(run.calls("releaseEdit.withField").isEmpty)
                try HostedInput.keyDown(.return, in: sheet)
            }
            try EditorFixture.expectTitle(
                EditorFixture.editedTitle,
                in: sheet,
                run: run
            )
            #expect(
                run.calls("releaseEdit.withField") == [
                    "albumTitle, \(EditorFixture.editedTitle)"
                ]
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Cancel restores the library's title and artist credit")
    func cancelsReleaseEdits() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle(),
            debounceClock: ManualClock()
        ) { run in
            let sheet = try await EditorFixture.openWithEditedTitle(in: run)
            let (_, remove) = try await EditorFixture.creditToRemove(in: run)
            try run.press(remove)
            try await run.settled()
            try #require(
                try !run.layerWords(in: sheet)
                    .contains { $0.contains(EditorFixture.removed) }
            )
            try HostedInput.dispatch(.escape, in: remove.window)
            try await run.settled("the credit dropdown to close") {
                !remove.window.isVisible
            }
            let cancel = try await run.layerElement("Cancel")
            try #require(
                cancel.node.enabled,
                "Cancel must be enabled after a title edit."
            )
            let over = try await run.overBudget(
                .releaseEditor(.cancelLibraryReleaseEdits)
            ) {
                try run.press(cancel)
            }
            #expect(run.window.attachedSheet === sheet)
            try EditorFixture.expectTitle(
                EditorFixture.album.album.title,
                in: sheet,
                run: run
            )
            let nodes = try AccessibilityTree.layerNodes(in: sheet)
            #expect(
                nodes.contains { node in
                    run.names(node)
                        .contains {
                            $0.contains(EditorFixture.removed)
                        }
                }
            )
            #expect(
                nodes.contains {
                    run.names($0).contains("Cancel") && !$0.enabled
                }
            )
            #expect(
                run.calls("openReleaseEdit")
                    == Array(
                        repeating: EditorFixture.album.release.id,
                        count: 2
                    )
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Save asks before dropping track data")
    func asksBeforeDroppingTrackData() async throws {
        let handle = try EditorCue.handleForTrackDataWarning()
        try await EditorFixture.open(handle: handle) { run in
            let sheet = try await openWithIgnoredCue(in: run)
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.askToDropReleaseTrackData)
            ) {
                try run.press(save)
                try await EditorFixture.waitForSaveRequest(1, in: run)
            }
            #expect(run.window.attachedSheet === sheet)
            let question = try #require(sheet.attachedSheet)
            let words = try run.layerWords(in: question)
            #expect(words.contains("Delete track data?"))
            #expect(words.contains("Cancel"))
            let calls = run.calls("saveReleaseEdit")
            #expect(calls.count == 1)
            #expect(
                calls.first?
                    .hasPrefix("\(EditorFixture.album.release.id), false, ")
                    == true
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Add credits the typed artist in the form")
    func addsReleaseArtist() async throws {
        let clock = ManualClock()
        try await EditorFixture.open(
            handle: EditorFixture.handle(people: EditorFixture.artistSearch()),
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let add = try await EditorFixture.typedArtist(in: run, clock: clock)
            let over = try await run.overBudget(
                .releaseEditor(.addLibraryReleaseArtist)
            ) {
                try run.press(add)
            }
            let sheet = try #require(run.window.attachedSheet)
            #expect(
                try run.layerWords(in: sheet)
                    .contains { $0.contains(EditorFixture.addedArtist) }
            )
            EditorFixture.expectNewCreditCall(in: run)
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Save shows the added artist on the album page")
    func savesReleaseArtist() async throws {
        let clock = ManualClock()
        let handle = EditorFixture.handle(
            people: EditorFixture.artistSearch(),
            save: EditorFixture.savedCredits
        )
        try await EditorFixture.open(
            handle: handle,
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            #expect(
                try !run.windowWords()
                    .contains { $0.contains(EditorFixture.addedArtist) }
            )
            let add = try await EditorFixture.typedArtist(in: run, clock: clock)
            try run.press(add)
            try await run.settled(
                "the edited release to receive the new credit"
            ) {
                !run.calls("releaseEdit.withAlbumPeople").isEmpty
            }
            EditorFixture.expectNewCreditCall(in: run)
            let sheet = try #require(run.window.attachedSheet)
            try await run.focus(sheet)
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.saveLibraryReleaseEdit)
            ) {
                try run.press(save)
                try await EditorFixture.waitForSaveRequest(1, in: run)
            }
            let calls = run.calls("saveReleaseEdit")
            try #require(calls.count == 1, "Save requests: \(calls)")
            #expect(
                calls.first?
                    .hasPrefix("\(EditorFixture.album.release.id), false, ")
                    == true
            )
            #expect(calls.first?.contains(EditorFixture.addedArtist) == true)
            if let open = run.window.attachedSheet {
                let words = try run.layerWords(in: open)
                Issue.record("The form stayed open after Save: \(words)")
                return
            }
            let links = try run.elements(of: .link).flatMap(run.names)
            for expected in EditorFixture.kept + [
                EditorFixture.removed, EditorFixture.addedArtist,
            ] {
                #expect(
                    links.contains(expected),
                    "The page's links: \(links)"
                )
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

enum EditorFixture {
    typealias Save =
        @Sendable (FakeAlbums, FakeReleaseEditSnapshot, Bool) throws -> (
            albumId: String, form: FakeReleaseEditSnapshot
        )
    static let album = FakeAlbumPage.album(number: 39, tracks: 2)
    static let kept = ["Guest One", "Guest Two"]
    static let removed = "Guest Three"
    static let editedTitle = "Edited Album Title"
    static let pickedTitle = "Album Title One"
    static let fileTitle = "Title From File Tags"
    static let editedTrack = "Edited Track Title"
    static let addedMedium = BridgeMediaCount(medium: .cassette, count: 1)
    static let addedArtist = "Guest Four"
    static let newArtist = PreviewData.artistCredit(addedArtist)
    private static let otherPages = (28...38).reversed()
        .map {
            FakeAlbumPage.album(number: $0, tracks: 8)
        }
    static let existingAlbum = otherPages[0].album
    static let tracks = album.page.trackList.trackGroups.flatMap(\.tracks)
        .map {
            BridgeRawTrackEdit(
                id: $0.id,
                title: $0.title,
                personAssignments: .albumPeople,
                file: nil
            )
        }

    struct ScriptError: Error, CustomStringConvertible {
        let description: String

        init(_ description: String) {
            self.description = description
        }
    }

    static func credits(_ names: [String]) -> [BridgeStandingCredit] {
        names.map { name in
            BridgeStandingCredit(
                credited: PreviewData.pickedArtist(
                    name,
                    personId: "credit-\(name)"
                ),
                standing: .library(image: nil)
            )
        }
    }

    @MainActor
    static func handle(
        opening: FakeReleaseEditSnapshot = EditorFixture.opening,
        people: FakePeopleState? = nil,
        gallery: (
            @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery
        )? = nil,
        picture: Data? = nil,
        tileLevels: BridgePictureTiles? = nil,
        playAnswer: BridgePlaybackValues? = nil,
        change: @escaping FakeReleaseEditForm.Change = EditorFixture.change,
        fileTagsFailure: BridgeError? = nil,
        save: Save? = nil,
        prepare: (FakeAppHandle, FakeAlbums, FakeReleaseEditing) -> Void = {
            _,
            _,
            _ in
        }
    ) -> FakeAppHandle {
        let albums = [album] + otherPages
        let line = OwedAnswers()
        let handle = FakeAppHandle(
            line: line,
            albumRows: albums.map(\.appearance),
            albumPages: albums,
            people: people,
            playAnswer: playAnswer,
            coverBytes: FakeAlbumPage.runCover,
            gallery: gallery,
            pictureBytes: picture,
            tileLevels: tileLevels
        )
        guard let albumArea = handle.albumArea else {
            preconditionFailure("The editor fixture supplies an album page.")
        }
        let answer: FakeReleaseEditing.Save?
        if let save {
            answer = { form, accepts in try save(albumArea, form, accepts) }
        }
        else {
            answer = nil
        }
        let editing = FakeReleaseEditing(
            line: line,
            releaseId: album.release.id,
            opening: opening,
            change: change,
            save: answer,
            fileTagsFailure: fileTagsFailure
        )
        handle.seedReleaseEditing(editing)
        prepare(handle, albumArea, editing)
        return handle
    }

    /// The form each case opens on, built once; a case edits its own copy.
    static let opening: FakeReleaseEditSnapshot = {
        let preview = PreviewData.releaseEdit(trackCount: 2)
        var snapshot = FakeReleaseEditSnapshot(
            values: preview.values,
            pressingOffers: openingOffers
        )
        snapshot.values.albumTitle = album.album.title
        snapshot.head = preview.draft.head
        snapshot.tracks = trackTable(tracks.map { ($0, .albumArtist) })
        snapshot.files = preview.draft.files
        snapshot.filedAlbum = .named(
            albumId: album.album.id,
            line: .titleAndPeople(
                title: album.album.title,
                artistLine: .named(kept.joined(separator: ", "))
            )
        )
        setPeople(credits(kept + [removed]), in: &snapshot)
        return snapshot
    }()
}

extension EditorFixture {
    @MainActor
    static func creditToRemove(in run: HarnessWindow) async throws
        -> (LayerControl, LayerControl)
    {
        let field = try await run.layerControl(
            containing: kept[0],
            "the editor's artist field"
        )
        try run.press(field)
        let remove = try await run.layerControl(
            named: "Remove \(removed)",
            "the credit's Remove button"
        )
        return (field, remove)
    }

    /// `change`, which answers `fact` with `pressing`.
    static func answering(
        _ fact: BridgePressingFactEdit,
        with pressing: BridgeRawPressingEdit
    ) -> FakeReleaseEditForm.Change {
        { before, edit in
            guard case .pressing(let asked) = edit, asked == fact else {
                return try change(before, edit)
            }
            var after = before
            after.changedParts = []
            after.values.pressing = pressing
            return after
        }
    }

    static func change(
        _ before: FakeReleaseEditSnapshot,
        _ edit: FakeReleaseEditForm.Edit
    ) throws -> FakeReleaseEditSnapshot {
        var after = before
        after.changedParts = []
        switch edit {
        case .albumPeople(let assignments):
            changeAlbumPeople(assignments, in: &after)
            after.changedParts = [.albumArtists]
        case .field(.albumTitle, let value):
            after.values.albumTitle = value
        case .field(.albumYear, let value):
            after.values.albumYear = value
        case .field(.pressingYear, let value):
            after.values.pressing.year = value
        case .pressing(let fact):
            throw ScriptError("No pressing is stated for \(fact).")
        case .labels(let labels):
            after.values.pressing.labels = BridgeLabelRow.rows(labels)
        case .barcodes(let barcodes):
            after.values.pressing.barcodes = BridgeBarcodeRow.rows(barcodes)
        case .album(.album(let id)):
            after.filedAlbum = .picked(
                albumId: id,
                line: .titleAndPeople(
                    title: existingAlbum.title,
                    artistLine: existingAlbum.artistLine
                )
            )
            after.changedParts = [.filedAlbum]
        case .album:
            after.filedAlbum = .pickedNew
            after.changedParts = [.filedAlbum]
        case .unlink:
            after.head?.records = nil
            after.changedParts = [.head]
        case .catalog:
            after.values.albumTitle = pickedTitle
        case .fileTags:
            after.values.albumTitle = fileTitle
        case .clear:
            clearMetadata(in: &after)
        case .track(let track):
            after.tracks = editedTracks(for: track)
            after.changedParts = [.tracks]
        case .sheetPlace, .sheetFile:
            throw ScriptError(
                "The release editor fixture has no CUE sheet for \(edit)."
            )
        }
        after.changed = true
        return after
    }

    private static func changeAlbumPeople(
        _ assignments: [BridgeCredited],
        in answer: inout FakeReleaseEditSnapshot
    ) {
        if assignments.last?.artist.displayName == addedArtist {
            let new = BridgeStandingCredit(
                credited: newArtist,
                standing: .new(suggested: nil)
            )
            setPeople(
                credits(kept + [removed]) + [new],
                standing: .someNew(count: 1),
                in: &answer
            )
        }
        else {
            setPeople(credits(kept), in: &answer)
        }
    }

    /// What core's Add menus offer for the opening pressing, which holds one
    /// CD and no Discogs detail: every other medium and every detail. Each
    /// change answers with these offers, since no case opens an Add menu
    /// after a change.
    private static let openingOffers = BridgePressingOffers(
        media: BridgeMedium.allCases.filter { $0 != .cd },
        discogsDetails: BridgeDiscogsDetail.allCases
    )

    private static func clearMetadata(in answer: inout FakeReleaseEditSnapshot)
    {
        answer.values.albumTitle = ""
        answer.values.albumYear = ""
        answer.values.pressing = BridgeRawPressingEdit(
            year: "",
            labels: [],
            barcodes: [],
            facts: PreviewData.pressingFacts()
        )
        answer.values.albumPersonAssignments = []
        answer.albumArtists = nil
        answer.invalid = .emptyAlbumTitle
        answer.tracks = trackTable(
            tracks.map { track in
                var cleared = track
                cleared.title = ""
                return (cleared, .empty)
            }
        )
        answer.changedParts = [.albumArtists, .tracks]
    }

    private static func editedTracks(for request: BridgeRawTrackEdit)
        -> [BridgeTrackTableSide]
    {
        let artist: BridgeTrackArtistDisplay
        if case .explicit = request.personAssignments {
            artist = .own(
                field: BridgeArtistField(
                    standing: .new,
                    credits: [
                        BridgeStandingCredit(
                            credited: newArtist,
                            standing: .new(suggested: nil)
                        )
                    ]
                )
            )
        }
        else {
            artist = .albumArtist
        }
        return trackTable([(request, artist), (tracks[1], .albumArtist)])
    }

    private static func trackTable(
        _ tracks: [(BridgeRawTrackEdit, BridgeTrackArtistDisplay)]
    ) -> [BridgeTrackTableSide] {
        let rows = tracks.enumerated()
            .map { index, entry in
                let (track, artist) = entry
                let row = PreviewData.tableRow(
                    track,
                    source: .file(name: "Track \(index + 1).flac"),
                    audition: .libraryTrack,
                    position: String(index + 1),
                    lengthMs: FakeAlbumPage.runTrackDurationMs,
                    artist: artist
                )
                return BridgeTrackTableRun.track(row: row)
            }
        return [BridgeTrackTableSide(side: .flat, runs: rows)]
    }

    private static func setPeople(
        _ credits: [BridgeStandingCredit],
        standing: BridgePeopleStanding = .library,
        in snapshot: inout FakeReleaseEditSnapshot
    ) {
        snapshot.values.albumPersonAssignments = credits.map(\.credited)
        snapshot.albumArtists = BridgeArtistField(
            standing: standing,
            credits: credits
        )
    }
}

extension EditorFixture {
    /// Opens the page of the fixture's album alone over a fake core on
    /// `handle`, and runs `body`, in a foreground turn that lasts until the
    /// window has closed. Each case's first step opens the editor, and its
    /// sheet, with the sheets, alerts, popovers and viewers that open over
    /// it, takes the key focus until the window's close closes them, so no
    /// key focus scope could end sooner.
    @MainActor
    static func open(
        handle: @autoclosure () throws -> FakeAppHandle,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        shown: AlbumPageScreen.Shown = AlbumPageScreen.Shown(),
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await ForegroundTest.run(using: RunningApp.host.foreground) {
            try await AlbumPageScreen.open(
                albumId: album.album.id,
                handle: handle(),
                debounceClock: debounceClock,
                shown: shown,
                body
            )
        }
    }

    /// Opens the album's page in the main window's grid, then its editor,
    /// and runs `body` while the editor's sheet takes the key focus.
    @MainActor
    static func withEditorOnPage(
        in run: GridWindow,
        _ body: () async throws -> Void
    ) async throws {
        try await run.openPage(of: album.album.title)
        try await run.settled()
        try await run.withKeyFocus {
            try await openEditMenu(
                from: run.pageControl("Album options"),
                in: run
            )
            try await chooseEdit(in: run)
            try await body()
            try await run.closeSheetsAndViewerWithKeyFocus()
        }
    }

    @MainActor
    static func openEditMenu(in run: HarnessWindow) async throws {
        try await openEditMenu(
            from: run.enabledElement(named: "Album options"),
            in: run
        )
    }

    @MainActor
    private static func openEditMenu(
        from options: AccessibilityTree.Node,
        in run: HarnessWindow
    ) async throws {
        // The menu and the editor's sheet take the Mac's key focus.
        try await run.focus()
        try run.click(centerOf: options)
        try await run.settled(
            "the album menu to list Edit…; it lists \(OpenMenu.titles()). \(OpenMenu.logEnd())"
        ) {
            OpenMenu.line("Edit…") != nil
        }
    }

    @MainActor
    static func openEditor(in run: HarnessWindow) async throws {
        try await openEditMenu(in: run)
        try await chooseEdit(in: run)
    }

    /// Chooses Edit… in the open album menu and waits for the editor.
    @MainActor
    private static func chooseEdit(in run: HarnessWindow) async throws {
        try OpenMenu.press("Edit…")
        try await run.settled("the release editor to attach") {
            run.window.attachedSheet != nil
        }
        _ = try await run.layerElement("Album title")
    }

    @MainActor
    static func typeTitle(in run: HarnessWindow) async throws -> NSWindow {
        let field = try await run.layerElement("Album title")
        try await run.focus(field.window)
        try type(editedTitle, into: field, in: run)
        return field.window
    }

    @MainActor
    static func type(
        _ text: String,
        into field: LayerControl,
        in run: HarnessWindow
    ) throws {
        try run.press(field)
        let editor = try #require(field.window.firstResponder as? NSTextView)
        editor.selectAll(nil)
        try HostedInput.type(text, in: field.window)
    }

    @MainActor
    static func openWithEditedTitle(in run: HarnessWindow) async throws
        -> NSWindow
    {
        try await openEditor(in: run)
        let sheet = try await typeTitle(in: run)
        run.window.layoutIfNeeded()
        try await run.settled()
        try HostedInput.keyDown(.return, in: sheet)
        try await run.settled("the form to receive the new album title") {
            run.calls("releaseEdit.withField") == ["albumTitle, \(editedTitle)"]
        }
        try expectTitle(editedTitle, in: sheet, run: run)
        return sheet
    }

    @MainActor
    static func expectTitle(
        _ value: String,
        in sheet: NSWindow,
        run: HarnessWindow
    ) throws {
        #expect(
            try hasField(
                named: "Album title",
                value: value,
                in: sheet,
                run: run
            )
        )
    }

    static func savedCredits(
        in albums: FakeAlbums,
        form: FakeReleaseEditSnapshot,
        acceptsTrackDataLoss: Bool
    ) throws -> (albumId: String, form: FakeReleaseEditSnapshot) {
        var updated = album.album
        updated.artistLine = linkedLine(form.values.albumPersonAssignments)
        albums.publishAlbum(updated)
        var saved = form
        saved.changed = false
        saved.changedParts = []
        return (album.album.id, saved)
    }

    /// The credit line of a saved album: core links each name to its
    /// artist's page, and saving a typed name adds that artist.
    private static func linkedLine(_ credits: [BridgeCredited])
        -> BridgeCreditLine
    {
        var line = bridgeCreditLine(credits: credits)
        for (index, credited) in credits.enumerated() {
            let personId =
                switch credited.artist {
                case .picked(let artist, _): artist.personId
                case .credit(let credit): "credit-\(credit.name)"
                }
            line.names[index].link = .artist(id: personId)
        }
        return line
    }

    static func artistSearch() -> FakePeopleState {
        var people = FakePeopleState()
        people.artistMatches = ["": [], addedArtist: []]
        people.catalogPeople = [
            addedArtist: .answered(people: [], unreachable: nil)
        ]
        return people
    }

    @MainActor
    static func typedArtist(in run: HarnessWindow, clock: ManualClock)
        async throws
        -> LayerControl
    {
        let field = try await run.layerControl(
            containing: kept[0],
            "the editor's artist field"
        )
        try run.press(field)
        let remove = try await run.layerControl(
            named: "Remove \(kept[0])",
            "the open artist dropdown"
        )
        return try await typeArtist(in: remove.window, run: run, clock: clock)
    }

    @MainActor
    static func typeArtist(
        in dropdown: NSWindow,
        run: HarnessWindow,
        clock: ManualClock
    ) async throws
        -> LayerControl
    {
        let search = try #require(dropdown.firstResponder as? NSTextView)
        search.insertText(addedArtist, replacementRange: search.selectedRange())
        await clock.untilSleeps(begun: 2)
        clock.advance(by: .milliseconds(500))
        try await run.settled("the artist dropdown to ask the catalogs") {
            run.calls("subscribeCatalogPeople") == [addedArtist]
        }
        return try await run.layerControl(
            containing: "as a new person",
            "the dropdown's Add row"
        )
    }

    @MainActor
    static func expectNewCreditCall(in run: HarnessWindow) {
        let assignments =
            credits(kept + [removed]).map(\.credited) + [newArtist]
        #expect(run.calls("releaseEdit.withAlbumPeople") == ["\(assignments)"])
    }

    @MainActor
    static func waitForSaveRequest(_ count: Int, in run: HarnessWindow)
        async throws
    {
        // Save commits the active field before it calls the editing area.
        try await Wait.until("the editor to request Save") {
            run.calls("saveReleaseEdit").count >= count
        }
    }
}
