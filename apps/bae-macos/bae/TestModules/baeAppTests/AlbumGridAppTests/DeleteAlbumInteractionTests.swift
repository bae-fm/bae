import BaeKit
import FakeCore
import MacServices
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person answers the question a card's *Delete album…* asks, in a window
/// over a fake library that answers with the changed grid.
///
/// Spec, §2.1: deleting an album asks first, a delete that succeeds takes the
/// album from the library, and one that fails says *Delete failed* in an
/// alert.
@MainActor
@Suite("Deleting an album from its card")
struct DeleteAlbumInteractionTests {
    @Test("Delete on the question takes the album from the grid")
    func deleteTakesTheAlbumFromTheGrid() async throws {
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                change: .delete
            )
        ) { run in
            let top = try #require(run.recording.cardRows().first)
            try #require(top.count >= 3, "the top row holds \(top.count) cards")
            let title = top[2].title
            let id = try run.albumId(of: title)
            // The question takes the Mac's key focus.
            try await run.withKeyFocus {
                try run.chooseFromCardMenu("Delete album…", of: title)
                try await run.settled("the question to show") {
                    run.questionPanel != nil
                }
                let panel = try #require(run.questionPanel)
                let delete = try run.button("Delete", of: panel)

                let over = try await run.overBudget(
                    .deleteAlbum,
                    settling: "the album to leave the grid",
                    until: {
                        run.questionPanel == nil
                            && run.recording.card(title) == nil
                    }
                ) {
                    HostedInput.press(delete)
                }

                #expect(try !run.lists(title))
                #expect(run.calls("deleteAlbum") == [id])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Deleting the open album keeps its page until its detail closes")
    func deletingTheOpenAlbumKeepsItsPage() async throws {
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
            let id = try run.albumId(of: title)
            _ = try await run.click(card: title, then: .open)
            let track = "\(title) Track 1"
            #expect(try run.lists(track))
            let line = try #require(run.fake).line
            line.hold(call: "deleteAlbum")
            // The question takes the Mac's key focus.
            try await run.withKeyFocus {
                try run.chooseFromCardMenu("Delete album…", of: title)
                try await run.settled("the question to show") {
                    run.questionPanel != nil
                }
                let delete = try run.button(
                    "Delete",
                    of: try #require(run.questionPanel)
                )
                let over = try await run.overBudget(
                    .deleteOpenAlbum,
                    settling: "the album to leave the grid",
                    until: {
                        run.showsDetail(of: nil)
                            && run.recording.card(title) == nil
                    }
                ) {
                    HostedInput.press(delete)
                    try await run.settled("core to receive the delete") {
                        run.questionPanel == nil
                            && run.calls("deleteAlbum") == [id]
                    }
                    try #require(line.handOnHeld(call: "deleteAlbum"))
                    try await Wait.untilTaken(window: run.window, fake: line)
                    try await run.handOnAlbumPageReads(keeping: track)
                }

                #expect(run.calls("deleteAlbum") == [id])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A delete that fails shows the alert titled Delete failed")
    func failedDeleteSaysDeleteFailed() async throws {
        let failure = BridgeError.Diagnostic(
            category: .database,
            detail: "the delete was refused"
        )
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                change: .refuseDelete(failure)
            )
        ) { run in
            // The app's alert shows in the window that is the main one.
            run.window.identifier = ErrorAlertWindow.main.identifier
            let top = try #require(run.recording.cardRows().first)
            try #require(top.count >= 3, "the top row holds \(top.count) cards")
            let title = top[2].title
            let id = try run.albumId(of: title)
            // The question and the alert take the Mac's key focus.
            try await run.withKeyFocus {
                try run.chooseFromCardMenu("Delete album…", of: title)
                try await run.settled("the question to show") {
                    run.questionPanel != nil
                }
                let question = try #require(run.questionPanel)
                let delete = try run.button("Delete", of: question)

                let over = try await run.overBudget(
                    .failDeleteAlbum,
                    settling: "the alert to show",
                    until: {
                        run.questionPanel.map { $0 !== question } ?? false
                    }
                ) {
                    HostedInput.press(delete)
                }

                let alert = try #require(run.questionPanel)
                let words = try run.layerWords(in: alert)
                #expect(words.contains("Delete failed"), "\(words)")
                #expect(run.recording.card(title) != nil)
                #expect(run.calls("deleteAlbum") == [id])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                HostedInput.press(try run.button("OK", of: alert))
                try await run.settled("the alert to close") {
                    run.questionPanel == nil
                }
            }
        }
    }
}
