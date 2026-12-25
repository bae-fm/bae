import CoreGraphics
import Foundation
import Testing

@testable import AlbumGrid
@testable import MacComponents
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person scrolls the grid grouped by artist, in a window of the running
/// app, read from the app's own recording of its grid (`MotionRecording`).
/// On every pass and every sample of the screen:
/// - once an artist's heading has scrolled past the line under the library's
///   heading, the strip of that artist stands at the line, and before that no
///   strip shows;
/// - when the next artist's heading comes within the strip's height of the
///   line, the strip's bottom stands at that heading's top;
/// - the strip stands over every card and heading.
///
/// Spec, §2.1: "On a Mac the strip stands under the library's heading, and the
/// next artist's heading, as it comes up, pushes the strip up and then takes
/// its place."
@MainActor
@Suite("The pinned artist heading", .serialized)
struct PinnedHeadingTests {
    /// How far the grid's scroll view reaches up over the library's heading
    /// (`albumGridRingReach`).
    private static let ring = 2.0

    @Test(
        "It stays under the heading as the albums scroll, and is pushed up",
        arguments: GridWindowSize.allCases
    )
    func staysAndIsPushed(size: GridWindowSize) async throws {
        try await grouped(size) { run in
            var shown = false
            var pushed = false
            for _ in 0..<40 where !(shown && pushed) {
                let last = try #require(run.recording.passes().last)
                try await run.scroll(by: Self.towardAPush(from: last))
                try await run.recording.samplesCatchUp()
                let found =
                    Self.problems(in: run.recording.passes())
                    + Self.problems(in: run.recording.samples())
                #expect(found.isEmpty, "\(found.prefix(6))")
                guard let pass = run.recording.passes().last else { continue }
                shown = shown || pass.pinned != nil
                if let strip = pass.pinned,
                    strip.minY < pass.visible.minY + Self.ring - 0.5
                {
                    pushed = true
                }
            }
            #expect(shown, "the strip never showed")
            #expect(pushed, "no heading ever pushed the strip up")
        }
    }

