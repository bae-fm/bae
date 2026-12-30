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
                #expect(uiStore.newPlaylistSheet?.write.error == nil)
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

    @Test("A second Create while the first runs writes nothing")
    func aSecondCreateWhileTheFirstRunsWritesNothing() async throws {
        try await Fixture.openPlaylists { run, line in
            try await run.withKeyFocus {
                let sheet = try await Self.holdCreate(
                    "Evening",
                    on: line,
                    in: run
                )
                try await run.settled()
                try run.press(try Self.button("Create", in: sheet))
                try HostedInput.queuedPress(.return, in: sheet)
                try await run.settled()
                #expect(run.calls("createPlaylistOfPicked").count == 1)
                #expect(try !Self.button("Create", in: sheet).node.enabled)
                #expect(try Self.button("Cancel", in: sheet).node.enabled)
                #expect(line.handOnHeld(call: "createPlaylistOfPicked"))
                try await run.settled("the sheet to close") {
                    run.window.attachedSheet == nil
                }
                #expect(run.calls("createPlaylistOfPicked").count == 1)
            }
        }
    }

    @Test("Create comes back after a failure, and the next press clears it")
    func createComesBackAfterAFailureAndClearsTheError() async throws {
        let playlists = FakePlaylistState.household()
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        playlists.refuse(.create, with: refusal)
        try await Fixture.openPlaylists(playlists) { run, line in
            try await run.withKeyFocus {
                let sheet = try await Self.nameNewPlaylist("Evening", in: run)
                let reason = try #require(DisplayError(refusal)).line
                let saysWhy: @MainActor @Sendable () throws -> Bool = {
                    try run.layerWords(in: sheet)
                        .contains { $0.contains(reason) }
                }
                try run.press(
                    try await run.layerControl(named: "Create", "Create")
                )
                try await run.settled("the sheet to say why", saysWhy)
                #expect(try Self.button("Create", in: sheet).node.enabled)

                line.hold(call: "createPlaylistOfPicked")
                try run.press(try Self.button("Create", in: sheet))
                try await run.settled("core to receive the second create") {
                    run.calls("createPlaylistOfPicked").count == 2
                }
                try await run.settled("the sheet to drop the error") {
                    try !saysWhy()
                }
                #expect(try !Self.button("Create", in: sheet).node.enabled)
                #expect(line.handOnHeld(call: "createPlaylistOfPicked"))
                try await run.settled("the sheet to say why again", saysWhy)
                #expect(try Self.button("Create", in: sheet).node.enabled)
            }
        }
    }

    @Test("A second Save while the first runs writes nothing")
    func aSecondSaveWhileTheFirstRunsWritesNothing() async throws {
        try await Fixture.openPlaylistPage { run, line in
            try await run.withKeyFocus {
                let sheet = try await Self.openEditor(in: run)
                try await Self.holdSave(on: line, in: run)
                try await run.settled()
                try run.press(try Self.button("Save", in: sheet))
                try HostedInput.queuedPress(.return, in: sheet)
                try await run.settled()
                #expect(run.calls("editPlaylist").count == 1)
                #expect(try !Self.button("Save", in: sheet).node.enabled)
                #expect(try Self.button("Cancel", in: sheet).node.enabled)
                #expect(line.handOnHeld(call: "editPlaylist"))
                try await run.settled("the sheet to close") {
                    run.window.attachedSheet == nil
                }
                #expect(run.calls("editPlaylist").count == 1)
            }
        }
    }

    @Test("Save comes back after a failure, and the next press clears it")
    func saveComesBackAfterAFailureAndClearsTheError() async throws {
        let playlists = FakePlaylistState.household()
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        playlists.refuse(.edit, with: refusal)
        try await Fixture.openPlaylistPage(of: playlists) { run, line in
            try await run.withKeyFocus {
                let sheet = try await Self.openEditor(in: run)
                let reason = try #require(DisplayError(refusal)).line
                let saysWhy: @MainActor @Sendable () throws -> Bool = {
                    try run.layerWords(in: sheet)
                        .contains { $0.contains(reason) }
                }
                try run.press(
                    try await run.layerControl(named: "Save", "Save")
                )
                try await run.settled("the sheet to say why", saysWhy)
                #expect(try Self.button("Save", in: sheet).node.enabled)

                line.hold(call: "editPlaylist")
                try run.press(try Self.button("Save", in: sheet))
                try await run.settled("core to receive the second edit") {
                    run.calls("editPlaylist").count == 2
                }
                try await run.settled("the sheet to drop the error") {
                    try !saysWhy()
                }
                #expect(try !Self.button("Save", in: sheet).node.enabled)
                #expect(line.handOnHeld(call: "editPlaylist"))
                try await run.settled("the sheet to say why again", saysWhy)
                #expect(try Self.button("Save", in: sheet).node.enabled)
            }
        }
    }

    /// The button of `sheet` named `name`, whether it is on or off.
    private static func button(_ name: String, in sheet: NSWindow) throws
        -> LayerControl
    {
        let node = try #require(
            try AccessibilityTree.layerNodes(in: sheet)
                .first {
                    $0.role == GridWindow.Role.button.rawValue
                        && $0.names.contains(name)
                }
        )
        return LayerControl(window: sheet, node: node)
    }

    /// Opens New playlist… over the list, types `name` in its field, and
    /// returns the sheet.
    static func nameNewPlaylist(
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
    static func holdCreate(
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
    static func holdSave(on line: OwedAnswers, in run: GridWindow)
        async throws
    {
        let save = try await run.layerControl(named: "Save", "Save")
        line.hold(call: "editPlaylist")
        try run.press(save)
        try await run.settled("core to receive the edit") {
            !run.calls("editPlaylist").isEmpty
        }
    }

    /// Opens Edit playlist… on the open playlist's page, and returns its
    /// sheet.
    static func openEditor(in run: GridWindow) async throws -> NSWindow {
        try run.click(
            at: try run.middle(of: "Playlist options", as: .popUpButton)
        )
        try await run.chooseInMenu("Edit playlist…")
        return try await run.openSheet()
    }
}
