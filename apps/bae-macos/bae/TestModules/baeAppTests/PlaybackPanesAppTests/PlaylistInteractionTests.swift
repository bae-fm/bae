import AppKit
import BaeKit
import FakeCore
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §5.3 *Playlists*: the side pane's list, a playlist's page and what
/// its owner changes there.
@MainActor
@Suite("Playlist interactions", .serialized)
struct PlaylistInteractionTests {
    private typealias Fixture = PlaybackInteractionWindow

    private static let name = "Night Drive"
    private static let entries = ["Harbor Lights", "Second Floor", "Last Exit"]
    private static let id = FakePlaylistState.nightDriveId

    @Test("A click on a playlist opens its page")
    func clickingAPlaylistOpensItsPage() async throws {
        let playlists = FakePlaylistState.household()
        try await openList(playlists: playlists) { run, line in
            let row = try run.playlistRow(Self.name)
            try await run.checkPlaybackInteraction(
                .openPlaylist,
                on: line,
                perform: { try run.click(centerOf: row) },
                shows: { () throws in
                    for entry in Self.entries {
                        #expect(try run.lists(entry), "\(run.shownWords())")
                    }
                }
            )

            // Opened again after an entry left, the page shows no row from
            // before while its entries' read has not answered.
            try run.click(at: try run.middle(of: "Back to Playlists"))
            try await run.settled("the list to show") {
                try !run.lists(Self.entries[0])
            }
            try playlists.removeEntry("\(Self.id)-second-floor", from: Self.id)
            try await run.settled()
            try run.click(centerOf: try run.playlistRow(Self.name))
            try await Wait.untilTaken(window: run.window, fake: line)
            try await run.handOn(read: "PlaylistHeadSubscription")
            #expect(try !run.lists(Self.entries[1]), "\(run.shownWords())")
            try await run.settled("the entries to show") {
                try run.lists(Self.entries[0])
            }
            #expect(try !run.lists(Self.entries[1]), "\(run.shownWords())")
        }
    }

    @Test("Back to Playlists returns to the list")
    func backReturnsToTheList() async throws {
        try await openPage { run, line in
            let back = try run.middle(of: "Back to Playlists")
            try await run.checkPlaybackInteraction(
                .backToPlaylists,
                on: line,
                perform: { try run.click(at: back) },
                shows: { () throws in
                    #expect(try !run.lists(Self.entries[0]))
                    _ = try run.playlistRow(Self.name)
                }
            )
        }
    }

    @Test("New playlist… opens the sheet for a new one")
    func newPlaylistOpensTheSheet() async throws {
        try await openList { run, line in
            try await run.withKeyFocus {
                let new = try run.middle(of: "New playlist…")
                try await run.checkPlaybackInteraction(
                    .openNewPlaylist,
                    on: line,
                    perform: {
                        try run.click(at: new)
                        _ = try await run.openSheet()
                    },
                    shows: { () throws in
                        let sheet = try #require(run.window.attachedSheet)
                        let words = try run.layerWords(in: sheet)
                        #expect(
                            words.contains { $0.contains("Who sees it") },
                            "\(words)"
                        )
                    }
                )
            }
        }
    }

    @Test("Create makes the playlist and opens its page")
    func createOpensTheNewPlaylist() async throws {
        try await openList { run, line in
            try await run.withKeyFocus {
                try run.click(at: try run.middle(of: "New playlist…"))
                let sheet = try await run.openSheet()
                try await run.type("Morning", intoFieldOf: sheet, named: "Name")
                let create = try await run.layerControl(
                    named: "Create",
                    "Create"
                )
                try await run.checkPlaybackInteraction(
                    .createPlaylist,
                    on: line,
                    perform: {
                        try run.press(create)
                        try await run.settled("the sheet to close") {
                            run.window.attachedSheet == nil
                        }
                    },
                    shows: { () throws in
                        #expect(try run.lists("Morning"))
                        #expect(
                            run.calls("createPlaylistOfPicked")
                                == ["Morning, private, []"]
                        )
                    }
                )
            }
        }
    }

    @Test("Play on a playlist's page plays it from its first entry")
    func playPlaysThePlaylist() async throws {
        try await openPage { run, line in
            let play = try run.middle(of: "Play")
            try await run.checkPlaybackInteraction(
                .playPlaylist,
                on: line,
                call: RecordedCall("playPlaylist", "\(Self.id), none, false"),
                perform: { try run.click(at: play) },
                shows: {}
            )
        }
    }

    @Test("Shuffle in a playlist's options plays it shuffled")
    func shufflePlaysThePlaylistShuffled() async throws {
        try await openPage { run, line in
            try await run.withKeyFocus {
                let options = try run.middle(
                    of: "Playlist options",
                    as: .popUpButton
                )
                try await run.checkPlaybackInteraction(
                    .shufflePlaylist,
                    on: line,
                    call: RecordedCall(
                        "playPlaylist",
                        "\(Self.id), none, true"
                    ),
                    perform: {
                        try run.click(at: options)
                        try await run.chooseInMenu("Shuffle")
                    },
                    shows: {}
                )
            }
        }
    }
}