    @Test(
        "It stands over the cards and every frame of a detail's opening",
        arguments: GridWindowSize.allCases
    )
    func staysThroughADetail(size: GridWindowSize) async throws {
        try await grouped(size) { run in
            for _ in 0..<6 { try await run.scroll(by: 150) }
            let card = try #require(
                run.recording.cardRows().flatMap { $0 }.last
            )
            let change = try await run.click(
                card: card.title,
                then: .open
            )
            let found =
                Self.problems(in: change.passes)
                + Self.problems(in: change.samples)
                + GridMotionChecks.stacking(change.samples)
                + Self.overlaps(change.samples)
            #expect(found.isEmpty, "\(found.prefix(6))")
            #expect(change.samples.contains { $0.pinned != nil })
        }
    }

    @Test("An open detail at the top covers it, and it takes no click")
    func anOpenDetailCoversTheStrip() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            try await run.groupByArtist()
            let card = try #require(run.recording.cardRows().first?.first)
            try await run.clickAndSettle(card: card.title, then: .open)
            // Until the detail's top stands at the line the strip stands at.
            let opened = try #require(run.recording.passes().last)
            let top = try Self.detail(in: opened).minY
            try await run.scroll(
                by: (top - opened.visible.minY - Self.ring).rounded(.up)
            )
            try await run.recording.samplesCatchUp()

            let pass = try #require(run.recording.passes().last)
            let strip = try #require(pass.pinned)
            let point = CGPoint(x: strip.midX, y: strip.midY)
            let detail = try Self.detail(in: pass)
            #expect(detail.minY <= strip.minY + 0.5)
            #expect(detail.contains(point), "\(detail) leaves \(strip) bare")
            let sample = try #require(run.recording.samples().last)
            let overlaps = Self.overlaps([sample])
            let stacking = GridMotionChecks.stacking([sample])
            #expect(overlaps.isEmpty && stacking.isEmpty, "\(stacking)")

            try await run.checkBudget(.clickDetailOverPinnedStrip) {
                try run.click(at: point)
            }

            #expect(run.target.uiStore.libraryPages.isEmpty)
            #expect(run.calls("personHead.setId").isEmpty)
        }
    }

    @Test("In a window wider than the grid's column it keeps to that column")
    func stripKeepsToTheGridsColumn() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            try await run.groupByArtist()

            let over = try await run.overBudget(
                .scrollGroupedAlbumGrid,
                settling: "the strip to show",
                until: { run.recording.passes().last?.pinned != nil }
            ) {
                try await run.scroll(by: 300)
            }

            let pass = try #require(run.recording.passes().last)
            let strip = try #require(pass.pinned)
            let column = LibraryContentContainer.maxWidth
            try #require(pass.visible.width > column)
            #expect(abs(strip.width - column) <= 0.5, "\(strip)")
            #expect(
                abs(strip.midX - pass.visible.midX) <= 0.5,
                "\(strip) in \(pass.visible)"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// The frame of the open album's detail in `facts`.
    private static func detail(in facts: some GridFacts) throws -> CGRect {
        try #require(
            facts.slots.first { $0.key.hasPrefix("detail") }?.value,
            "no detail is drawn"
        )
    }

    /// How far to scroll from `pass` so that the next heading comes to the
    /// middle of the strip, where it pushes the strip up. With no strip, or
    /// with the next heading not yet placed, half of what is in view: too
    /// little to take an unplaced heading past the line.
    private static func towardAPush(from pass: MotionRecording.Pass)
        -> Double
    {
        let line = pass.visible.minY + ring
        if let strip = pass.pinned,
            let next = pass.slots
                .filter({ $0.key.hasPrefix("heading") })
                .map(\.value.minY)
                .filter({ $0 >= line + strip.height })
                .min()
        {
            return next - line - strip.height / 2
        }
        return pass.visible.height / 2
    }

    /// The samples in which a card or heading stands over the strip.
    private static func overlaps(_ samples: [MotionRecording.Sample])
        -> [String]
    {
        samples.compactMap { sample in
            guard let strip = sample.stack.firstIndex(of: "pinned heading")
            else { return nil }
            let over = sample.stack.enumerated()
                .filter {
                    $0.offset > strip && !$0.element.hasPrefix("shadow ")
                        && !$0.element.hasPrefix("detail")
                }
            return over.isEmpty
                ? nil
                : "\(GridMotionChecks.at(sample)): \(over.map(\.element)) stand over the strip"
        }
    }

    private func grouped(
        _ size: GridWindowSize,
        _ body: @MainActor (GridWindow) async throws -> Void
    ) async throws {
        try await GridWindow.openFake(size, hosting: .library) {
            run in
            let before = try #require(run.recording.passes().last)
            _ = try await run.change(
                until: { [content = before.content] pass in
                    abs(pass.content - content) > 1
                },
                perform: { try run.press("Group by artist", as: .checkBox) }
            )
            try await body(run)
        }
    }

    /// What breaks the rules of the strip in each of `facts`.
    private static func problems(in facts: [some GridFacts]) -> [String] {
        facts.flatMap { problems(of: $0) }
    }

    private static func problems(of facts: some GridFacts) -> [String] {
        let line = facts.visible.minY + ring
        let headings = facts.slots.filter { $0.key.hasPrefix("heading") }
        let state =
            "line \(line), offset \(facts.offset), visible \(facts.visible), headings \(headings.values.map(\.minY).sorted()), strip \(String(describing: facts.pinned))"
        var found: [String] = []
        guard let strip = facts.pinned else {
            // At the top no heading has scrolled past the line.
            guard facts.offset > 0 else { return [] }
            for (name, frame) in headings
            where frame.minY < line - 0.5
                && frame.maxY > facts.visible.minY
                && facts.opacity(ofSlot: name) > 0
            {
                found.append(
                    "\(GridMotionChecks.at(facts)): \(name) is past the line at \(frame.minY) with no strip; \(state)"
                )
            }
            return found
        }
        if strip.minY > line + 0.5 {
            found.append(
                "\(GridMotionChecks.at(facts)): the strip stands at \(strip.minY), under the line \(line)"
            )
        }
        if strip.minY < line - 0.5 {
            // Pushed: the next heading's top is the strip's bottom.
            let next = headings.values.first {
                abs($0.minY - strip.maxY) < 0.5
            }
            if next == nil {
                found.append(
                    "\(GridMotionChecks.at(facts)): the strip at \(strip.minY)...\(strip.maxY) is above the line and no heading pushes it; \(state)"
                )
            }
        }
        return found
    }
}
