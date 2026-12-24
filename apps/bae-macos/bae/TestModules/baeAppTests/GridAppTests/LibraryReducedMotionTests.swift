import AppKit
import Foundation
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The person opens and closes a detail and resizes the window while the
/// system reduces motion, read from the app's own recording of its grid
/// (`MotionRecording`): every frame shows each card and detail where it stood
/// before the change or where it stands after it, and no spring runs.
///
/// Spec, §2.1, *How the album grid moves*: "When the system reduces motion,
/// the grid shows each new place at once."
@MainActor
@Suite("The grid with reduced motion")
struct LibraryReducedMotionTests {
    @Test("A detail opens at once")
    func aDetailOpensAtOnce() async throws {
        try await open { run, title in
            let before = try #require(run.recording.passes().last)
            let opened = try await run.click(card: title, then: .open)

            try Self.expectAtOnce(opened, before: before)
        }
    }

    @Test("A detail closes at once")
    func aDetailClosesAtOnce() async throws {
        try await open { run, title in
            _ = try await run.click(card: title, then: .open)
            let before = try #require(run.recording.passes().last)
            let closed = try await run.click(card: title, then: .closed)

            try Self.expectAtOnce(closed, before: before)
        }
    }

    @Test("A change of the column count shows at once")
    func aColumnChangeShowsAtOnce() async throws {
        try await open { run, _ in
            let before = try #require(run.recording.passes().last)
            let columns = GridMotionChecks.topRow(before).count
            let frame = run.window.frame
            let resized = try await run.change(
                until: { GridMotionChecks.topRow($0).count != columns }
            ) {
                run.window.setFrame(
                    CGRect(
                        x: frame.minX,
                        y: frame.minY,
                        width: frame.width - 300,
                        height: frame.height
                    ),
                    display: true
                )
            }

            try Self.expectAtOnce(resized, before: before)
        }
    }

    /// Runs `body` in a window whose system reduces motion, with the title of
    /// the grid's first card.
    private func open(
        _ body: (GridWindow, String) async throws -> Void
    ) async throws {
        try await GridWindow.openFake(
            .landscape,
            hosting: .reducedMotionLibrary
        ) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            try await body(run, title)
        }
    }

    private static func expectAtOnce(
        _ change: RecordedChange,
        before: MotionRecording.Pass
    ) throws {
        let after = try #require(change.passes.last)
        let sprung = change.passes.filter(\.motion)
        #expect(sprung.isEmpty, "a spring ran")
        let between = change.samples.flatMap { sample in
            sample.slots.compactMap { key, frame -> String? in
                let places = [before.slots[key], after.slots[key]]
                    .compactMap(\.self)
                return places.contains {
                    GridMotionChecks.distance($0, frame) <= 1
                }
                    ? nil
                    : "\(GridMotionChecks.at(sample)): \(key) at \(frame), not at \(places)"
            }
        }
        #expect(
            between.isEmpty,
            "\(between.count) places: \(between.prefix(4).joined(separator: " / "))"
        )
    }
}
