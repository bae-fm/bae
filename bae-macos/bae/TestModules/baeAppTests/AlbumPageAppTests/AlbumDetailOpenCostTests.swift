import BaeKit
import BaeKitViews
import Foundation
import Testing

@testable import AlbumPage
@testable import baeAppTestSupport

/// The person opens an album's detail on the grid, in a window of the running
/// app, and the window's recorder counts the SwiftUI work of the detail's
/// track rows (`TrackRowView`) from the click until the detail rests open:
/// how many times the rows ran their bodies, and how many times SwiftUI asked
/// them for their size, placed them or asked for one of their alignment
/// guides. The counts, unlike times, are the same on a loaded machine.
@MainActor
@Suite("The work of opening an album's detail")
struct AlbumDetailOpenCostTests {
    @Test("Opening a detail counts the work of each of its track rows")
    func openingCountsEachRowsWork() async throws {
        try await GridWindow.open(.landscape) { run in
            // The newest album, first in the grid, has 8 tracks.
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            let rows = 8
            let recorder = run.recorder
            let before =
                recorder.viewWork.work(of: "TrackRowView")
                ?? ViewCounts()
            _ = try await run.click(
                card: title,
                then: .open
            )
            // The detail opens once it has read its rows; the passes its rows
            // ask for after the motion end at the next idle.
            try await run.settled(
                "the detail's \(rows) rows to run their bodies"
            ) {
                (recorder.viewWork.work(of: "TrackRowView")?.bodies ?? 0)
                    - before.bodies >= rows
            }
            let work =
                try #require(recorder.viewWork.work(of: "TrackRowView"))
                - before
            #expect(work.bodies >= rows, "the rows ran \(work)")
            #expect(work.sizes >= rows, "the rows ran \(work)")
            #expect(work.placements >= rows, "the rows ran \(work)")
        }
    }
}
