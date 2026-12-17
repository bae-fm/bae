import AppKit
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Edit a library release", .serialized)
struct ReleaseEditorInteractionTests {
    @Test("Edit opens the release's form")
    func opensEditRelease() async throws {
        try await GridWindow.openFake(
            .landscape,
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
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let field = try await run.layerControl(
                containing: EditorFixture.kept[0],
                "the editor's artist field"
            )
            try run.press(field)
            let remove = try await run.layerControl(
                named: "Remove \(EditorFixture.removed)",
                "the credit's Remove button"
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
        try await GridWindow.openFake(
            .landscape,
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
            #expect(try run.pageControl("Album options").enabled)
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Return commits the album title to the form")
    func commitsAlbumTitle() async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try await EditorFixture.typeTitle(in: run)
            let over = try await run.overBudget(
                .releaseEditor(.editReleaseAlbumTitle)
            ) {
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

    @Test("Cancel restores the library's title in the open editor")
    func cancelsReleaseEdits() async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle()
        ) { run in
            let sheet = try await EditorFixture.openWithEditedTitle(in: run)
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
        let handle = EditorCue.handleForTrackDataWarning()
        try await GridWindow.openFake(.landscape, handle: handle) { run in
            let sheet = try await openWithIgnoredCue(in: run)
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.askToDropReleaseTrackData)
            ) {
                try await EditorFixture.pressSave(save, in: run)
            }
            #expect(run.window.attachedSheet === sheet)
            let question = try await run.layerElement("Delete track data?")
            #expect(try run.layerWords(in: question.window).contains("Cancel"))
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
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle(people: EditorFixture.artistSearch())
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let add = try await EditorFixture.typedArtist(in: run)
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
        let handle = EditorFixture.handle(
            people: EditorFixture.artistSearch(),
            save: EditorFixture.savedCredits
        )
        try await GridWindow.openFake(.landscape, handle: handle) { run in
            try await EditorFixture.openEditor(in: run)
            #expect(
                try !run.pageWords()
                    .contains { $0.contains(EditorFixture.addedArtist) }
            )
            let add = try await EditorFixture.typedArtist(in: run)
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
                try await EditorFixture.pressSave(save, in: run)
                try await EditorFixture.waitForEditorToClose(in: run)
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
            let names = try run.pageWords()
            for expected in EditorFixture.kept + [
                EditorFixture.removed, EditorFixture.addedArtist,
            ] {
                #expect(names.contains { $0.contains(expected) })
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
    static let fileTitle = "Title From File Tags"
    static let editedTrack = "Edited Track Title"
    static let addedMedium = BridgeMediaCount(medium: .cassette, count: 1)
    static let addedArtist = "Guest Four"
    static let newArtist = PreviewData.artistCredit(addedArtist)
    static let existingAlbum = FakeAlbumPage.album(number: 38, tracks: 8).album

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
        opening: FakeReleaseEditSnapshot = EditorFixture.opening(),
        people: FakePeopleState? = nil,
        gallery: (
            @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery
        )? = nil,
        picture: Data? = nil,
        tileLevels: BridgePictureTiles? = nil,
        playAnswer: BridgePlaybackValues? = nil,
        change: @escaping FakeReleaseEditForm.Change = EditorFixture.change,
        fileTagsFailure: BridgeError? = nil,
        save: Save? = nil
    ) -> FakeAppHandle {
        let albums = [album] + FakeAlbumPage.runLibrary().dropFirst().prefix(11)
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
        handle.seedReleaseEditing(
            FakeReleaseEditing(
                line: line,
                releaseId: album.release.id,
                opening: opening,
                change: change,
                save: answer,
                fileTagsFailure: fileTagsFailure
            )
        )
        return handle
    }

    static func opening() -> FakeReleaseEditSnapshot {
        let preview = PreviewData.releaseEdit(trackCount: 2)
        var snapshot = FakeReleaseEditSnapshot(
            values: preview.values,
            pressingOffers: preview.draft.facts.pressingOffers
        )
        snapshot.values.albumTitle = album.album.title
        snapshot.head = preview.draft.head
        snapshot.tracks = preview.draft.sides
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
    }
}

extension EditorFixture {
    static func change(
        _ before: FakeReleaseEditSnapshot,
        _ edit: FakeReleaseEditForm.Edit
    ) -> FakeReleaseEditSnapshot {
        var after = before
        after.changedParts = []
        switch edit {
        case .albumPeople(let assignments)
        where assignments.last?.artist.displayName == addedArtist:
            let new = BridgeStandingCredit(
                credited: newArtist,
                standing: .new(suggested: nil)
            )
            setPeople(credits(kept + [removed]) + [new], in: &after)
            after.changedParts = [.albumArtists]
        case .albumPeople:
            setPeople(credits(kept), in: &after)
            after.changedParts = [.albumArtists]
        case .field(.albumTitle, let value):
            after.values.albumTitle = value
        case .field(.albumYear, let value):
            after.values.albumYear = value
        case .field(.pressingYear, let value):
            after.values.pressing.year = value
        case .pressing(let fact):
            changePressingFact(fact, in: &after)
        case .labels(let labels):
            after.values.pressing.labels = BridgeLabelRow.rows(labels)
        case .barcodes(let barcodes):
            after.values.pressing.barcodes = BridgeBarcodeRow.rows(barcodes)
        case .album(.album(let id)):
            after.filedAlbum = .picked(
                albumId: id,
                line: .titleAlone(title: existingAlbum.title)
            )
            after.changedParts = [.filedAlbum]
        case .album:
            after.filedAlbum = .pickedNew
            after.changedParts = [.filedAlbum]
        case .unlink:
            after.head?.records = nil
            after.changedParts = [.head]
        case .fileTags:
            after.values.albumTitle = fileTitle
        case .clear:
            clearMetadata(in: &after)
        case .track(let track):
            after.tracks = editedTracks(for: track)
            after.changedParts = [.tracks]
        case .sheetPlace, .sheetFile:
            preconditionFailure("This release editor fixture has no CUE sheet.")
        }
        after.changed = true
        return after
    }

    private static func changePressingFact(
        _ edit: BridgePressingFactEdit,
        in answer: inout FakeReleaseEditSnapshot
    ) {
        switch edit {
        case .status(let status):
            answer.values.pressing.facts.status = status
        case .area(let area):
            answer.values.pressing.facts.area = area
        case .packaging(let packaging):
            answer.values.pressing.facts.packaging = packaging
        case .addDiscogsDetail(let detail):
            answer.values.pressing.facts.discogsDetails = [detail]
            answer.values.pressing.discogsDetailsAreEmpty = false
            answer.pressingOffers.discogsDetails = [.lp]
        case .removeDiscogsDetail:
            answer.values.pressing.facts.discogsDetails = []
            answer.values.pressing.discogsDetailsAreEmpty = true
            answer.pressingOffers.discogsDetails = [.lp, .remastered]
        case .mediumCount(let count):
            setCarrier(count, in: &answer)
        }
    }

    private static func clearMetadata(in answer: inout FakeReleaseEditSnapshot)
    {
        answer.values.albumTitle = ""
        answer.values.albumYear = ""
        answer.values.pressing = BridgeRawPressingEdit(
            year: "",
            labels: [],
            barcodes: [],
            facts: PreviewData.pressingFacts(media: PreviewData.media(.cd))
        )
        setPeople([], in: &answer)
        answer.invalid = .emptyAlbumTitle
        let emptyTracks = PreviewData.releaseEdit(trackCount: 2).tracks
            .enumerated()
            .map { index, track in
                var cleared = track
                cleared.title = ""
                var row = PreviewData.releaseEditRow(
                    cleared,
                    index: index,
                    source: .file(name: "Track \(index + 1).flac")
                )
                row.artist = .empty
                return BridgeTrackTableRun.track(row: row)
            }
        answer.tracks = [BridgeTrackTableSide(side: .flat, runs: emptyTracks)]
        answer.changedParts = [.albumArtists, .tracks]
    }

    private static func setCarrier(
        _ count: BridgeMediaCount,
        in answer: inout FakeReleaseEditSnapshot
    ) {
        switch count.medium {
        case .cd:
            answer.values.pressing.facts.media = count.count == 0 ? [] : [count]
            answer.values.pressing.mediaIsEmpty = count.count == 0
        case .cassette:
            answer.values.pressing.facts.media = [
                .init(medium: .cd, count: 1), addedMedium,
            ]
            answer.pressingOffers.media = [.vinyl]
        default:
            preconditionFailure("The test gave no answer for \(count.medium).")
        }
    }

    private static func editedTracks(for request: BridgeRawTrackEdit)
        -> [BridgeTrackTableSide]
    {
        let preview = PreviewData.releaseEdit(trackCount: 2)
        var first = preview.tracks[0]
        if case .explicit = request.personAssignments {
            first.personAssignments = .explicit(assignments: [newArtist])
        }
        else {
            first.title = editedTrack
        }
        var row = PreviewData.releaseEditRow(
            first,
            index: 0,
            source: .file(name: "Track 1.flac")
        )
        if case .explicit = first.personAssignments {
            row.artist = .own(
                field: BridgeArtistField(
                    standing: .someNew(count: 1),
                    credits: [
                        BridgeStandingCredit(
                            credited: newArtist,
                            standing: .new(suggested: nil)
                        )
                    ]
                )
            )
        }
        return [
            BridgeTrackTableSide(
                side: .flat,
                runs: [
                    .track(row: row),
                    .track(
                        row: PreviewData.releaseEditRow(
                            preview.tracks[1],
                            index: 1,
                            source: .file(name: "Track 2.flac")
                        )
                    ),
                ]
            )
        ]
    }

    private static func setPeople(
        _ credits: [BridgeStandingCredit],
        in snapshot: inout FakeReleaseEditSnapshot
    ) {
        snapshot.values.albumPersonAssignments = credits.map(\.credited)
        snapshot.albumArtists = BridgeArtistField(
            standing: .library,
            credits: credits
        )
    }
}

extension EditorFixture {
    @MainActor
    static func openEditMenu(in run: GridWindow) async throws {
        try await run.openPage(of: album.album.title)
        try await run.settled()
        let options = try run.pageControl("Album options")
        try run.queuedClick(at: run.frame(of: options).center, modifiers: [])
        try await Wait.untilIdle(
            before: ContinuousClock.now.advanced(by: .seconds(5)),
            file: #filePath,
            line: #line
        ) {
            OpenMenu.line("Edit…") != nil
        }
    }

    @MainActor
    static func openEditor(in run: GridWindow) async throws {
        try await openEditMenu(in: run)
        try OpenMenu.press("Edit…")
        try await run.settled("the release editor to attach") {
            run.window.attachedSheet != nil
        }
        _ = try await run.layerElement("Album title")
    }

    @MainActor
    static func typeTitle(in run: GridWindow) async throws -> NSWindow {
        let field = try await run.layerElement("Album title")
        try await run.focus(field.window)
        try type(editedTitle, into: field, in: run)
        return field.window
    }

    @MainActor
    static func type(
        _ text: String,
        into field: LayerControl,
        in run: GridWindow
    ) throws {
        try run.press(field)
        let editor = try #require(field.window.firstResponder as? NSTextView)
        editor.selectAll(nil)
        try HostedInput.type(text, in: field.window)
    }

    @MainActor
    static func openWithEditedTitle(in run: GridWindow) async throws -> NSWindow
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
        run: GridWindow
    ) throws {
        let fields = try AccessibilityTree.layerNodes(in: sheet)
        #expect(
            fields.contains { node in
                guard case .text(let text) = node.value else { return false }
                return run.names(node).contains("Album title") && text == value
            }
        )
    }

    static func savedCredits(
        in albums: FakeAlbums,
        form: FakeReleaseEditSnapshot,
        acceptsTrackDataLoss: Bool
    ) throws -> (albumId: String, form: FakeReleaseEditSnapshot) {
        var updated = album.album
        updated.artistLine = BridgeCreditLine(
            names: (kept + [removed, addedArtist])
                .map {
                    BridgeCreditedName(name: $0, join: nil, link: nil)
                }
        )
        albums.publishAlbum(updated)
        var saved = form
        saved.changed = false
        saved.changedParts = []
        return (album.album.id, saved)
    }

    static func artistSearch() -> FakePeopleState {
        var people = FakePeopleState()
        people.artistMatches = ["": [], addedArtist: []]
        people.catalogPeople = [
            addedArtist: .answered(people: [], unreachable: [])
        ]
        return people
    }

    @MainActor
    static func typedArtist(in run: GridWindow) async throws -> LayerControl {
        let field = try await run.layerControl(
            containing: kept[0],
            "the editor's artist field"
        )
        try run.press(field)
        let remove = try await run.layerControl(
            named: "Remove \(kept[0])",
            "the open artist dropdown"
        )
        return try await typeArtist(in: remove.window, run: run)
    }

    @MainActor
    static func typeArtist(in dropdown: NSWindow, run: GridWindow) async throws
        -> LayerControl
    {
        let search = try #require(dropdown.firstResponder as? NSTextView)
        search.insertText(addedArtist, replacementRange: search.selectedRange())
        try await Wait.until {
            run.calls("subscribeCatalogPeople") == [addedArtist]
        }
        return try await run.layerControl(
            containing: "as a new person",
            "the dropdown's Add row"
        )
    }

    @MainActor
    static func expectNewCreditCall(in run: GridWindow) {
        let assignments =
            credits(kept + [removed]).map(\.credited) + [newArtist]
        #expect(run.calls("releaseEdit.withAlbumPeople") == ["\(assignments)"])
    }

    @MainActor
    static func pressSave(_ save: LayerControl, in run: GridWindow) async throws
    {
        let previous = run.calls("saveReleaseEdit").count
        try run.press(save)
        // Save commits the active field before it reaches the bridge.
        try await Wait.until(by: ContinuousClock.now.advanced(by: .seconds(5)))
        {
            run.calls("saveReleaseEdit").count > previous
        }
        try await run.settled()
    }

    @MainActor
    static func waitForEditorToClose(in run: GridWindow) async throws {
        try await Wait.until(
            notices: [
                Wait.Notice(NSWindow.didEndSheetNotification, of: run.window)
            ],
            by: ContinuousClock.now.advanced(by: .seconds(5))
        ) {
            run.target.uiStore.sheets.isEmpty && run.window.attachedSheet == nil
        }
    }
}
