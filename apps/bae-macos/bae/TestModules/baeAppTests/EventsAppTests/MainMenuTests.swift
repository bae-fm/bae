import AppKit
import BaeKit
import FakeCore
import MacComponents
import Testing

@testable import BaeKitViews
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The main menu's commands in the running app, pressed as the person's keys
/// are or chosen in the menu as a click chooses them.
@MainActor
@Suite("The main menu's commands", .serialized)
struct MainMenuTests {
    @Test("The Library shortcut keeps the focused main window")
    func libraryShortcutKeepsTheFocusedMainWindow() async throws {
        try await assertSectionShortcutKeepsTheFocusedMainWindow(
            .one,
            from: "import",
            to: "library"
        )
    }

    @Test("The Import shortcut keeps the focused main window")
    func importShortcutKeepsTheFocusedMainWindow() async throws {
        try await assertSectionShortcutKeepsTheFocusedMainWindow(
            .two,
            from: "library",
            to: "import"
        )
    }

    @Test("The Settings shortcut opens the Settings window")
    func settingsShortcutOpensTheSettingsWindow() async throws {
        try await GridWindow.openFake(.landscape) { run in
            let delegate = run.app.appDelegate()
            let settings = try CompanionWindow(
                modalWindows: run.app.modalWindows,
                size: CGSize(width: 690, height: 600)
            )
            delegate.settingsWindow = settings.controller
            defer { settings.window.close() }
            try await asApplicationDelegate(delegate) {
                try await run.withKeyFocus {
                    #expect(!settings.window.isVisible)
                    try await run.checkBudget(
                        .mainWindow(.openSettingsWithShortcut)
                    ) {
                        try run.key(.comma, modifiers: .command)
                    }
                    #expect(settings.window.isVisible)
                }
            }
        }
    }

    @Test("Storage Manager in the View menu opens its window")
    func storageManagerInTheViewMenuOpensItsWindow() async throws {
        try await GridWindow.openFake(.landscape) { run in
            let delegate = run.app.appDelegate()
            let storage = try CompanionWindow(
                modalWindows: run.app.modalWindows,
                size: CGSize(width: 1_100, height: 660)
            )
            delegate.storageManagerWindow = storage.controller
            defer { storage.window.close() }
            try await asApplicationDelegate(delegate) {
                try await run.withKeyFocus {
                    #expect(!storage.window.isVisible)
                    try await run.checkBudget(
                        .mainWindow(.openStorageManagerFromViewMenu)
                    ) {
                        try run.choose("Storage Manager", in: "View")
                    }
                    #expect(storage.window.isVisible)
                }
            }
        }
    }

    @Test("Reveal Library in Finder says so when Finder shows no folder")
    func aLibraryFolderThatDoesNotOpenFromTheFileMenuShowsWhy() async throws {
        try await Self.primaryWindow { run, _ in
            run.panels.finderError = .failed
            try await run.checkBudget(.mainWindow(.revealLibraryRefused)) {
                try run.choose("Reveal Library in Finder", in: "File")
                try await run.settled("the alert to open") {
                    run.window.attachedSheet != nil
                }
            }
            #expect(
                run.panels.opened
                    == [run.target.configStore.config.libraryPath]
            )
            try await run.closeAlert(
                saying: "Could not show the folder in Finder."
            )
        }
    }

    @Test("The Toggle Queue shortcut opens the queue, once for each press")
    func toggleQueueShortcutRunsOnce() async throws {
        try await GridWindow.openFake(.landscape) { run in
            run.app.handle.deliverQueueStatus(.fake())
            try await run.settled()
            try await run.withKeyFocus {
                try await run.checkBudget(
                    .queueAndPlaylists(.toggleQueueWithShortcut)
                ) {
                    try run.key(.s, modifiers: [.command, .shift])
                }
                let uiStore = run.target.uiStore
                #expect(uiStore.showSidePane)
                #expect(uiStore.sidePaneTab == .queue)
                #expect(try run.lists("Queue is empty"))
            }
        }
    }

    /// Start on the section `start`, press Command-`key`, and once `target`
    /// shows, the window that showed it is still the only main window, and
    /// the key window.
    private func assertSectionShortcutKeepsTheFocusedMainWindow(
        _ key: HostedInput.Key,
        from start: String,
        to target: String
    ) async throws {
        try await GridWindow.openFake(.landscape) { run in
            try await run.withKeyFocus {
                if start == "import" { try await run.showImport() }

                try run.key(key, modifiers: .command)

                // The library announces no event when it shows again, so the wait
                // is on the section the window's store names.
                let uiStore = run.target.uiStore
                try await Wait.until("the \(target) section to show") {
                    uiStore.activeSection
                        == (target == "import" ? .importing : .library)
                }
                let windows = NSApp.windows.filter {
                    $0.isVisible && $0.canBecomeMain
                }
                #expect(windows == [run.window])
                #expect(
                    run.window.isKeyWindow,
                    "\(MacMenuSession.KeyHolder.now), not the test's window \(run.window.windowNumber)"
                )
            }
        }
    }
}

