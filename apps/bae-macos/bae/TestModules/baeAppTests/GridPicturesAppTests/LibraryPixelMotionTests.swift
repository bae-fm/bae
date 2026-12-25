import Foundation
import QuartzCore
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The window's pictures of the grid through a change, read from the colours
/// of the fixture's flat covers, in a window of the running app with events
/// sent to it (`GridMotionChecks`). Next to the rules on the grid's passes,
/// these hold what the person sees:
/// - no picture shows a card blank;
/// - as a detail opens and closes, its rounded panel stays inside its slot
///   and above the next row of cards.
///
/// Spec, §2.1, *How the album grid moves*: "Every frame draws each card in
/// view at the size and place that frame's layout gives it, never blank."
/// and "Every frame draws the open detail only inside its row."
@MainActor
@Suite("The pictures of the grid through a change")
struct LibraryPixelMotionTests {
    /// Spec: "Every frame draws each card in view at the size and place that
    /// frame's layout gives it, never blank." and "Every frame draws the open
    /// detail only inside its row."
    @Test(
        "A detail opens and closes with no blank card and no panel below its slot",
        arguments: GridWindowSize.allCases
    )
    func detail(size: GridWindowSize) async throws {
        try await GridWindow.openFake(
            size,
            hosting: .library,
            pictures: true
        ) { run in
            let detail = try await openDetail(in: run)
            let (opened, slot) = (detail.opened, detail.slot)
            let restPicture = try #require(opened.frames?.last).pixels()
            let atRest = try #require(
                GridMotionChecks.PanelColours(in: restPicture, slot: slot),
                "The last picture of the opening shows no panel in \(slot)."
            )
            let closed = try await run.click(
                card: detail.title,
                then: .closed,
                pictures: true
            )
            let found =
                problems(of: opened, in: run, slot: slot, rest: atRest)
                .map { "open \($0)" }
                + problems(of: closed, in: run, slot: slot, rest: atRest)
                .map { "close \($0)" }
            #expect(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// Spec: "On every frame of a detail's opening and closing, the panel
    /// shows as the board draws it, a rounded rectangle with its border and
    /// shadow, at the height the motion gives it." The test holds the motion
    /// at each height until a picture shows it, since macOS can give no
    /// picture of a window for longer than a closing panel shows.
    @Test(
        "A closing detail's panel ends at its slot at each height",
        arguments: GridWindowSize.allCases
    )
    func closingPanel(size: GridWindowSize) async throws {
        try await GridWindow.openFake(
            size,
            hosting: .library,
            pictures: true
        ) { run in
            let recording = run.recording
            let detail = try await openDetail(in: run)
            try await run.click(card: detail.title)
            try await Wait.until("a sample of the detail closing") {
                recording.samples().last?.motion == true
            }
            let closing = try #require(
                recording.passes().last?.spring,
                "the detail closed before the clock stopped"
            )
            try await run.holdingMotion(at: closing.start) { clock in
                var above = detail.slot.maxY
                // The panel shows apart from the page for the first tenth
                // of a second of its close.
                for _ in 1...3 {
                    clock.advance(by: 0.03)
                    var found = ["the grid shows no smaller detail"]
                    try await Wait.until(
                        "a picture of the panel above row \(above): \(found)"
                    ) {
                        guard let sample = recording.samples().last,
                            let drawn = sample.detail, drawn.maxY < above - 4,
                            let frame = recording.frames().last
                        else { return false }
                        found = try GridMotionChecks.heldPanelProblems(
                            frame,
                            at: sample,
                            drawn: drawn,
                            slot: detail.slot
                        )
                        guard found.isEmpty else { return false }
                        above = drawn.maxY
                        return true
                    }
                }
            }
        }
    }

    /// A detail that a test opened.
    private struct OpenedDetail {
        /// The title of the detail's card.
        let title: String
        /// The recording of the opening.
        let opened: RecordedChange
        /// The detail's slot at rest.
        let slot: CGRect
    }

    /// Scrolls to the middle of the grid and opens the detail of the first
    /// card in view, with the panel's bottom edge in view.
    private func openDetail(in run: GridWindow) async throws -> OpenedDetail {
        let recording = run.recording
        try await run.scroll(to: .middle)
        // Leave room for the bottom edge at rest in the wide window.
        let card = try #require(recording.cardRows().first?.first)
        let visible = try #require(recording.passes().last).visible
        let inset = card.frame.minY - visible.minY
        if inset >= 9 {
            try await run.scroll(by: inset - 8)
        }
        try await run.waitForCovers()
        let opened = try await run.click(
            card: card.title,
            then: .open,
            pictures: true
        )
        let rest = try #require(opened.passes.last)
        let slot = try #require(rest.detail)
        try #require(
            slot.maxY < rest.visible.maxY - 8,
            "The panel needs eight points below its bottom at \(slot.maxY). The grid ends at \(rest.visible.maxY)."
        )
        return OpenedDetail(title: card.title, opened: opened, slot: slot)
    }

    /// What the pictures of `change` show wrong: a blank card, a panel out
    /// of `slot`, which `rest` shows at rest, and content laid out twice.
    private func problems(
        of change: RecordedChange,
        in run: GridWindow,
        slot: CGRect,
        rest: GridMotionChecks.PanelColours
    ) -> [String] {
        GridMotionChecks.coverProblems(
            change,
            titles: run.recorder.titles,
            sizes: false
        )
            + GridMotionChecks.panelProblems(change, slot: slot, rest: rest)
            + GridMotionChecks.contentLaysOutOnce(change)
    }

    /// Spec: "A detail's panel and its shadow appear in the same frame."
    @Test("Scrolling back to an open detail never shows its shadow alone")
    func shadowComesWithThePanel() async throws {
        try await GridWindow.openFake(.landscape, pictures: true) { run in
            let recording = run.recording
            try await run.scroll(to: .middle)
            let title = try #require(recording.cardRows().first?.first).title
            let opened = try await run.click(
                card: title,
                then: .open
            )
            let rest = try #require(opened.passes.last)
            let slot = try #require(rest.detail)
            try await recording.picturesCatchUp()
            // A point of the panel clear of its contents.
            let x = Int(slot.maxX) - 70
            let y = Int(slot.minY) + 150
            let panel = try #require(recording.frames().last).pixels()
                .colour(x: x, y: y)

            try await run.scroll(by: -rest.offset)
            try await recording.picturesCatchUp()
            let away = try #require(recording.passes().last)
            #expect(away.detail == nil, "the scroll away kept the detail")

            let back = try await recording.stretch {
                let time = CACurrentMediaTime()
                try await run.scroll(by: rest.offset)
                try await Wait.until("the panel to show again") {
                    // A picture taken since the scroll back began.
                    guard let last = recording.frames().last, last.time >= time
                    else { return false }
                    let pixels = try last.pixels()
                    return MotionRecording.Pixels.similar(
                        pixels.colour(x: x, y: y),
                        panel
                    )
                }
                return recording.frames().filter { $0.time >= time }
            }
            let found = GridMotionChecks.loneShadow(
                back,
                x: x,
                slot: slot,
                visible: rest.visible
            )
            #expect(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }
}
