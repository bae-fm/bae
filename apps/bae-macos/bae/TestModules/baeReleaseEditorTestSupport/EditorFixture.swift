import AppKit
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport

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
    static let existingAlbumResult = BridgeAlbumSearchResult(
        id: existingAlbum.id,
        title: existingAlbum.title,
        year: existingAlbum.year,
        artistLine: existingAlbum.artistLine,
        cover: existingAlbum.cover
    )
    /// A library person the artist dropdown's search finds.
    static let libraryPerson = BridgeArtistSearchResult(
        artist: BridgeExistingPerson(
            personId: "library-guest-four",
            name: "Guest Four Quartet",
            sortName: nil,
            musicbrainzArtistId: nil,
            discogsArtistId: nil
        ),
        image: nil,
        matchedOtherName: nil,
        says: nil
    )
    static let tracks = album.page.trackList.trackGroups.flatMap(\.tracks)
        .map {
            BridgeRawTrackEdit(
                id: $0.id,
                title: $0.title,
                file: nil
            )
        }

    struct ScriptError: Error, CustomStringConvertible {
        let description: String

        init(_ description: String) {
            self.description = description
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
        setPeople(PreviewData.libraryCredits(kept + [removed]), in: &snapshot)
        return snapshot
    }()
}

extension EditorFixture {
    /// Presses the artist field that shows `shown`. Returns the field and the
    /// open dropdown's Remove button of `credit`.
    @MainActor
    static func openArtistDropdown(
        in run: HarnessWindow,
        showing shown: String = kept[0],
        removing credit: String
    ) async throws -> (field: LayerControl, remove: LayerControl) {
        let field = try await run.layerControl(
            containing: shown,
            "the editor's artist field"
        )
        try run.press(field)
        let remove = try await run.layerControl(
            named: "Remove \(credit)",
            "the open artist dropdown"
        )
        return (field, remove)
    }

    /// Opens the dropdown of the artist field that shows `shown`, for the
    /// Remove button of `shown`.
    @MainActor
    static func openArtistDropdown(
        in run: HarnessWindow,
        showing shown: String = kept[0]
    ) async throws -> (field: LayerControl, remove: LayerControl) {
        try await openArtistDropdown(in: run, showing: shown, removing: shown)
    }

    /// A person MusicBrainz lists under `name`, whom the library doesn't
    /// hold.
    static func catalogPerson(named name: String) -> BridgeCatalogPerson {
        BridgeCatalogPerson(
            found: BridgeCatalogArtistMatch(
                recordId: "record-\(name)",
                name: name,
                says: .musicBrainz(
                    disambiguation: "singer",
                    kind: .person,
                    country: "CA",
                    begin: "1990",
                    end: nil
                )
            ),
            credit: BridgeArtistCredit(
                name: name,
                sortName: nil,
                musicbrainzArtistId: "record-\(name)",
                discogsArtistId: nil,
                creditedAs: nil
            )
        )
    }

    /// The opening form with `artists` as the album's artist field.
    static func opening(albumArtists artists: BridgeArtistField)
        -> FakeReleaseEditSnapshot
    {
        var form = opening
        form.albumArtists = artists
        return form
    }