// MARK: - The Playback menu

extension MainMenuTests {
    @Test("Next Track in the Playback menu skips ahead")
    func nextTrackInTheMenuSkipsAhead() async throws {
        try await Self.playing { run in
            try await run.checkInteraction(
                .playback(.nextTrack),
                on: run.app.line,
                call: RecordedCall("nextTrack"),
                answer: {
                    run.app.handle.deliverPlayback(
                        .fakePlaying(.fake(Self.following))
                    )
                }
            ) {
                try run.choose("Next Track", in: "Playback")
            }
            #expect(try run.isPlaying(Self.following.display.title))
        }
    }

    @Test("Previous Track in the Playback menu skips back")
    func previousTrackInTheMenuSkipsBack() async throws {
        try await Self.playing { run in
            try await run.checkInteraction(
                .playback(.previousTrack),
                on: run.app.line,
                call: RecordedCall("previousTrack"),
                answer: {
                    run.app.handle.deliverPlayback(
                        .fakePlaying(.fake(Self.preceding))
                    )
                }
            ) {
                try run.choose("Previous Track", in: "Playback")
            }
            #expect(try run.isPlaying(Self.preceding.display.title))
        }
    }

    @Test("Mute in the Playback menu mutes")
    func muteInTheMenuMutes() async throws {
        try await Self.playing { run in
            try await run.checkInteraction(
                .playback(.mutePlayback),
                on: run.app.line,
                call: RecordedCall("setMuted", "true"),
                answer: {
                    var muted = BridgePlaybackValues.fakePlaying(
                        .fake(Self.current)
                    )
                    muted.isMuted = true
                    run.app.handle.deliverPlayback(muted)
                }
            ) {
                try run.choose("Mute", in: "Playback")
            }
            #expect(try run.element(named: "Unmute", as: .button) != nil)
        }
    }

    @Test("Cycle Repeat Mode in the Playback menu sets the next mode")
    func cycleRepeatModeInTheMenuSetsTheNextMode() async throws {
        try await Self.playing { run in
            try await run.checkInteraction(
                .playback(.repeatContext),
                on: run.app.line,
                call: RecordedCall("setRepeatMode", "context"),
                answer: {
                    run.app.handle.deliverQueueStatus(
                        .fake(repeatMode: .context)
                    )
                }
            ) {
                try run.choose("Cycle Repeat Mode", in: "Playback")
            }
            try Self.expectRepeat("All", in: run)
        }
    }