/// The changes to a playlist and its entries.
extension PlaylistInteractionTests {
    @Test("Save in Edit playlist renames the playlist on its page")
    func savingRenamesThePlaylist() async throws {
        try await openPage { run, line in
            try await run.withKeyFocus {
                let sheet = try await Self.openEditor(in: run)
                try await run.focusField(of: sheet, named: "Name")
                let editor = try #require(sheet.firstResponder as? NSTextView)
                editor.selectAll(nil)
                editor.insertText(
                    "Late Drive",
                    replacementRange: editor.selectedRange()
                )
                try await run.settled()
                let save = try await run.layerControl(named: "Save", "Save")
                try await run.checkPlaybackInteraction(
                    .savePlaylist,
                    on: line,
                    perform: {
                        try run.press(save)
                        try await run.settled("the sheet to close") {
                            run.window.attachedSheet == nil
                        }
                    },
                    shows: { () throws in
                        #expect(try run.lists("Late Drive"))
                        #expect(try !run.lists(Self.name))
                        #expect(
                            run.calls("editPlaylist")
                                == ["\(Self.id), Late Drive, private"]
                        )
                    }
                )
            }
        }
    }

    @Test("Delete playlist… asks, then deletes it and returns to the list")
    func deletingReturnsToTheList() async throws {
        try await openPage { run, line in
            try await run.withKeyFocus {
                let options = try run.middle(
                    of: "Playlist options",
                    as: .popUpButton
                )
                try await run.checkPlaybackInteraction(
                    .deletePlaylist,
                    on: line,
                    perform: {
                        line.hold(call: "deletePlaylist")
                        try run.click(at: options)
                        try await run.chooseInMenu("Delete playlist…")
                        try await run.pressInQuestion("Delete")
                        try await run.settled("core to receive the delete") {
                            run.questionPanel == nil
                                && run.calls("deletePlaylist") == [Self.id]
                        }
                        try #require(line.handOnHeld(call: "deletePlaylist"))
                        try await Wait.untilTaken(
                            window: run.window,
                            fake: line
                        )
                        // The page stays whole while the delete is
                        // unanswered, whichever of its reads answered.
                        for read in [
                            "PlaylistEntriesSubscription",
                            "PlaylistHeadSubscription",
                        ] {
                            try await run.handOn(read: read)
                            for words in [Self.name] + Self.entries {
                                #expect(
                                    try run.lists(words),
                                    "after \(read): \(run.shownWords())"
                                )
                            }
                        }
                        try await run.settled("the list to show") {
                            try run.element(
                                startingWith: "Shared Mix,",
                                as: .button
                            ) != nil
                        }
                    },
                    shows: { () throws in
                        #expect(
                            try run.element(
                                startingWith: "\(Self.name),",
                                as: .button
                            ) == nil
                        )
                        #expect(run.calls("deletePlaylist") == [Self.id])
                    }
                )
            }
        }
    }

    @Test("A playlist that leaves the library returns the pane to the list")
    func aPlaylistThatLeavesReturnsToTheList() async throws {
        let playlists = FakePlaylistState.household()
        try await openPage(playlists: playlists) { run, _ in
            playlists.remove(Self.id)
            try await run.settled("the list to show") {
                run.target.uiStore.openPlaylistId == nil
            }
            #expect(
                try run.element(startingWith: "\(Self.name),", as: .button)
                    == nil
            )
            _ = try run.playlistRow("Shared Mix")
            #expect(run.calls("deletePlaylist").isEmpty)
        }
    }

    @Test("A playlist that leaves returns to the list on its entries' answer")
    func aPlaylistThatLeavesReturnsToTheListOnItsEntriesAnswer() async throws {
        let playlists = FakePlaylistState.household()
        try await openPage(playlists: playlists) { run, _ in
            playlists.remove(Self.id)
            // The head's answer is still owed.
            try await run.handOn(read: "PlaylistEntriesSubscription")
            #expect(run.target.uiStore.openPlaylistId == nil)
            try await run.settled("the list to show") {
                try run.element(startingWith: "Shared Mix,", as: .button) != nil
            }
        }
    }

    @Test("A playlist that leaves the library closes its editor")
    func aPlaylistThatLeavesClosesItsEditor() async throws {
        try await openPage { run, _ in
            try await run.withKeyFocus {
                _ = try await Self.openEditor(in: run)
                try run.window.closeSheet {
                    run.target.uiStore.closePlaylist()
                }
                try await run.settled("the list to show, with no sheet") {
                    try run.window.attachedSheet == nil
                        && run.element(
                            startingWith: "\(Self.name),",
                            as: .button
                        ) != nil
                }
            }
        }
    }

    @Test("A playlist that leaves the library closes its Delete question")
    func aPlaylistThatLeavesClosesItsDeleteQuestion() async throws {
        try await openPage { run, _ in
            try await run.withKeyFocus {
                try run.click(
                    at: try run.middle(
                        of: "Playlist options",
                        as: .popUpButton
                    )
                )
                try await run.chooseInMenu("Delete playlist…")
                _ = try await run.openSheet()
                try run.window.closeSheet {
                    run.target.uiStore.closePlaylist()
                }
                try await run.settled("the list to show, with no question") {
                    try run.window.attachedSheet == nil
                        && run.element(
                            startingWith: "\(Self.name),",
                            as: .button
                        ) != nil
                }
                #expect(run.calls("deletePlaylist").isEmpty)
            }
        }
    }

    @Test("A failed edit after its playlist leaves shows in an alert")
    func aFailedEditAfterThePlaylistLeavesShowsAnAlert() async throws {
        let playlists = FakePlaylistState.household()
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        try await openPage(playlists: playlists) { run, line in
            // The harness's window takes the app's alert as the main window.
            run.window.identifier = ErrorAlertWindow.main.identifier
            try await run.withKeyFocus {
                _ = try await Self.openEditor(in: run)
                let save = try await run.layerControl(named: "Save", "Save")
                line.hold(call: "editPlaylist")
                try run.press(save)
                try await run.settled("core to receive the edit") {
                    !run.calls("editPlaylist").isEmpty
                }
                playlists.remove(Self.id)
                try await run.settled("the editor to close") {
                    run.window.attachedSheet == nil
                }
                playlists.refuse(.edit, with: refusal)
                #expect(line.handOnHeld(call: "editPlaylist"))
                try await run.settled("the alert to show") {
                    run.window.attachedSheet != nil
                }
                let alert = try #require(run.window.attachedSheet)
                let line = try #require(DisplayError(refusal)).line
                let words = try run.alertWords(in: alert)
                #expect(words.contains { $0.contains(line) }, "\(words)")
                try run.press(
                    try await run.layerControl(named: "OK", "the alert's OK")
                )
                try await run.settled("the alert to close") {
                    run.window.attachedSheet == nil
                }
            }
        }
    }

    @Test("A double-click on an entry plays the playlist from it")
    func doubleClickPlaysFromTheEntry() async throws {
        try await openPage { run, line in
            try await run.withKeyFocus {
                let row = try run.textFrame(Self.entries[1])
                try await run.checkPlaybackInteraction(
                    .playPlaylistEntry,
                    on: line,
                    call: RecordedCall(
                        "playPlaylist",
                        "\(Self.id), \(Self.id)-second-floor, false"
                    ),
                    perform: { try run.doubleClick(at: row.center) },
                    shows: {}
                )
            }
        }
    }

    @Test("Dragging the first entry below the last draws the new order once")
    func draggingAnEntryDrawsItsNewPlaceOnce() async throws {
        try await openPage { run, line in
            try await run.withKeyFocus {
                let first = try run.textFrame(Self.entries[0])
                let last = try run.textFrame(Self.entries[2])
                var drawn: [[String]] = []
                try await run.checkPlaybackInteraction(
                    .movePlaylistEntry,
                    on: line,
                    perform: {
                        try run.drag(
                            from: first.center,
                            to: CGPoint(x: first.center.x, y: last.maxY)
                        )
                        drawn = try await run.drawnAtEachStep(
                            after: "movePlaylistEntry"
                        ) {
                            try Self.entries.sorted {
                                try run.textFrame($0).minY
                                    < run.textFrame($1).minY
                            }
                        }
                    },
                    shows: { () throws in
                        #expect(
                            run.calls("movePlaylistEntry").count == 1,
                            "\(run.calls("movePlaylistEntry"))"
                        )
                        let moved =
                            Array(Self.entries[1...]) + [Self.entries[0]]
                        #expect(drawn.allSatisfy { $0 == moved }, "\(drawn)")
                    }
                )
            }
        }
    }

    @Test(
        "An entry dropped beside its own place marks none and writes nothing",
        arguments: [0.75, -0.75]
    )
    func droppingAnEntryBesideItsOwnPlaceWritesNothing(rows: CGFloat)
        async throws
    {
        try await openPage { run, line in
            try await run.withKeyFocus {
                let second = try run.textFrame(Self.entries[1]).center
                let height = try run.textFrame(Self.entries[2]).midY - second.y
                try await run.checkPlaybackInteraction(
                    .movePlaylistEntry,
                    on: line,
                    perform: {
                        // Three quarters of a row from its own row, the middle
                        // of the dragged copy is over the near half of the
                        // next row.
                        try await Self.drop(
                            run,
                            from: second,
                            by: rows * height
                        )
                    },
                    shows: { () throws in
                        #expect(
                            run.calls("movePlaylistEntry") == [],
                            "\(run.calls("movePlaylistEntry"))"
                        )
                        let tops = try Self.entries.map {
                            try run.textFrame($0).minY
                        }
                        #expect(tops == tops.sorted(), "\(tops)")
                    }
                )
            }
        }
    }

    /// Drags the row at `start` straight down by `distance`, up when it is
    /// negative, checks once the window has settled that no line marks a
    /// place, and lets go.
    private static func drop(
        _ run: GridWindow,
        from start: CGPoint,
        by distance: CGFloat
    ) async throws {
        func send(_ type: NSEvent.EventType, moved: CGFloat) throws {
            let point = CGPoint(x: start.x, y: start.y + moved)
            try HostedInput.sendPointer(
                type,
                at: run.inWindow(point),
                in: run.window
            )
        }
        try send(.leftMouseDown, moved: 0)
        try send(.leftMouseDragged, moved: distance / 2)
        try send(.leftMouseDragged, moved: distance)
        try await run.settled()
        // A line that marked a place would have run its body.
        #expect(
            run.recorder.viewWork.work(of: "MacQueueInsertLine") == nil,
            "a line marks a place, dragged by \(distance)"
        )
        try send(.leftMouseUp, moved: distance)
    }

    @Test("Remove from playlist takes the entry off the page")
    func removingTakesTheEntryOff() async throws {
        try await openPage { run, line in
            try await run.withKeyFocus {
                let row = try run.textFrame(Self.entries[1])
                try await run.checkPlaybackInteraction(
                    .removePlaylistEntry,
                    on: line,
                    perform: {
                        try run.rightClick(at: row.center)
                        try await run.chooseInMenu("Remove from playlist")
                        try await run.settled("the entry to go") {
                            try !run.lists(Self.entries[1])
                        }
                    },
                    shows: { () throws in
                        #expect(try run.lists(Self.entries[0]))
                        #expect(try run.lists(Self.entries[2]))
                        #expect(
                            run.calls("removePlaylistEntry")
                                == ["\(Self.id), \(Self.id)-second-floor"]
                        )
                    }
                )
            }
        }
    }

    /// Opens Edit playlist… on the open playlist's page, and returns its
    /// sheet.
    private static func openEditor(in run: GridWindow) async throws -> NSWindow
    {
        try run.click(
            at: try run.middle(of: "Playlist options", as: .popUpButton)
        )
        try await run.chooseInMenu("Edit playlist…")
        return try await run.openSheet()
    }

    /// The main window with the side pane on the list of the household's
    /// playlists.
    private func openList(
        playlists: FakePlaylistState = .household(),
        _ body: (GridWindow, OwedAnswers) async throws -> Void
    ) async throws {
        try await Fixture.openWithGrid(
            pane: .playlists,
            playlists: playlists
        ) { run, line in
            try await body(run, line)
        }
    }

    /// The same window with Night Drive's page open.
    private func openPage(
        playlists: FakePlaylistState = .household(),
        _ body: (GridWindow, OwedAnswers) async throws -> Void
    ) async throws {
        try await openList(playlists: playlists) { run, line in
            try await run.openPlaylistPage(Self.name)
            try await run.settled("the entries of \(Self.name)") {
                try run.lists(Self.entries[0])
            }
            try await body(run, line)
        }
    }
}