    /// `change`, which answers an edit of the album's artists with `artists`.
    static func answeringPeople(with artists: BridgeArtistField)
        -> FakeReleaseEditForm.Change
    {
        { before, edit in
            guard case .albumPeople = edit else {
                return try change(before, edit)
            }
            var after = before
            after.albumArtists = artists
            after.changedParts = [.albumArtists]
            after.changed = true
            return after
        }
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
        case .albumPeople(let edit):
            let assignments = bridgeCreditsAfter(
                credits: after.albumArtists?.credits.map(\.credited) ?? [],
                edit: edit
            )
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
        case .labels(let changes):
            try after.values.pressing.apply(changes)
        case .barcodes(let changes):
            try after.values.pressing.apply(changes)
        case .album(.album(let id)):
            after.filedAlbum = .picked(
                albumId: id,
                line: .titleAndPeople(
                    title: existingAlbum.title,
                    artistLine: existingAlbum.artistLine
                )
            )
            after.changedParts = [.filedAlbum]
        case .album(.records):
            after.filedAlbum = opening.filedAlbum
            after.changedParts = [.filedAlbum]
        case .album(.new):
            after.filedAlbum = .pickedNew
            after.changedParts = [.filedAlbum]
        case .unlink:
            after.head?.records = nil
            after.changedParts = [.head]
        case .catalog:
            after.values.albumTitle = pickedTitle
        case .fileTags:
            after.values.albumTitle = fileTitle
            if after.head?.discogsPage != nil {
                after.head?.discogsPage = nil
                after.changedParts = [.head]
            }
        case .clear:
            clearMetadata(in: &after)
        case .track(let id, let change):
            after.tracks = editedTracks(of: id, by: change)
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
                PreviewData.libraryCredits(kept + [removed]) + [new],
                standing: .someNew(count: 1),
                in: &answer
            )
        }
        else {
            setPeople(PreviewData.libraryCredits(kept), in: &answer)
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

    /// The opening track table with `change` made to the track `id`.
    static func editedTracks(
        of id: String,
        by change: BridgeTrackChange
    ) -> [BridgeTrackTableSide] {
        guard var request = tracks.first(where: { $0.id == id }) else {
            preconditionFailure("The fixture has no track \(id).")
        }
        request = request.applying(change)
        let artist: BridgeTrackArtistDisplay
        if case .artists = change {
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
        return trackTable(
            tracks.map { track in
                track.id == request.id
                    ? (request, artist) : (track, .albumArtist)
            }
        )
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

    /// Opens the album picker's search in `editor`, types `words` and returns
    /// the picker once it has asked the library for them.
    @MainActor
    static func searchAlbums(
        for words: String,
        in editor: NSWindow,
        run: HarnessWindow,
        clock: ManualClock
    ) async throws -> NSWindow {
        let (panel, text) = try await openAlbumSearch(in: editor, run: run)
        text.insertText(words, replacementRange: text.selectedRange())
        let page = BridgePagedList.searchAlbums(query: words)
        try await clock.untilSleeps(begun: 1)
        clock.advance(by: .milliseconds(200))
        try await run.settled("the album picker to search the library") {
            run.calls("subscribeListPage") == ["\(page), 0, \(UInt64.max)"]
        }
        return panel
    }

    /// Opens the album picker's search in `editor` and returns the picker
    /// with the text view of its field, which has the keys.
    @MainActor
    static func openAlbumSearch(
        in editor: NSWindow,
        run: HarnessWindow
    ) async throws -> (NSWindow, NSTextView) {
        let nodes = try AccessibilityTree.layerNodes(in: editor)
        let picker = try #require(
            run.enabledControl(
                of: .popUpButton,
                among: nodes,
                named: { $0 == "Album" }
            )
        )
        try run.press(LayerControl(window: editor, node: picker))
        try await run.chooseInMenu("Choose another album…")
        try await run.settled()
        let panel = try #require(
            editor.childWindows?.first { $0 is NSPanel && $0.isVisible }
        )
        let field = try #require(
            try AccessibilityTree.layerNodes(in: panel)
                .first { $0.role == "AXTextField" }
        )
        try run.press(LayerControl(window: panel, node: field))
        return (panel, try #require(panel.firstResponder as? NSTextView))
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
        updated.artistLine = linkedLine(
            form.albumArtists?.credits.map(\.credited) ?? []
        )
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
            addedArtist: .success(
                .answered(people: [], unreachable: nil, discogsPage: nil)
            )
        ]
        return people
    }

    @MainActor
    static func typedArtist(in run: HarnessWindow, clock: ManualClock)
        async throws
        -> LayerControl
    {
        let dropdown = try await openArtistDropdown(in: run).remove.window
        return try await typeArtist(in: dropdown, run: run, clock: clock)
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
        try await clock.untilSleeps(begun: 2)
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
        let edit = BridgeCreditsEdit.add(credit: newArtist)
        #expect(run.calls("releaseEdit.withAlbumPeopleEdit") == ["\(edit)"])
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

@MainActor
func hasField(
    named name: String,
    value: String,
    in window: NSWindow,
    run: HarnessWindow
) throws -> Bool {
    try AccessibilityTree.layerNodes(in: window)
        .contains { node in
            guard case .text(let text) = node.value else { return false }
            return run.names(node).contains(name) && text == value
        }
}

/// The line `name` of the open menu, once the menu lists it.
@MainActor
func menuLine(_ name: String, in run: HarnessWindow) async throws
    -> NSAccessibilityElement
{
    try await run.settled("the menu to list \(name)") {
        OpenMenu.line(name) != nil
    }
    return try #require(OpenMenu.line(name))
}
