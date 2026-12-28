import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person closes an open detail in a window of the running app, read
/// from the app's own recording of its grid (`MotionRecording`), and acts
/// while it closes. The close button closes it as its row does: the slot is
/// on every frame as tall as the detail's spring has it then.
///
/// Spec, §2.1, *How the album grid moves*: "Every way of opening or closing a
/// detail, such as a click on the card, the detail's close button, a menu
/// command, the side pane, or the open album leaving the list, runs on the
/// same spring." and "On a Mac, a closing detail's buttons are turned off
/// while it closes, so they take no click and no keyboard focus". Each case
/// counts its input's view work against its budget.
@MainActor
@Suite("Ways to close a detail")
struct LibraryClosePathsTests {
    @Test(
        "The close button closes on the spring",
        arguments: GridWindowSize.allCases
    )
    func theCloseButtonClosesOnTheSpring(size: GridWindowSize) async throws {
        try await GridWindow.openFake(size, hosting: .library) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            _ = try await run.click(
                card: title,
                then: .open
            )
            let before = try #require(run.recording.passes().last)
            let close = try run.middle(of: "Close")
            let (closed, over) = try await run.change(
                counting: .albumDetail(.closeAlbumDetailByButton),
                settling: "the detail to close",
                until: { run.showsDetail(of: nil) }
            ) {
                try run.click(at: close)
            }
            let found =
                bridgeAlbumGridDetailShrinks(
                    frames: closed.samples.frames,
                    full: try #require(before.detail).height,
                    shares: try closed.springShares
                )
                + bridgeAlbumGridRowsFollowDetail(
                    frames: closed.samples.frames
                )
                + bridgeMotionScrollInsideContent(
                    frames: closed.samples.frames.map(\.view)
                )
            #expect(
                found.isEmpty,
                "\(found.prefix(4).joined(separator: " / "))"
            )
            #expect(try !run.lists("\(title) Track 1"))
            #expect(run.recording.card(title) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// A detail that opens where another still closes takes the press on its
    /// close button.
    @Test("The open detail takes a press over a closing one")
    func theOpenDetailTakesAPressOverAClosingOne() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let row = try #require(run.recording.cardRows().first)
            let first = row[0].title
            let beside = row[1].title
            _ = try await run.click(card: first, then: .open)
            let besideId = try run.albumId(of: beside)

            try await run.window.holdingMotion { clock in
                try await run.click(card: first)
                try await run.handingOnAnswers {
                    try !run.closingDetailSlots().isEmpty
                }
                try await run.click(card: beside)
                try await run.handingOnAnswers {
                    try run.recording.passes().last?.openDetail
                        == "detail(\"\(besideId)\")"
                        && run.lists("\(beside) Track 1")
                }
                #expect(try !run.closingDetailSlots().isEmpty)
                let close = try run.middle(of: "Close")

                let counter = run.viewWork
                try await run.counting(
                    "a press on the open detail's close button",
                    counter: counter
                ) {
                    try run.click(at: close)
                    clock.release()
                    try await run.settled("the detail to close") {
                        run.showsDetail(of: nil)
                    }
                }
                let over = WorkBudgets.overBudget(
                    .albumDetail(.closeAlbumDetailByButton),
                    counter: counter
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// A menu that the detail opened can outlive its album, and closing the
    /// menu during the close leaves the detail alone.
    @Test("A menu closed during a close gives the detail no focus")
    func aMenuClosedDuringACloseGivesTheDetailNoFocus() async throws {
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                change: .delete
            )
        ) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            _ = try await run.click(card: title, then: .open)
            let albumId = try run.albumId(of: title)
            let albums = try #require(run.handle.albumArea)
            let row = try run.textFrame("\(title) Track 1")

            try await run.withKeyFocus {
                try run.rightClick(at: row.center)
                try await run.settled("the track's menu to open") {
                    OpenMenu.lines() != nil
                }
                let focused = run.window.firstResponder

                try await run.window.holdingMotion { clock in
                    albums.removeFromList(albumId)
                    try await run.handingOnAnswers {
                        try !run.closingDetailSlots().isEmpty
                    }
                    #expect(OpenMenu.lines() != nil)

                    let counter = run.viewWork
                    try await run.counting(
                        "Escape in a menu over a closing detail",
                        counter: counter
                    ) {
                        try HostedMenus.close()
                        #expect(OpenMenu.lines() == nil)
                        let closing = try run.closingDetailSlots()
                        #expect(!closing.isEmpty)
                        let keys = run.window.firstResponder
                        #expect(keys === focused)
                        #expect(
                            !closing.contains { slot in
                                (keys as? NSView)?.isDescendant(of: slot)
                                    == true
                            }
                        )
                        clock.release()
                        try await run.settled("the detail to close") {
                            run.showsDetail(of: nil)
                        }
                    }
                    let over = WorkBudgets.overBudget(
                        .albumDetail(.closeMenuOverClosingDetail),
                        counter: counter
                    )
                    #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                }
            }
        }
    }
}
