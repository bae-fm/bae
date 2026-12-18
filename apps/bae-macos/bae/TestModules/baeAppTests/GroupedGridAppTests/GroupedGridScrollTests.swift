import Foundation
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The person scrolls the grid grouped by artist from its top to its end and
/// back, with the wheel, in a window of the running app, read from the app's
/// own recording of its grid (`MotionRecording`). One album of the library
/// credits three artists, so its card stands in three groups, one after
/// another: the card on top changes from the album's card in one group to its
/// card in the next. The library of this bundle holds that album.
///
/// Every step of the wheel moves the scroll by what the wheel gives, and no
/// pass moves it against the scroll.
///
/// Spec, §2.1, *How the album grid moves*: "Once the person scrolls, the grid
/// keeps the slot on top where it stands through the next change."
@MainActor
@Suite("Scrolling past an album that several artists share", .serialized)
struct GroupedGridScrollTests {
    /// The fixture album the three artists share.
    private static let shared = "Album 20"

    @Test("With no album open", arguments: GridWindowSize.allCases)
    func withNoAlbumOpen(size: GridWindowSize) async throws {
        try await scrollBothWays(in: size, openingShared: false)
    }

    @Test("With the shared album open", arguments: GridWindowSize.allCases)
    func withTheSharedAlbumOpen(size: GridWindowSize) async throws {
        try await scrollBothWays(in: size, openingShared: true)
    }

    private func scrollBothWays(
        in size: GridWindowSize,
        openingShared: Bool
    ) async throws {
        try await GridWindow.openFake(size, hosting: .library) { run in
            let before = try #require(run.recording.passes().last)
            _ = try await run.change(
                // Headings make the grouped content taller.
                until: { [content = before.content] pass in
                    abs(pass.content - content) > 1
                },
                perform: { try run.press("Group by artist", as: .checkBox) }
            )
            if openingShared {
                var steps = 0
                while run.recording.card(Self.shared) == nil, steps < 60 {
                    try await run.scroll(by: 150)
                    steps += 1
                }
                _ = try await run.click(
                    card: Self.shared,
                    then: .open
                )
            }
            // From the top of the list, whatever the setup scrolled.
            _ = try await sweep(run, by: -150)
            var found = try await sweep(run, by: 150)
            found += try await sweep(run, by: -150)
            #expect(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// Scrolls by `step` until the content's end in the step's direction, and
    /// returns what broke the rules on the way. It stops at the first step
    /// that did not move the scroll as the wheel gave it, since the steps
    /// after it start from a place the person did not scroll to.
    private func sweep(
        _ run: GridWindow,
        by step: Double
    ) async throws -> [String] {
        func last() throws -> MotionRecording.Pass {
            try #require(run.recording.passes().last)
        }
        var found: [String] = []
        // A list this long takes fewer steps than this.
        for _ in 0..<100 {
            let start = try last()
            let end = max(0, start.content - start.visible.height)
            let room = step > 0 ? end - start.offset : start.offset
            // The wheel turns by whole pixels.
            let delta = min(abs(step), room).rounded(.down)
            if delta < 1 { return found }
            let since = run.recording.passes().count
            try await run.scroll(by: step > 0 ? delta : -delta)
            let passes = [start] + run.recording.passes().dropFirst(since)
            for (pass, next) in zip(passes, passes.dropFirst())
            where (next.offset - pass.offset) * step < -0.5 {
                found.append(
                    "\(GridMotionChecks.at(next)): the scroll moved back from \(Int(pass.offset)) to \(Int(next.offset)), keeping \(next.anchor)"
                )
            }
            let moved = abs(try last().offset - start.offset)
            if abs(moved - delta) > 1 {
                found.append(
                    "a step of \(Int(delta)) from \(Int(start.offset)) moved \(Int(moved))"
                )
                return found
            }
        }
        found.append("100 steps did not reach the content's end")
        return found
    }
}