    @Test("A mode in the Repeat submenu sets the repeat mode")
    func aRepeatModeInTheSubmenuSetsIt() async throws {
        try await Self.playing { run in
            try await run.checkInteraction(
                .playback(.repeatTrack),
                on: run.app.line,
                call: RecordedCall("setRepeatMode", "track"),
                answer: {
                    run.app.handle.deliverQueueStatus(
                        .fake(repeatMode: .track)
                    )
                }
            ) {
                try run.choose("One", in: "Playback", submenu: "Repeat")
            }
            try Self.expectRepeat("One", in: run)
        }
    }

    @Test("A repeat mode that core cannot save shows why")
    func aRepeatModeThatCannotBeSavedSaysSo() async throws {
        try await Self.playing { run in
            run.app.handle.fakePlayback.repeatModeWriteFailure.change {
                $0 = .Diagnostic(category: .databaseDamaged, detail: "x")
            }
            try await run.checkInteraction(
                .playback(.refuseRepeatModeFromPlaybackMenu),
                on: run.app.line,
                call: RecordedCall("setRepeatMode", "context")
            ) {
                try run.choose("Cycle Repeat Mode", in: "Playback")
                _ = try await run.openSheet()
            }
            try await run.closeAlert(
                saying: "Something went wrong reading your library."
            )
        }
    }

    @Test("A mute that core cannot save shows why")
    func aMuteThatCannotBeSavedSaysSo() async throws {
        try await Self.playing { run in
            run.app.handle.fakePlayback.muteWriteFailure.change {
                $0 = .Diagnostic(category: .databaseDamaged, detail: "x")
            }
            try await run.checkInteraction(
                .playback(.refuseMuteFromPlaybackMenu),
                on: run.app.line,
                call: RecordedCall("setMuted", "true")
            ) {
                try run.choose("Mute", in: "Playback")
                _ = try await run.openSheet()
            }
            try await run.closeAlert(
                saying: "Something went wrong reading your library."
            )
        }
    }

    @Test("Shuffle Library with nothing to play says so")
    func aShuffleWithNothingToPlaySaysSo() async throws {
        try await Self.playing { run in
            run.app.handle.fakePlayback.playOutcome.change {
                $0 = .nothingToPlay
            }
            try await run.checkInteraction(
                .playback(.shuffleNothingFromPlaybackMenu),
                on: run.app.line,
                call: RecordedCall("playLibraryShuffled")
            ) {
                try run.choose("Shuffle Library", in: "Playback")
                _ = try await run.openSheet()
            }
            try await run.closeAlert(saying: "There are no tracks to play.")
        }
    }

    @Test("Pause Between Sides and Discs, while on, turns the setting off")
    func pauseBetweenSidesInTheMenuClearsItsMark() async throws {
        let item = "Pause Between Sides and Discs"
        try await FakeApp.with(
            albums: [],
            config: .fake(pauseBetweenSides: true)
        ) { app in
            try await GridWindow.open(
                .landscape,
                on: app,
                minimumCardRows: 0
            ) { run in
                try await run.withKeyFocus {
                    #expect(try run.marked(item, in: "Playback"))
                    try await run.checkInteraction(
                        .playback(.pauseBetweenSidesFromPlaybackMenu),
                        on: app.line,
                        call: RecordedCall("setPauseBetweenSides", "false")
                    ) {
                        try run.choose(item, in: "Playback")
                    }
                    #expect(try !run.marked(item, in: "Playback"))
                }
            }
        }
    }

