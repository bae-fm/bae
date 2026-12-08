import AppKit
import Testing

@testable import bae

/// The album grid's cards, as the person clicks them and as VoiceOver reads
/// them, in a window of the running app.
@MainActor
@Suite("The album grid's cards")
struct AlbumCardTests {
    @Test(
        "Cmd-click picks and unpicks a card, and shift-click picks the cards between"
    )
    func modifierClicksPick() async throws {
        try await GridWindow.open(.landscape) { run in
            let top = try #require(run.recording.cardRows().first)
            try #require(top.count >= 3, "the top row holds \(top.count) cards")
            let ids = run.recording.albumIds()
            let first = try #require(ids[top[0].title])
            let second = try #require(ids[top[1].title])
            let third = try #require(ids[top[2].title])
            let selection = run.target.libraryBrowseSession.albumSelection

            try await run.click(card: top[0].title, modifiers: .command)
            try await Wait.until("the first card to be picked") {
                selection.selectedIds == [first]
            }
            try await Wait.until("the first card to show its tint") {
                Self.tinted(in: run.window) == [first]
            }

            // Core reads the albums between the two cards.
            try await run.click(card: top[2].title, modifiers: .shift)
            try await Wait.until("the three cards to be picked") {
                selection.selectedIds == [first, second, third]
            }
            try await Wait.until("the three cards to show their tint") {
                Self.tinted(in: run.window) == [first, second, third]
            }

            try await run.click(card: top[1].title, modifiers: .command)
            try await Wait.until("the middle card to be unpicked") {
                selection.selectedIds == [first, third]
            }
            try await Wait.until("the middle card to lose its tint") {
                Self.tinted(in: run.window) == [first, third]
            }
        }
    }

    @Test(
        "VoiceOver reads a card's title, artist line and year, then its options"
    )
    func voiceOverReadsTheCard() async throws {
        try await GridWindow.open(.landscape) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            let card = try #require(
                Self.cards(in: run.window)
                    .first { $0.content?.album.title == title }
            )
            let content = try #require(card.content)
            let tree = try AccessibilityTree.read(
                of: run.window,
                subject: "the grid's window"
            )
            let words = try #require(
                tree.nodes.firstIndex { $0.textWords == title },
                "no element reads \(title)"
            )
            let group = try #require(tree.nodes[words].parent)
            #expect(
                tree.nodes[group].role == NSAccessibility.Role.group.rawValue
            )
            let read = tree.nodes.filter { $0.parent == group }
                .map { $0.textWords ?? "\($0.role) \($0.description ?? "")" }
            let expected =
                [content.album.title]
                + [content.artistLine, content.album.year.map(String.init)]
                .compactMap { $0 }
                + ["\(NSAccessibility.Role.button.rawValue) Album options"]
            #expect(read == expected)
        }
    }

    /// The grid's cards in `window`.
    private static func cards(in window: NSWindow) -> [AlbumCardView] {
        guard let content = window.contentView else { return [] }
        return SnapshotTestSupport.descendants(of: content)
            .compactMap { $0 as? AlbumCardView }
    }

    /// The albums whose cards show the selection's tint.
    private static func tinted(in window: NSWindow) -> Set<String> {
        Set(
            cards(in: window)
                .filter { $0.tint.opacity == 1 }
                .compactMap { $0.content?.album.id }
        )
    }
}
