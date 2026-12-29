import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import Testing

@testable import MacComponents
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The rows of an album page's track list while Save as writes one of the
/// tracks.
///
/// Spec, §4.6: each row of the track shows a ring in place of its length,
/// which a screen reader reads as Saving.
@MainActor
@Suite("A save of a track on an album's page", .serialized)
struct AlbumPageSaveTests {
    @Test("A save of one track runs the ring's body for its row alone")
    func aSaveRunsTheRingOfItsOwnRowAlone() async throws {
        try await PageAlbum.open { run in
            let row = try run.trackRow(PageAlbum.tracks[1]).view
            let saves = try #require(
                run.handle.fakeTransfers.trackSaveShares.value
            )
            let key = Data(PageAlbum.trackId(1).utf8)
            @MainActor
            func ring() -> ProgressRingNSView? {
                row.firstDescendant(ofType: ProgressRingNSView.self)
            }

            var over = try await run.overBudget(.albumDetail(.startTrackSave)) {
                saves.deliver([ShareChange(key: key, value: 0.25)])
                try await run.settled("the row to show the ring") {
                    ring() != nil
                }
            }
            #expect(run.viewWork.bodyRuns == ["TrackSaveRing": 1])

            over += try await run.overBudget(.albumDetail(.endTrackSave)) {
                saves.deliver([ShareChange(key: key, value: nil)])
                try await run.settled("the row to show its length") {
                    ring() == nil
                }
            }
            #expect(run.viewWork.bodyRuns == ["TrackSaveRing": 1])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