    @Test("Restore on Launch marks its item and saves the choice on this Mac")
    func restoreOnLaunchInTheMenuMarksAndSavesTheChoice() async throws {
        try await FakeApp.with(albums: []) { app in
            let delegate = app.appDelegate()
            try await GridWindow.open(
                .landscape,
                on: app,
                minimumCardRows: 0
            ) { run in
                try await asApplicationDelegate(delegate) {
                    try await run.withKeyFocus {
                        #expect(
                            try !run.marked("Restore on Launch", in: "Playback")
                        )
                        try await run.settled()
                        let calls = app.line.calls.all.count
                        try await run.checkBudget(
                            .playback(.restoreOnLaunchFromPlaybackMenu)
                        ) {
                            try run.choose("Restore on Launch", in: "Playback")
                        }
                        #expect(
                            try run.marked("Restore on Launch", in: "Playback")
                        )
                        #expect(
                            delegate.restorePreferences.restoresPlaybackOnLaunch
                        )
                        #expect(app.line.calls.all.count == calls)
                    }
                }
            }
        }
    }

    /// The track in the bar of `playing`, and those before and after it.
    private static let preceding =
        FakePlaybackState.entry("Slack Water").track
    private static let current = FakePlaybackState.entry("Low Tide").track
    private static let following = FakePlaybackState.entry("High Tide").track

    /// The main window with `current` in its playback bar, holding the key
    /// focus that the main menu's commands go by.
    private static func playing(
        _ body: (GridWindow) async throws -> Void
    ) async throws {
        try await GridWindow.openFake(.landscape) { run in
            run.app.handle.deliverQueueStatus(.fake())
            run.app.handle.deliverPlayback(.fakePlaying(.fake(current)))
            try await run.settled("the bar to show the track") {
                try run.isPlaying(current.display.title)
            }
            try await run.withKeyFocus { try await body(run) }
        }
    }

    /// Expects the bar's Repeat button to read `mode`.
    private static func expectRepeat(_ mode: String, in run: GridWindow)
        throws
    {
        guard case .text(let shown) = try run.control("Repeat").value else {
            Issue.record("Repeat has no displayed mode")
            return
        }
        #expect(shown == mode)
    }
}

// MARK: - The File menu

extension MainMenuTests {
    @Test("Sync Now in the File menu syncs")
    func syncNowInTheMenuSyncs() async throws {
        try await Self.primaryWindow { run, _ in
            try await run.checkInteraction(
                .mainWindow(.syncNowFromFileMenu),
                on: run.app.line,
                call: RecordedCall("triggerSync")
            ) {
                try run.choose("Sync Now", in: "File")
            }
        }
    }

    @Test("Copy Library ID in the File menu copies the open library's ID")
    func copyLibraryIdInTheMenuCopiesIt() async throws {
        // A pasteboard of the test's own, which leaves the person's clipboard
        // as it was.
        let pasteboard = NSPasteboard.withUniqueName()
        defer { pasteboard.releaseGlobally() }
        try await Self.primaryWindow(pasteboard: pasteboard) { run, _ in
            try await run.settled()
            let calls = run.app.line.calls.all.count
            try await run.checkBudget(.mainWindow(.copyLibraryIdFromFileMenu)) {
                try run.choose("Copy Library ID", in: "File")
            }
            #expect(pasteboard.string(forType: .string) == "library-1")
            #expect(run.app.line.calls.all.count == calls)
        }
    }

    @Test("Reveal Library in Finder opens the open library's folder")
    func openLibraryFolderOpensTheLibrarysFolder() async throws {
        try await Self.primaryWindow { run, delegate in
            let folder = try #require(delegate.appService).libraryPath
            try await run.checkBudget(
                .mainWindow(.openLibraryFolderFromFileMenu)
            ) {
                try run.choose("Reveal Library in Finder", in: "File")
            }
            #expect(run.panels.opened == [folder])
        }
    }

    /// The app's primary window over its delegate, which takes the File menu's
    /// commands for the open library, holding the key focus.
    private static func primaryWindow(
        pasteboard: NSPasteboard = .general,
        _ body: (GridWindow, AppDelegate) async throws -> Void
    ) async throws {
        try await FakeApp.with(albums: []) { app in
            let delegate = app.appDelegate(pasteboard: pasteboard)
            try await GridWindow.open(
                .landscape,
                hosting: .primaryWindow(delegate),
                on: app,
                minimumCardRows: 0
            ) { run in
                try await run.withKeyFocus { try await body(run, delegate) }
            }
        }
    }
}
