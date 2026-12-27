import AppKit
import BaeKit
import FakeCore
import Testing

@testable import AlbumGrid
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person picks albums and uses a card's menu, in a window of the running
/// app.
///
/// Spec, §2.1: cmd-click picks or unpicks an album, shift-click picks the
/// albums of the cards from the last pick's card to the one clicked; a grid
/// card's menu offers *Delete album…*, which asks first.
@MainActor
@Suite("Picking albums and using a card's menu")
struct AlbumCardInteractionTests {
    @Test("Cmd-click picks a card, and tints only that card")
    func commandClickPicksACard() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let top = try Self.topRow(run)
            let id = try run.albumId(of: top[0])
            let selection = run.session.albumSelection
            let before = TileWork(run.recorder)

            let over = try await run.overBudget(
                .libraryGrid(.pickAlbumCard),
                settling: "the card to be picked",
                until: {
                    try selection.selectedIds == [id]
                        && Self.tinted(in: run.window) == [top[0]]
                }
            ) {
                try await run.click(card: top[0], modifiers: .command)
            }

            #expect(
                run.calls("albumSelection.setAlbums").last
                    == "\(selection.selectedIds.sorted())"
            )
            TileWork(run.recorder).expect(since: before, tints: 1)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Cmd-click unpicks a picked card, and takes only its tint away")
    func commandClickUnpicksACard() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let top = try Self.topRow(run)
            let first = try run.albumId(of: top[0])
            let second = try run.albumId(of: top[1])
            let selection = run.session.albumSelection
            selection.setSelected(first, selected: true)
            selection.setSelected(second, selected: true)
            try await run.settled("the two cards to show their tint") {
                try Self.tinted(in: run.window) == [top[0], top[1]]
            }
            let before = TileWork(run.recorder)

            let over = try await run.overBudget(
                .libraryGrid(.unpickAlbumCard),
                settling: "the second card to be unpicked",
                until: {
                    try selection.selectedIds == [first]
                        && Self.tinted(in: run.window) == [top[0]]
                }
            ) {
                try await run.click(card: top[1], modifiers: .command)
            }

            #expect(
                run.calls("albumSelection.setAlbums").last
                    == "\(selection.selectedIds.sorted())"
            )
            TileWork(run.recorder).expect(since: before, tints: 1)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Shift-click picks the cards between, and tints only those")
    func shiftClickPicksTheCardsBetween() async throws {
        let range = GridLibraryFixture.albums.prefix(3).map { $0.album.id }
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                albumRange: range
            )
        ) { run in
            let top = try Self.topRow(run)
            let first = try run.albumId(of: top[0])
            let second = try run.albumId(of: top[1])
            let third = try run.albumId(of: top[2])
            let selection = run.session.albumSelection
            selection.setSelected(first, selected: true)
            try await run.settled("the first card to show its tint") {
                try Self.tinted(in: run.window) == [top[0]]
            }
            let before = TileWork(run.recorder)

            // Core reads the albums between the two cards.
            let over = try await run.overBudget(
                .libraryGrid(.pickAlbumCardRange),
                settling: "the three cards to be picked",
                until: {
                    try selection.selectedIds == [first, second, third]
                        && Self.tinted(in: run.window) == Set(top[0...2])
                }
            ) {
                try await run.click(card: top[2], modifiers: .shift)
            }

            #expect(
                run.calls("albumIdsBetween") == [
                    "\(GridLibraryFixture.newestFirst), false, \(first), nil, \(third), nil"
                ]
            )
            #expect(
                run.calls("albumSelection.setAlbums").last
                    == "\(range.sorted())"
            )
            TileWork(run.recorder).expect(since: before, tints: 2)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Delete album on a card's menu asks first")
    func deleteAlbumOnACardsMenuAsksFirst() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let title = try Self.topRow(run)[0]
            // The question takes the Mac's key focus.
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .libraryGrid(.askToDeleteAlbumFromCardMenu),
                    settling: "the question to show",
                    until: { run.questionPanel != nil }
                ) {
                    try run.chooseFromCardMenu("Delete album…", of: title)
                }

                let panel = try #require(run.questionPanel)
                let cancel = try run.button("Cancel", of: panel)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                HostedInput.press(cancel)
                try await run.settled("the question to close") {
                    run.questionPanel == nil
                }
                #expect(run.recording.card(title) != nil)
                #expect(run.calls("deleteAlbum").isEmpty)
            }
        }
    }

    /// The titles of the top row's first three cards.
    private static func topRow(_ run: GridWindow) throws -> [String] {
        let top = try #require(run.recording.cardRows().first)
        try #require(top.count >= 3, "the top row holds \(top.count) cards")
        return top.prefix(3).map(\.title)
    }

    /// The titles of the albums whose cards show the selection's tint.
    private static func tinted(in window: NSWindow) throws -> Set<String> {
        let content = try #require(window.contentView)
        return Set(
            SnapshotTestSupport.descendants(of: content)
                .compactMap { $0 as? MacAlbumTile }
                .filter { $0.tint.opacity == 1 }
                .map(\.props.title)
        )
    }
}

