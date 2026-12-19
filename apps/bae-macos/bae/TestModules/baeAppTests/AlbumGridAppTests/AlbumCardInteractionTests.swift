import AppKit
import BaeKit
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
                .pickAlbumCard,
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
                .unpickAlbumCard,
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
                .pickAlbumCardRange,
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
                    .askToDeleteAlbumFromCardMenu,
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
