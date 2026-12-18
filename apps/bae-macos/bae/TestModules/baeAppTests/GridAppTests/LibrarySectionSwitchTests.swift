import Foundation
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The person leaves the library for Import with an album's detail open and
/// comes back, in a window of the running app, with events sent to the
/// window, read from the app's own recording of its grid (`MotionRecording`).
/// The library comes back on its first frame as it left: the detail open at
/// its height, and nothing moving.
///
/// Spec, §2.1, *How the album grid moves*: "When the person leaves the
/// library for another section and comes back, the library's first frame
/// shows the album grid as the person left it: the same scroll offset, the
/// same open detail and the same collapse of the heading above the grid."
@MainActor
@Suite("Leaving the library and coming back")
struct LibrarySectionSwitchTests {
    @Test(
        "The library comes back with its detail open and nothing moving",
        arguments: GridWindowSize.allCases
    )
    func libraryComesBackWithItsDetailOpenAndNothingMoving(
        size: GridWindowSize
    ) async throws {
        try await GridWindow.openFake(size) { run in
            let first = try #require(run.recording.cardRows().first?.first)
            _ = try await run.click(
                card: first.title,
                then: .open
            )
            // The detail stands open at its height once its spring ends.
            try await Wait.until("the detail to open and rest", within: 10) {
                let last = run.recording.passes().last
                return last?.motion == false
                    && (last?.detail?.height ?? 0) > 40
            }
            let openPass = try #require(run.recording.passes().last)
            let open = try #require(openPass.detail)
            #expect(open.height > 40, "the detail opened")

            _ = try await run.change(
                settling: "the Import section to show",
                until: { run.target.uiStore.activeSection == .importing }
            ) {
                try run.press("Import", as: .tab)
            }
            // The library is built again: its grid shows the open detail.
            let openId = try run.albumId(of: first.title)
            let back = try await run.change(
                settling:
                    "the library to show the open detail; \(run.detailState())",
                until: {
                    run.target.uiStore.activeSection == .library
                        && run.showsDetail(of: openId)
                }
            ) {
                try run.press("Library", as: .tab)
            }
            let found = Self.problems(
                of: back.passes,
                open: open,
                title: first.title
            )
            #expect(
                found.isEmpty,
                "\(found.count) passes: \(found.prefix(8).joined(separator: " / ")); the detail opened at offset \(openPass.offset), content \(openPass.content), motion \(openPass.motion)"
            )
        }
    }

    /// Every pass the library draws, from its first, shows the detail where
    /// and as high as `open` has it, and no pass has a motion.
    private static func problems(
        of passes: [MotionRecording.Pass],
        open: CGRect,
        title: String
    ) -> [String] {
        var found: [String] = []
        if passes.isEmpty {
            found.append("the library recorded no pass")
        }
        for pass in passes {
            let at = String(format: "%.3f", pass.time)
            guard let detail = pass.detail else {
                found.append(
                    "\(at): no detail, though the open of \(title) was replayed: the library does not show it"
                )
                continue
            }
            if abs(detail.height - open.height) > 1 {
                found.append(
                    "\(at): the detail is \(Int(detail.height)) high, not \(Int(open.height))"
                )
            }
            if abs(detail.minY - open.minY) > 1 {
                found.append(
                    "\(at): the detail's top is \(Int(detail.minY)), not \(Int(open.minY)), at offset \(pass.offset), content \(pass.content), anchor \(pass.anchor)"
                )
            }
            if pass.motion {
                found.append("\(at): a motion runs")
            }
        }
        return found
    }
}