extension AlbumCardInteractionTests {
    @Test("A click on another card opens its album and ends the picks")
    func aPressOpensTheAlbumAndEndsThePicks() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let top = try Self.topRow(run)
            try await Self.pick(top[0], in: run)
            let id = try run.albumId(of: top[1])

            let over = try await run.overBudget(
                .albumDetail(.openAlbumDetail),
                settling: "the detail of \(top[1]) to open with no card picked",
                until: {
                    try run.showsDetail(of: id)
                        && Self.tinted(in: run.window).isEmpty
                }
            ) {
                try await run.click(card: top[1])
            }

            #expect(run.session.albumSelection.selectedIds.isEmpty)
            #expect(run.calls("albumSelection.setAlbums").last == "[]")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "A screen reader opens and closes a card with Command down, and picks nothing"
    )
    func aScreenReaderOpensAndClosesACardWithCommandDown() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let title = try Self.topRow(run)[0]
            let id = try run.albumId(of: title)
            let card = try #require(Self.tiles(titled: title, in: run).first)
            try Self.holdCommand(in: run.window)

            let opened = try await run.overBudget(
                .albumDetail(.openAlbumDetail),
                settling: "the detail of \(title) to open",
                until: { run.showsDetail(of: id) }
            ) {
                #expect(card.accessibilityPerformPress())
            }
            #expect(try Self.tinted(in: run.window).isEmpty)
            #expect(opened.isEmpty, "\(opened.joined(separator: "\n"))")

            let closed = try await run.overBudget(
                .albumDetail(.closeAlbumDetailByCard),
                settling: "the detail to close",
                until: { run.showsDetail(of: nil) }
            ) {
                #expect(card.accessibilityPerformPress())
            }
            #expect(try Self.tinted(in: run.window).isEmpty)
            #expect(run.session.albumSelection.selectedIds.isEmpty)
            #expect(closed.isEmpty, "\(closed.joined(separator: "\n"))")
        }
    }

    @Test(
        "An album that two artists share shows open on one card, which a click on the other moves"
    )
    func anAlbumOfTwoArtistsShowsOpenOnOneCard() async throws {
        try await Self.withGroupedAlbums(Self.sharedByTwoArtists) { run in
            let shared = Self.sharedByTwoArtists.shared
            let title = shared.album.title
            let id = shared.album.id
            run.target.uiStore.navigateToAlbum(id)
            try await run.settled("the shared album to open") {
                try run.showsDetail(of: id)
                    && Self.openStates(of: title, in: run) == [true, false]
            }
            try await Self.showCard(of: id, under: "artist-2", in: run)
            let other = try Self.cardMiddle(of: id, under: "artist-2", in: run)

            let moved = try await run.overBudget(
                .albumDetail(.switchAlbumDetailToAnotherRow),
                settling: "the other card to show open",
                until: {
                    try run.showsDetail(of: id)
                        && Self.openStates(of: title, in: run) == [false, true]
                }
            ) {
                try run.click(at: other)
            }
            #expect(moved.isEmpty, "\(moved.joined(separator: "\n"))")

            try await Self.showCard(of: id, under: "artist-2", in: run)
            let again = try Self.cardMiddle(of: id, under: "artist-2", in: run)
            let closed = try await run.overBudget(
                .albumDetail(.closeAlbumDetailByCard),
                settling: "the detail to close",
                until: {
                    try run.showsDetail(of: nil)
                        && Self.openStates(of: title, in: run) == [
                            false, false,
                        ]
                }
            ) {
                try run.click(at: again)
            }
            #expect(closed.isEmpty, "\(closed.joined(separator: "\n"))")
        }
    }

    @Test("An album opened from a person's page ends the picks")
    func anAlbumOpenedElsewhereEndsThePicks() async throws {
        // Few enough albums that each card is in view, the page's included.
        let albums = Self.pages(0..<4)
        let handle = FakeAppHandle(
            albumRows: albums.map(\.appearance),
            albumPages: albums,
            people: FakePeopleState.runLibrary(albums: albums)
        )
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: handle,
            minimumCardRows: 1
        ) { run in
            let opened = albums[0].album
            try await Self.pick(albums[1].album.title, in: run)
            let uiStore = run.target.uiStore
            uiStore.openPerson(FakePeopleState.personId("Artist"))
            try await run.settled("the page of Artist to open") {
                !uiStore.libraryPages.isEmpty
            }

            let over = try await run.overBudget(
                .personAndWorkPages(.openAlbumFromPersonPage),
                settling: "the album to open in the grid with no card picked",
                until: {
                    run.showsDetail(of: opened.id)
                        && run.session.albumSelection.isEmpty
                }
            ) {
                try run.pressElement { $0.hasPrefix(opened.title) }
            }

            #expect(try Self.tinted(in: run.window).isEmpty)
            #expect(run.calls("albumSelection.setAlbums").last == "[]")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "Grouping with an album open far out of view scrolls once and keeps the card on top at its height"
    )
    func regroupingWithAnAlbumOpenScrollsOnce() async throws {
        try await Self.withAlbums(Self.groupedTheOtherWayRound) { run in
            let first = Self.groupedTheOtherWayRound.flat[0].album.title
            _ = try await run.click(card: first, then: .open)
            try await run.scroll(to: .end)
            try await run.settled("core to place the card on top")
            let before = try #require(run.recording.passes().last)
            let topId = try #require(
                Self.groupedTheOtherWayRound.flat
                    .map(\.album.id)
                    .first { before.anchor == "album \($0)" },
                "the grid has \(before.anchor) on top"
            )
            let top = try #require(
                run.recording.albumIds().first { $0.value == topId }
            )
            .key
            let height = try run.slot(of: top, in: before).minY

            let (change, over) = try await run.change(
                counting: .libraryGrid(.groupAlbumsByArtist),
                settling: "the grid to group by artist",
                until: { !run.headingSlots().isEmpty }
            ) {
                try run.press("Group by artist", as: .checkBox)
            }

            let offsets = [before.offset] + change.passes.map(\.offset)
            let scrolls = zip(offsets, offsets.dropFirst())
                .filter { abs($0 - $1) >= 0.5 }
            #expect(scrolls.count == 1, "the grid scrolled through \(offsets)")
            let after = try #require(change.passes.last)
            #expect(abs(try run.slot(of: top, in: after).minY - height) < 0.5)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "A click on a shared album's other card keeps the detail under the first until core places the second"
    )
    func theDetailStaysUnderItsCardUntilTheOtherIsPlaced() async throws {
        try await Self.withGroupedAlbums(Self.sharedByTwoArtists) { run in
            let shared = Self.sharedByTwoArtists.shared
            let title = shared.album.title
            let id = shared.album.id
            let first = try Self.cardMiddle(of: id, under: "artist-1", in: run)
            try await run.checkBudget(.albumDetail(.openAlbumDetail)) {
                try run.click(at: first)
                try await run.settled("the detail to open") {
                    run.showsDetail(of: id)
                }
            }
            #expect(try Self.openStates(of: title, in: run) == [true, false])
            try await Self.showCard(of: id, under: "artist-2", in: run)
            let shown = try #require(run.recording.passes().last?.detail)
            let other = try Self.cardMiddle(of: id, under: "artist-2", in: run)

            try await run.checkBudget(
                .albumDetail(.switchAlbumDetailToAnotherRow)
            ) {
                try run.click(at: other)
                try await Wait.until("the list to take the other card") {
                    run.calls("listView.setMarkedCards").last?
                        .contains("artist-2") == true
                }
                #expect(run.recording.passes().last?.detail == shown)
                #expect(
                    try Self.openStates(of: title, in: run) == [true, false]
                )

                // The list marks the other card's row before core places it.
                try await run.handOn(read: "AlbumsListViewSubscription")
                try await run.settled(
                    "the detail to move under the other card",
                    {
                        try Self.openStates(of: title, in: run) == [
                            false, true,
                        ]
                    }
                )
            }

            let pass = try #require(run.recording.passes().last)
            let card = try Self.cardFrame(of: id, under: "artist-2", in: pass)
            let underSecond = try #require(pass.detail)
            #expect(underSecond.minY > shown.minY)
            #expect(underSecond.minY >= card.maxY)
        }
    }

    @Test(
        "An album opened in the flat grid stays open on its card once grouped, and a click closes it"
    )
    func theOpenCardClosesAfterGrouping() async throws {
        try await Self.withAlbums(Self.twoArtistsOfTwo) { run in
            let title = Self.twoArtistsOfTwo.flat[0].album.title
            _ = try await run.click(card: title, then: .open)
            #expect(try Self.openStates(of: title, in: run) == [true])

            try await run.checkBudget(.libraryGrid(.groupAlbumsByArtist)) {
                try await run.groupByArtist()
            }
            #expect(try Self.openStates(of: title, in: run) == [true])

            let closed = try await run.overBudget(
                .albumDetail(.closeAlbumDetailByCard),
                settling: "the detail to close",
                until: { run.showsDetail(of: nil) }
            ) {
                try await run.click(card: title)
            }
            #expect(try Self.openStates(of: title, in: run) == [false])
            #expect(closed.isEmpty, "\(closed.joined(separator: "\n"))")
        }
    }

    @Test(
        "A shared album's other card shows closed while the open one is far out of view"
    )
    func theOtherCardStaysClosedWhileTheOpenOneIsOutOfView() async throws {
        try await Self.withGroupedAlbums(Self.sharedByArtistsFarApart) { run in
            let shared = Self.sharedByArtistsFarApart.shared
            let title = shared.album.title
            let id = shared.album.id
            try await run.scroll(to: .end)
            let far = try Self.cardMiddle(of: id, under: "artist-2", in: run)
            try await run.checkBudget(.albumDetail(.openAlbumDetail)) {
                try run.click(at: far)
                try await run.settled("the detail to open") {
                    run.showsDetail(of: id)
                }
            }
            #expect(try Self.openStates(of: title, in: run) == [true])

            let offset = try #require(run.recording.passes().last).offset
            try await run.checkBudget(.libraryGrid(.scrollGroupedAlbumGrid)) {
                try await run.scroll(by: -offset)
            }
            let pass = try #require(run.recording.passes().last)
            let first = try Self.cardFrame(of: id, under: "artist-1", in: pass)
            #expect(pass.visible.intersects(first))
            #expect(try Self.openStates(of: title, in: run) == [false])
        }
    }
}

