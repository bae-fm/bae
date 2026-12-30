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
@testable import baePlaybackTestSupport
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
    /// The view of one entry's row, as the view work counter names it.
    private static let entryRow = "PlaylistEntryRow"

    @Test("A click on a playlist opens its page")
    func clickingAPlaylistOpensItsPage() async throws {
        let playlists = FakePlaylistState.household()
        try await Fixture.openPlaylists(playlists) { run, line in
            let row = try run.playlistRow(Self.name)
            try await run.checkPlaybackInteraction(
                .queueAndPlaylists(.openPlaylist),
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

    @Test("A header read that fails says so and shows no track")
    func aHeaderReadThatFailsSaysSoAndShowsNoTrack() async throws {
        let playlists = FakePlaylistState.household()
        let busy = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "Test failure"
        )
        let failure = "Could not read your library"
        try await Fixture.openPlaylistPage(of: playlists) { run, _ in
            playlists.fail(.head, of: Self.id, with: busy)
            try await run.settled("the failure to show") {
                try run.lists(failure)
            }
            #expect(try !run.lists(Self.name), "\(run.shownWords())")
            for entry in Self.entries {
                #expect(try !run.lists(entry), "\(run.shownWords())")
            }

            // With both reads failed, the page says so once.
            playlists.fail(.entries, of: Self.id, with: busy)
            try await run.settled()
            #expect(try run.texts().filter { $0.text == failure }.count == 1)

            // A later answer of the reads shows the page again.
            try playlists.rename(Self.id, to: "Night Walk")
            try await run.settled("the page to show again") {
                try run.lists("Night Walk")
            }
            for entry in Self.entries {
                #expect(try run.lists(entry), "\(run.shownWords())")
            }
            #expect(try !run.lists(failure), "\(run.shownWords())")
        }
    }

    @Test("A list read that fails says so and lists no playlist")
    func aListReadThatFailsSaysSoAndListsNoPlaylist() async throws {
        let playlists = FakePlaylistState.household()
        let busy = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "Test failure"
        )
        let failure = "Could not read your library"
        // A row is a button whose label starts with its playlist's name.
        let names = playlists.playlists.map { "\($0.name)," }
        try await Fixture.openPlaylists(playlists) { run, _ in
            _ = try run.playlistRow(Self.name)
            playlists.fail(.rows, with: busy)
            try await run.settled("the failure to show") {
                try run.lists(failure)
            }
            for name in names {
                #expect(
                    try run.element(startingWith: name, as: .button) == nil,
                    "\(run.buttonNames())"
                )
            }

            // A later answer of the read shows the list again.
            try playlists.rename(Self.id, to: "Night Walk")
            try await run.settled("the list to show again") {
                try run.element(startingWith: "Night Walk,", as: .button) != nil
            }
            #expect(try !run.lists(failure), "\(run.shownWords())")

            // The list also needs to know whether it is empty.
            playlists.fail(.empty, with: busy)
            try await run.settled("the failure to show") {
                try run.lists(failure)
            }
            #expect(
                try run.element(startingWith: "Night Walk,", as: .button)
                    == nil,
                "\(run.buttonNames())"
            )

            // A write reruns the failed read, which answers again though the
            // list is no emptier than before.
            try playlists.rename(Self.id, to: "Day Walk")
            try await run.settled("the list to show after its emptiness") {
                try run.element(startingWith: "Day Walk,", as: .button) != nil
            }
            #expect(try !run.lists(failure), "\(run.shownWords())")
        }
    }

    @Test("Back to Playlists returns to the list")
    func backReturnsToTheList() async throws {
        try await Fixture.openPlaylistPage { run, line in
            let back = try run.middle(of: "Back to Playlists")
            try await run.checkPlaybackInteraction(
                .queueAndPlaylists(.backToPlaylists),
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
        try await Fixture.openPlaylists { run, line in
            try await run.withKeyFocus {
                let new = try run.middle(of: "New playlist…")
                try await run.checkPlaybackInteraction(
                    .queueAndPlaylists(.openNewPlaylist),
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
        try await Fixture.openPlaylists { run, line in
            try await run.withKeyFocus {
                _ = try await Self.nameNewPlaylist("Morning", in: run)
                let create = try await run.layerControl(
                    named: "Create",
                    "Create"
                )
                try await run.checkPlaybackInteraction(
                    .queueAndPlaylists(.createPlaylist),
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
        try await Fixture.openPlaylistPage { run, line in
            let play = try run.middle(of: "Play")
            try await run.checkPlaybackInteraction(
                .queueAndPlaylists(.playPlaylist),
                on: line,
                call: RecordedCall("playPlaylist", "\(Self.id), none, false"),
                perform: { try run.click(at: play) },
                shows: {}
            )
        }
    }

    @Test("Shuffle in a playlist's options plays it shuffled")
    func shufflePlaysThePlaylistShuffled() async throws {
        try await Fixture.openPlaylistPage { run, line in
            try await run.withKeyFocus {
                let options = try run.middle(
                    of: "Playlist options",
                    as: .popUpButton
                )
                try await run.checkPlaybackInteraction(
                    .queueAndPlaylists(.shufflePlaylist),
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
        try await Fixture.openPlaylistPage { run, line in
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
                    .queueAndPlaylists(.savePlaylist),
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
        try await Fixture.openPlaylistPage { run, line in
            try await run.withKeyFocus {
                let options = try run.middle(
                    of: "Playlist options",
                    as: .popUpButton
                )
                try await run.checkPlaybackInteraction(
                    .queueAndPlaylists(.deletePlaylist),
                    on: line,
                    perform: {
                        try await Self.holdDelete(
                            from: options,
                            on: line,
                            in: run
                        )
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
                    },
                    shows: { () throws in
                        #expect(
                            try run.element(
                                startingWith: "Shared Mix,",
                                as: .button
                            ) != nil
                        )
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
        try await Fixture.openPlaylistPage(of: playlists) { run, _ in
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
        try await Fixture.openPlaylistPage(of: playlists) { run, _ in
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
        try await Fixture.openPlaylistPage { run, _ in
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
        try await Fixture.openPlaylistPage { run, _ in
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
        try await Fixture.openPlaylistPage(of: playlists) { run, line in
            // The harness's window takes the app's alert as the main window.
            run.window.identifier = ErrorAlertWindow.main.identifier
            try await run.withKeyFocus {
                _ = try await Self.openEditor(in: run)
                try await Self.holdSave(on: line, in: run)
                playlists.remove(Self.id)
                try await run.settled("the editor to close") {
                    run.window.attachedSheet == nil
                }
                playlists.refuse(.edit, with: refusal)
                #expect(line.handOnHeld(call: "editPlaylist"))
                try await run.settled("the alert to show") {
                    run.window.attachedSheet != nil
                }
                try await run.closeAlert(
                    saying: try #require(DisplayError(refusal)).line
                )
            }
        }
    }

    @Test("A double-click on an entry plays the playlist from it")
    func doubleClickPlaysFromTheEntry() async throws {
        try await Fixture.openPlaylistPage { run, line in
            try await run.withKeyFocus {
                let row = try run.textFrame(Self.entries[1])
                try await run.checkPlaybackInteraction(
                    .queueAndPlaylists(.playPlaylistEntry),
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
        try await Fixture.openPlaylistPage { run, line in
            try await run.withKeyFocus {
                let first = try run.textFrame(Self.entries[0])
                let last = try run.textFrame(Self.entries[2])
                var drawn: [[String]] = []
                try await run.checkPlaybackInteraction(
                    .queueAndPlaylists(.movePlaylistEntry),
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
        try await Fixture.openPlaylistPage { run, line in
            try await run.withKeyFocus {
                let second = try run.textFrame(Self.entries[1]).center
                let height = try run.textFrame(Self.entries[2]).midY - second.y
                try await run.checkPlaybackInteraction(
                    .queueAndPlaylists(.movePlaylistEntry),
                    on: line,
                    perform: {
                        // Three quarters of a row from its own row, the middle
                        // of the dragged copy is over the near half of the
                        // next row.
                        let end = CGPoint(
                            x: second.x,
                            y: second.y + rows * height
                        )
                        try run.dragAndHold(from: second, to: end)
                        try await run.settled()
                        // A line that marked a place would have run its body.
                        #expect(
                            run.recorder.viewWork.work(
                                of: "MacQueueInsertLine"
                            ) == nil,
                            "a line marks a place, dragged \(rows) rows"
                        )
                        try run.release(at: end)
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

    @Test("Remove from playlist takes the entry off the page")
    func removingTakesTheEntryOff() async throws {
        try await Fixture.openPlaylistPage { run, line in
            try await run.withKeyFocus {
                let row = try run.textFrame(Self.entries[1])
                try await run.checkPlaybackInteraction(
                    .queueAndPlaylists(.removePlaylistEntry),
                    on: line,
                    perform: {
                        try run.rightClick(at: row.center)
                        try await run.chooseInMenu("Remove from playlist")
                    },
                    shows: { () throws in
                        #expect(try run.lists(Self.entries[0]))
                        #expect(try !run.lists(Self.entries[1]))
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

    /// Opens New playlist… over the list, types `name` in its field, and
    /// returns the sheet.
    private static func nameNewPlaylist(
        _ name: String,
        in run: GridWindow
    ) async throws -> NSWindow {
        try run.click(at: try run.middle(of: "New playlist…"))
        let sheet = try await run.openSheet()
        try await run.type(name, intoFieldOf: sheet, named: "Name")
        return sheet
    }

    /// Presses Create on a new playlist named `name` and returns its sheet,
    /// with core's answer held.
    private static func holdCreate(
        _ name: String,
        on line: OwedAnswers,
        in run: GridWindow
    ) async throws -> NSWindow {
        let sheet = try await nameNewPlaylist(name, in: run)
        let create = try await run.layerControl(named: "Create", "Create")
        line.hold(call: "createPlaylistOfPicked")
        try run.press(create)
        try await run.settled("core to receive the create") {
            !run.calls("createPlaylistOfPicked").isEmpty
        }
        return sheet
    }

    /// Presses Save in the open Edit playlist sheet, with core's answer held.
    private static func holdSave(on line: OwedAnswers, in run: GridWindow)
        async throws
    {
        let save = try await run.layerControl(named: "Save", "Save")
        line.hold(call: "editPlaylist")
        try run.press(save)
        try await run.settled("core to receive the edit") {
            !run.calls("editPlaylist").isEmpty
        }
    }

    /// Deletes the open playlist from the options menu at `options`, with
    /// core's answer held.
    private static func holdDelete(
        from options: CGPoint,
        on line: OwedAnswers,
        in run: GridWindow
    ) async throws {
        line.hold(call: "deletePlaylist")
        try run.click(at: options)
        try await run.chooseInMenu("Delete playlist…")
        try await run.pressInQuestion("Delete")
        try await run.settled("core to receive the delete") {
            run.questionPanel == nil
                && run.calls("deletePlaylist") == [Self.id]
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
}

/// The sheets while their writes run, and after a write that fails.
extension PlaylistInteractionTests {
    @Test("Return with a blank name makes no playlist")
    func aBlankNameCreatesNothing() async throws {
        try await Fixture.openPlaylists { run, _ in
            try await run.withKeyFocus {
                let sheet = try await Self.nameNewPlaylist("  ", in: run)
                try HostedInput.queuedPress(.return, in: sheet)
                try await run.settled()
                #expect(run.calls("createPlaylistOfPicked") == [])
                #expect(run.window.attachedSheet === sheet)
            }
        }
    }

    @Test("A playlist that core makes after Cancel does not open")
    func aCancelledCreateDoesNotOpenThePlaylist() async throws {
        let playlists = FakePlaylistState.household()
        try await Fixture.openPlaylists(playlists) { run, line in
            try await run.withKeyFocus {
                let sheet = try await Self.holdCreate(
                    "Evening",
                    on: line,
                    in: run
                )
                let cancel = try run.listedControl(named: "Cancel", in: sheet)
                // Core takes the create, and the person presses Cancel before
                // the app has its answer: core makes the playlist all the
                // same.
                try #require(
                    line.handOnHeld(call: "createPlaylistOfPicked")
                )
                try run.press(cancel)
                try await run.settled("the sheet to close") {
                    run.window.attachedSheet == nil
                }
                #expect(run.target.uiStore.openPlaylistId == nil)
                #expect(playlists.playlists.map(\.name).contains("Evening"))
                _ = try run.playlistRow("Evening")
            }
        }
    }

    @Test("Escape closes the New playlist sheet while its create runs")
    func escapeClosesTheSheetWhileCreateRuns() async throws {
        try await Fixture.openPlaylists { run, line in
            try await run.withKeyFocus {
                let sheet = try await Self.holdCreate(
                    "Evening",
                    on: line,
                    in: run
                )
                try HostedInput.queuedPress(.escape, in: sheet)
                try await run.settled("the sheet to close") {
                    run.window.attachedSheet == nil
                }
                #expect(run.calls("createPlaylistOfPicked").count == 1)
                // A create that still runs returns, and opens nothing.
                line.handOnHeld(call: "createPlaylistOfPicked")
                try await run.settled()
                #expect(run.target.uiStore.openPlaylistId == nil)
            }
        }
    }

    @Test("A create that fails leaves the sheet open with the reason")
    func aFailedCreateStaysInTheSheet() async throws {
        let playlists = FakePlaylistState.household()
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        playlists.refuse(.create, with: refusal)
        try await Fixture.openPlaylists(playlists) { run, _ in
            try await run.withKeyFocus {
                let sheet = try await Self.nameNewPlaylist("Evening", in: run)
                let create = try await run.layerControl(
                    named: "Create",
                    "Create"
                )
                try run.press(create)
                let reason = try #require(DisplayError(refusal)).line
                try await run.settled("the sheet to say why") {
                    try run.layerWords(in: sheet)
                        .contains { $0.contains(reason) }
                }
                #expect(run.window.attachedSheet === sheet)
                #expect(run.target.uiStore.openPlaylistId == nil)
            }
        }
    }

    @Test("A create that fails after Cancel says why in an alert, not a sheet")
    func aFailedCreateAfterCancelShowsAnAlert() async throws {
        let playlists = FakePlaylistState.household()
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        playlists.refuse(.create, with: refusal)
        try await Fixture.openPlaylists(playlists) { run, line in
            // The harness's window takes the app's alert as the main window.
            run.window.identifier = ErrorAlertWindow.main.identifier
            try await run.withKeyFocus {
                let sheet = try await Self.holdCreate(
                    "Evening",
                    on: line,
                    in: run
                )
                let cancel = try run.listedControl(named: "Cancel", in: sheet)
                let uiStore = run.target.uiStore
                let picked = try #require(uiStore.newPlaylistSheet).picked
                // Core refuses the create. Before the app has that answer,
                // the person presses Cancel and another New playlist sheet
                // opens.
                try #require(
                    line.handOnHeld(call: "createPlaylistOfPicked")
                )
                try run.press(cancel)
                uiStore.presentNewPlaylist(.init(picked: picked))
                try await run.settled("the app to take the refusal") {
                    uiStore.lastError != nil
                }
                #expect(uiStore.lastError == DisplayError(refusal))
                #expect(uiStore.newPlaylistSheet != nil)
                #expect(uiStore.newPlaylistSheet?.error == nil)
                uiStore.newPlaylistSheet = nil
                try await run.settled("the alert to show") {
                    run.questionPanel.map {
                        (try? run.button("OK", of: $0)) != nil
                    } ?? false
                }
                try await run.closeAlert(
                    saying: try #require(DisplayError(refusal)).line
                )
            }
        }
    }

    @Test("Escape closes the Edit playlist sheet while its save runs")
    func escapeClosesTheSheetAMenuOpenedWhileSaveRuns() async throws {
        try await Fixture.openPlaylistPage { run, line in
            try await run.withKeyFocus {
                let sheet = try await Self.openEditor(in: run)
                try await Self.holdSave(on: line, in: run)
                try HostedInput.queuedPress(.escape, in: sheet)
                try await run.settled("the sheet to close") {
                    run.window.attachedSheet == nil
                }
                #expect(run.calls("editPlaylist").count == 1)
                #expect(try run.lists(Self.entries[0]))
                #expect(line.handOnHeld(call: "editPlaylist"))
                try await run.settled()
            }
        }
    }
}

/// The page while its playlist's delete runs.
extension PlaylistInteractionTests {
    @Test("A failed delete shows what the reads answered meanwhile")
    func aFailedDeleteShowsWhatTheReadsAnsweredMeanwhile() async throws {
        let playlists = FakePlaylistState.household()
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        playlists.refuse(.delete, with: refusal)
        try await Fixture.openPlaylistPage(of: playlists) { run, line in
            // The harness's window takes the app's alert as the main window.
            run.window.identifier = ErrorAlertWindow.main.identifier
            try await run.withKeyFocus {
                let options = try run.middle(
                    of: "Playlist options",
                    as: .popUpButton
                )
                try await Self.holdDelete(from: options, on: line, in: run)
                // Another device takes an entry off while the delete runs.
                try playlists.removeEntry(
                    "\(Self.id)-second-floor",
                    from: Self.id
                )
                try await run.handOn(read: "PlaylistEntriesSubscription")
                #expect(try run.lists(Self.entries[1]), "\(run.shownWords())")
                try #require(line.handOnHeld(call: "deletePlaylist"))
                try await run.settled("the alert to show") {
                    run.window.attachedSheet != nil
                }
                try await run.closeAlert(
                    saying: try #require(DisplayError(refusal)).line
                )
                #expect(try !run.lists(Self.entries[1]))
                #expect(try run.lists(Self.entries[0]))
                #expect(try run.lists(Self.entries[2]))
            }
        }
    }

    @Test("A playlist opened again while its delete runs shows its page")
    func aPlaylistOpenedAgainWhileItsDeleteRunsShowsItsPage() async throws {
        try await Fixture.openPlaylistPage { run, line in
            try await run.withKeyFocus {
                let options = try run.middle(
                    of: "Playlist options",
                    as: .popUpButton
                )
                try await Self.holdDelete(from: options, on: line, in: run)
                try run.click(at: try run.middle(of: "Back to Playlists"))
                try await run.settled("the list to show") {
                    try !run.lists(Self.entries[0])
                }
                try run.click(centerOf: try run.playlistRow(Self.name))
                try await run.settled("the page to show again") {
                    try run.lists(Self.entries[0])
                }
                for words in [Self.name] + Self.entries {
                    #expect(try run.lists(words), "\(run.shownWords())")
                }
                try #require(line.handOnHeld(call: "deletePlaylist"))
                try await run.settled("the list to show") {
                    try run.element(startingWith: "Shared Mix,", as: .button)
                        != nil
                }
                #expect(run.target.uiStore.openPlaylistId == nil)
                #expect(
                    try run.element(
                        startingWith: "\(Self.name),",
                        as: .button
                    ) == nil
                )
            }
        }
    }
}

/// What the list and a page show of a person and of another's playlist, and
/// what a change made elsewhere redraws.
extension PlaylistInteractionTests {
    @Test("With no profile, New playlist… opens nothing")
    func aPersonWithoutAProfileMakesNoPlaylist() async throws {
        try await Fixture.openPlaylists(
            FakePlaylistState(canCreate: false)
        ) { run, _ in
            #expect(
                try run.lists("Playlists appear once you have a profile."),
                "\(run.shownWords())"
            )
            // The + is off, so it is no control to press: the click lands on
            // it as the person's would.
            let new = try #require(
                try run.element(named: "New playlist…", as: .button)
            )
            try run.click(centerOf: new)
            try await run.settled()
            #expect(run.target.uiStore.newPlaylistSheet == nil)
            #expect(run.window.attachedSheet == nil)
        }
    }

    @Test("A screen reader reads each playlist in the list as one button")
    func aScreenReaderHearsEachPlaylistAsOneButton() async throws {
        try await Fixture.openPlaylists { run, _ in
            let names = ["Night Drive", "Playlist To Edit", "Shared Mix"]
            let buttons = try run.elements(of: .button)
                .compactMap { button in
                    run.names(button)
                        .first { name in names.contains { name.hasPrefix($0) } }
                }
            #expect(
                buttons == [
                    "Night Drive, 3 tracks · Only me",
                    "Playlist To Edit, 0 tracks · Only me",
                    "Shared Mix, 1 track · Everyone",
                ]
            )
            // No name is read a second time, apart from its button.
            for name in names {
                #expect(try !run.lists(name), "\(run.shownWords())")
            }
        }
    }

    @Test("Another person's playlist offers neither Edit nor Delete")
    func anotherPersonsPlaylistIsNotEditedOrDeleted() async throws {
        try await Fixture.openPlaylists { run, _ in
            try await run.openPlaylistPage("Shared Mix")
            try await run.withKeyFocus {
                try run.click(
                    at: try run.middle(
                        of: "Playlist options",
                        as: .popUpButton
                    )
                )
                try await run.settled("the menu to open") {
                    OpenMenu.line("Shuffle") != nil
                }
                #expect(OpenMenu.titles() == ["Shuffle"])
                try run.key(.escape)
                try await run.settled("the menu to close") {
                    OpenMenu.lines() == nil
                }
            }
        }
    }

    @Test("A new name of the playlist runs no body of its rows")
    func aRenameMadeElsewhereRedrawsNoEntry() async throws {
        let playlists = FakePlaylistState.household()
        try await Fixture.openPlaylistPage(of: playlists) { run, _ in
            let before = try run.viewWork.bodies(of: Self.entryRow)
            try playlists.rename(Self.id, to: "Late Drive")
            try await run.settled("the new name to show") {
                try run.lists("Late Drive")
            }
            #expect(try run.viewWork.bodies(of: Self.entryRow) == before)
        }
    }

    @Test("A rating made elsewhere runs the body of its row alone")
    func aRatingMadeElsewhereRedrawsItsRowAlone() async throws {
        let playlists = FakePlaylistState.household()
        try await Fixture.openPlaylistPage(of: playlists) { run, _ in
            let before = try run.viewWork.bodies(of: Self.entryRow)
            playlists.rated(
                trackId: "second-floor",
                .heart(hearted: true)
            )
            try await run.settled()
            #expect(
                try run.viewWork.bodies(of: Self.entryRow) - before == 1
            )
        }
    }
}
