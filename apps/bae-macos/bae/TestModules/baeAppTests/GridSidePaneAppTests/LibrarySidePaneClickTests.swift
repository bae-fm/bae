import Foundation
import Testing

@testable import MacComponents
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person clicks while the side pane slides, in a window that reads from
/// left to right. Spec, §2.1, *How the album grid moves*: "During a motion, a
/// click goes to what the screen draws under the pointer".
@MainActor
@Suite("A click while the side pane slides")
struct LibrarySidePaneClickTests {
    /// The pane takes the right of the window, where the row's last card is.
    @Test("A card the pane has yet to cover takes a click")
    func aCardThePaneHasYetToCoverTakesAClick() async throws {
        try await GridWindow.openFake(.landscape) { run in
            let card = try #require(
                run.recording.cardRows().first?
                    .max { $0.frame.minX < $1.frame.minX }
            )
            let place = CGPoint(x: card.frame.midX, y: card.frame.midY)
            let window = try #require(run.window.contentView).bounds.width
            #expect(place.x > window - MacSidePaneLayout.width)
            let id = try run.albumId(of: card.title)
            let queue = try run.control("Queue")
            run.window.layoutIfNeeded()
            try await run.window.holdingMotion { clock in
                try run.click(centerOf: queue)
                try await clock.startMotions()
                try await Wait.until("the pane's slide to begin") {
                    run.recording.passes().last?.motion == true
                }
                run.viewWork.startInteraction()
                try run.click(at: place)
            }
            try await run.settled("the card's detail to open") {
                run.showsDetail(of: id)
            }
            WorkBudgets.expectWithin(
                .albumDetail(.openAlbumDetail),
                counter: run.viewWork
            )
            #expect(run.calls("albumHead.setId").last == id)
        }
    }

    /// The card's final place is under the pane as the pane starts to close.
    @Test("A press on the closing pane opens no card")
    func aPressOnTheClosingPaneOpensNoCard() async throws {
        try await GridWindow.openFake(.landscape) { run in
            _ = try await run.toggleSidePane(opening: true)
            let queue = try run.control("Queue")
            run.window.layoutIfNeeded()
            let width = try #require(run.window.contentView).bounds.width
            run.viewWork.startInteraction()
            try await run.window.holdingMotion { clock in
                try run.click(centerOf: queue)
                try await clock.startMotions()
                try await Wait.until("the pane's slide to begin") {
                    run.recording.passes().last?.motion == true
                }
                // The last pass gives each card its final place.
                let card = try #require(
                    run.recording.cardRows().first?
                        .max { $0.frame.minX < $1.frame.minX }
                )
                let place = CGPoint(x: card.frame.midX, y: card.frame.midY)
                #expect(place.x > width - MacSidePaneLayout.width)
                try run.click(at: place)
            }
            try await run.settled("the side pane to come to rest") {
                run.recording.passes().last?.motion == false
            }
            // The press adds no work to the pane's close.
            WorkBudgets.expectWithin(
                .queueAndPlaylists(.closeQueuePane),
                counter: run.viewWork
            )
            #expect(run.showsDetail(of: nil), "\(run.detailState())")
            #expect(run.calls("albumHead.setId").isEmpty)
        }
    }
}