extension AlbumCardInteractionTests {
    /// Cmd-clicks the card titled `title`, and waits for its tint.
    private static func pick(_ title: String, in run: GridWindow) async throws {
        try await run.click(card: title, modifiers: .command)
        try await run.settled("the card \(title) to show its tint") {
            try tinted(in: run.window) == [title]
        }
    }

    /// Holds Command down in `window`, as a person does before a press.
    private static func holdCommand(in window: NSWindow) throws {
        let event = try #require(
            NSEvent.keyEvent(
                with: .flagsChanged,
                location: .zero,
                modifierFlags: .command,
                timestamp: ProcessInfo.processInfo.systemUptime,
                windowNumber: window.windowNumber,
                context: nil,
                characters: "",
                charactersIgnoringModifiers: "",
                isARepeat: false,
                keyCode: 55
            )
        )
        window.sendEvent(event)
    }

    /// The tiles of the cards of the album titled `title`, from the top.
    private static func tiles(titled title: String, in run: GridWindow)
        throws -> [MacAlbumTile]
    {
        let content = try #require(run.window.contentView)
        return SnapshotTestSupport.descendants(of: content)
            .compactMap { $0 as? MacAlbumTile }
            .filter { $0.props.title == title }
            // Window coordinates grow upwards.
            .sorted {
                $0.convert($0.bounds, to: nil).maxY
                    > $1.convert($1.bounds, to: nil).maxY
            }
    }

    /// Whether each card of the album titled `title` shows open, from the
    /// top.
    private static func openStates(of title: String, in run: GridWindow)
        throws -> [Bool]
    {
        try tiles(titled: title, in: run).map(\.props.open)
    }

    /// The frame `pass` gives the card of `albumId` in the group of the artist
    /// `sectionId`.
    private static func cardFrame(
        of albumId: String,
        under sectionId: String,
        in pass: MotionRecording.Pass
    ) throws -> CGRect {
        let key =
            "album(\"\(albumId)\", sectionId: Optional(\"\(sectionId)\"))"
        return try #require(
            pass.slots[key],
            "the pass has no card of \(albumId) under \(sectionId)"
        )
    }

    /// Scrolls the grid until that card is wholly in view, where the person
    /// can click it.
    private static func showCard(
        of albumId: String,
        under sectionId: String,
        in run: GridWindow
    ) async throws {
        let pass = try #require(run.recording.passes().last)
        let frame = try cardFrame(of: albumId, under: sectionId, in: pass)
        if frame.maxY > pass.visible.maxY {
            try await run.scroll(by: frame.maxY - pass.visible.maxY)
        }
    }

    /// The middle of that card in the grid's last pass.
    private static func cardMiddle(
        of albumId: String,
        under sectionId: String,
        in run: GridWindow
    ) throws -> CGPoint {
        let pass = try #require(run.recording.passes().last)
        let frame = try cardFrame(of: albumId, under: sectionId, in: pass)
        try #require(pass.visible.contains(frame), "the card is out of view")
        return CGPoint(x: frame.midX, y: frame.midY)
    }

    /// Albums listed flat in one order, and by artist in `groups`.
    private struct Grouped {
        let flat: [FakeAlbumPage]
        let groups: [[FakeAlbumPage]]

        /// The first artist's first album, which both groups list in the
        /// fixtures that share one.
        var shared: FakeAlbumPage { groups[0][0] }
    }

    private static func pages(_ numbers: Range<Int>) -> [FakeAlbumPage] {
        numbers.map {
            FakeAlbumPage.album(number: $0, tracks: 1, hasCover: false)
        }
    }

    /// Album 0 is credited to both artists, so each artist's group has its
    /// card.
    private static var sharedByTwoArtists: Grouped {
        let albums = pages(0..<2)
        return Grouped(flat: albums, groups: [[albums[0]], albums])
    }

    /// Album 0 is credited to both artists, with thirty albums of the first
    /// between its two cards.
    private static var sharedByArtistsFarApart: Grouped {
        let albums = pages(0..<31)
        return Grouped(flat: albums, groups: [albums, [albums[0]]])
    }

    private static var twoArtistsOfTwo: Grouped {
        let albums = pages(0..<4)
        return Grouped(
            flat: albums,
            groups: [Array(albums[0..<2]), Array(albums[2...])]
        )
    }

    /// The second artist's albums come first flat, and the first artist's
    /// come first by artist.
    private static var groupedTheOtherWayRound: Grouped {
        let albums = pages(0..<60)
        return Grouped(
            flat: albums,
            groups: [Array(albums[30...]), Array(albums[..<30])]
        )
    }

    /// Runs `body` in a window over `albums`, listed flat.
    private static func withAlbums(
        _ albums: Grouped,
        _ body: (GridWindow) async throws -> Void
    ) async throws {
        let flat = albums.flat.map(\.appearance)
        let grouped = albums.groups.flatMap { $0.map(\.appearance) }
        let sections = AlbumDetailAfterWriteTests.artistSections(
            albums.groups.map(\.count)
        )
        try await GridWindow.openFake(
            .portrait,
            hosting: .library,
            handle: FakeAppHandle(
                albumRows: flat,
                albumPages: albums.flat,
                browseRows: { list in
                    if case .albumGrid(_, true) = list {
                        return .albums(rows: grouped)
                    }
                    return .albums(rows: flat)
                },
                albumSections: sections
            ),
            minimumCardRows: 1,
            body
        )
    }

    /// `withAlbums`, grouped by artist.
    private static func withGroupedAlbums(
        _ albums: Grouped,
        _ body: (GridWindow) async throws -> Void
    ) async throws {
        try await withAlbums(albums) { run in
            try await run.groupByArtist()
            try await body(run)
        }
    }
}

/// How many times the grid's cards have taken new content, and entered or
/// left the selection.
@MainActor
private struct TileWork {
    let contents: Int
    let tints: Int

    init(_ recorder: MotionRecorder) {
        contents = recorder.count(of: .cardContent)
        tints = recorder.count(of: .cardTint)
    }

    /// A click that changes the selection gives no card new content, and
    /// changes the tint of the `tints` cards it picks or unpicks alone.
    func expect(since before: Self, tints: Int) {
        #expect(contents - before.contents == 0)
        #expect(self.tints - before.tints == tints)
    }
}
