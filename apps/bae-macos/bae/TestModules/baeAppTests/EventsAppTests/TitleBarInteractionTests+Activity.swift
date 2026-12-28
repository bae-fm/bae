import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import BaeKitViews
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The Activity panel: its problems, its transfer lines and what each of them
/// does.
extension TitleBarInteractionTests {
    @Test("Dismiss takes a problem off Activity until it returns")
    func aDismissedProblemStaysAwayUntilItReturns() async throws {
        try await Self.open { app, run in
            try await Self.deliverSync(held: true, failing: true, to: app, run)
            try await run.withKeyFocus {
                try await Self.openActivity(run)
                let dismiss = try await run.layerControl(
                    named: "Dismiss",
                    "the problem's Dismiss"
                )
                try await run.checkBudget(.activity(.dismissProblem)) {
                    try run.press(dismiss)
                }
                #expect(
                    try Self.panelWords(run)
                        .contains("Everything is up to date.")
                )
                #expect(try !Self.panelWords(run).contains("Dismiss"))

                // Another value of the same failure lists nothing again.
                try await Self.deliverSync(failing: true, to: app, run)
                #expect(try run.element(named: "Activity", as: .button) == nil)
                #expect(run.popover == nil)

                try await Self.deliverSync(to: app, run)
                try await Self.deliverSync(failing: true, to: app, run)
                try await Self.openActivity(run)
                #expect(try Self.panelWords(run).contains("Dismiss"))
            }
        }
    }

    @Test("A line's button pauses uploads, and resumes them once paused")
    func aPauseSendsTheOppositeOfWhatTheLineShows() async throws {
        try await Self.open { app, run in
            try await Self.startMovingBytes(on: app, run)
            app.handle.deliverUploadingLine(Self.uploads(paused: false))
            try await run.withKeyFocus {
                try await Self.openActivity(run)
                try await Self.pressLineButton(
                    "Pause",
                    calling: RecordedCall("setSyncPaused", "true"),
                    on: app,
                    run
                )

                app.handle.deliverUploadingLine(Self.uploads(paused: true))
                try await run.settled("the line to say Paused") {
                    try Self.panelWords(run).contains("Paused")
                }
                try await Self.pressLineButton(
                    "Resume",
                    calling: RecordedCall("setSyncPaused", "false"),
                    on: app,
                    run
                )
            }
        }
    }

    @Test("The Pinning and Moving lines' buttons pause and resume downloads")
    func aPinOrMoveLinePausesDownloads() async throws {
        try await Self.open { app, run in
            try await Self.startMovingBytes(on: app, run)
            app.handle.deliverPinningLine(Self.downloads(paused: false))
            try await run.withKeyFocus {
                try await Self.openActivity(run)
                try await Self.pressLineButton(
                    "Pause",
                    calling: RecordedCall("setDownloadsPaused", "true"),
                    on: app,
                    run
                )

                app.handle.deliverPinningLine(nil)
                app.handle.deliverMovingToThisDeviceLine(
                    Self.downloads(paused: true)
                )
                try await run.settled("the Moving line to say Paused") {
                    let words = try Self.panelWords(run)
                    return words.contains("Moving to This Mac")
                        && words.contains("Paused")
                        && !words.contains("Pinning")
                }
                try await Self.pressLineButton(
                    "Resume",
                    calling: RecordedCall("setDownloadsPaused", "false"),
                    on: app,
                    run
                )
            }
        }
    }

    @Test("A screen reader reads problems, then lines, then Storage Manager")
    func aScreenReaderReadsThePanelInOrder() async throws {
        try await Self.openAfterFailedOpen { app, run in
            try await Self.deliverSync(failing: true, to: app, run)
            app.handle.deliverUploadingLine(Self.uploads(paused: false))
            try await run.settled()
            try await run.withKeyFocus {
                try await run.checkBudget(.activity(.openWithProblems)) {
                    try run.click(at: run.middle(of: "Activity", as: .button))
                }
                _ = try await run.layerElement("Uploading")
                let panel = try #require(run.popover)
                let roles: Set = [
                    HarnessWindow.Role.button.rawValue,
                    NSAccessibility.Role.progressIndicator.rawValue,
                ]
                let controls = try AccessibilityTree.layerNodes(in: panel)
                    .filter { roles.contains($0.role) }
                    .flatMap { $0.names }

                #expect(
                    controls == [
                        "Could not open", "Dismiss",
                        "Something went wrong.", "Dismiss",
                        "Open sync settings", "Pause", "Uploading",
                        "Open storage manager",
                    ]
                )
            }
        }
    }

    @Test("A step of the uploads moves one bar and draws no button again")
    func aStepOfABarRendersItsLeafAlone() async throws {
        try await Self.open { app, run in
            try await Self.startMovingBytes(on: app, run)
            app.handle.deliverUploadingLine(Self.uploads(paused: false))
            app.handle.deliverPinningLine(Self.downloads(paused: false))
            try await run.withKeyFocus {
                try await Self.openActivity(run)
                #expect(try Self.barShares(run) == [0, 0])
                try await run.checkBudget(.activity(.barStep)) {
                    app.handle.deliverActivityBars([
                        BridgeFastValueChange(
                            key: BridgeActivityLine.uploads.streamKey(),
                            value: .activityBar(bar: .share(fraction: 0.25))
                        )
                    ])
                    try await run.settled("the uploads' bar to move") {
                        try Self.barShares(run) == [0.25, 0]
                    }
                }
                // The native bar moves with no SwiftUI update.
                #expect(run.viewWork.bodyRuns == [:])
            }
        }
    }

    /// The panel's Open storage manager is the case
    /// `openStorageManagerInActivityOpensItsWindow`.
    @Test("Settings and a problem each close the panel")
    func eachActionClosesThePanelAndRuns() async throws {
        try await Self.openWithSettings(after: Self.failedOpen) {
            app,
            run,
            settingsWindow in
            try await Self.deliverSync(failing: true, to: app, run)
            app.handle.deliverUploadingLine(Self.uploads(paused: false))
            try await run.settled()
            try await run.withKeyFocus {
                try await Self.openActivity(run)
                let settings = try await run.layerControl(
                    named: "Open sync settings",
                    "Open sync settings"
                )
                try await run.checkBudget(.activity(.openSyncSettings)) {
                    try run.press(settings)
                    try await run.settled("the panel to close") {
                        run.popover == nil
                    }
                }
                #expect(settingsWindow.window.isVisible)
                #expect(app.service.settingsPageForTesting == .library)

                try await run.focus()
                try await Self.openActivity(run)
                let problem = try await run.layerElement("Could not open")
                try await run.checkBudget(.activity(.openProblem)) {
                    try run.press(problem)
                    try await run.settled("the problem's alert to open") {
                        run.popover == nil && run.window.attachedSheet != nil
                    }
                }
                try await run.closeAlert(saying: "Could not open")
            }
        }
    }

    @Test("A full disk's row opens its line and causes")
    func aFullDiskOpensItsLineAndCauses() async throws {
        try await Self.open { app, run in
            app.handle.deliverSyncIndicator(
                BridgeSyncIndicator(
                    ring: nil,
                    held: false,
                    metadataWaiting: false,
                    failure: nil,
                    fullDisk: .Diagnostic(
                        category: .diskFull,
                        detail: "os error 28"
                    )
                )
            )
            try await run.withKeyFocus {
                try await Self.openActivity(run)
                let problem = try await run.layerElement(
                    "bae could not save a change"
                )
                try await run.checkBudget(.activity(.openProblem)) {
                    try run.press(problem)
                    try await run.settled("the problem's alert to open") {
                        run.popover == nil && run.window.attachedSheet != nil
                    }
                }
                let alert = try #require(run.window.attachedSheet)
                let words = try run.alertWords(in: alert)
                for said in [
                    "There is no space left. Free up some space.",
                    "os error 28",
                ] {
                    #expect(words.contains { $0.contains(said) }, "\(words)")
                }
                try await run.closeAlert(
                    saying: "bae could not save a change",
                    over: run.window
                )
            }
        }
    }

    @Test("The open panel closes as the last transfer ends")
    func thePanelLeavesWithTheButton() async throws {
        try await Self.open { app, run in
            try await Self.startMovingBytes(on: app, run)
            try await run.withKeyFocus {
                try await Self.openActivity(run)
                try await run.checkBudget(.activity(.lastTransferEnds)) {
                    try await Self.deliverSync(to: app, run)
                    try await run.settled("the panel to close") {
                        run.popover == nil
                    }
                }
                #expect(try run.element(named: "Activity", as: .button) == nil)
            }
        }
    }

    /// The button's mark depends on the panel while metadata only waits, and
    /// stops depending on it as bytes move.
    @Test("After metadata waited, the panel still closes with the button")
    func thePanelLeavesWithTheButtonAfterMetadataWaited() async throws {
        try await Self.open { app, run in
            app.handle.deliverSyncIndicator(
                BridgeSyncIndicator(
                    ring: nil,
                    held: false,
                    metadataWaiting: true,
                    failure: nil,
                    fullDisk: nil
                )
            )
            try await run.settled("the downloads to wait")
            try await Self.startMovingBytes(on: app, run)
            try await run.withKeyFocus {
                try await Self.openActivity(run)
                try await run.checkBudget(.activity(.lastTransferEnds)) {
                    try await Self.deliverSync(to: app, run)
                    try await run.settled("the panel to close") {
                        run.popover == nil
                    }
                }
                #expect(try run.element(named: "Activity", as: .button) == nil)
            }
        }
    }

    @Test("Metadata that waits keeps the open panel, its button paused")
    func metadataThatWaitsKeepsTheOpenPanelAndItsButton() async throws {
        try await Self.open { app, run in
            try await Self.deliverMetadata(wait: nil, to: app, run)
            try await run.withKeyFocus {
                try await Self.openActivity(run)
                #expect(try Self.panelWords(run).contains("3 of 12 people"))
                #expect(try Self.drawsRing(run))

                try await run.checkBudget(.activity(.metadataStartsWaiting)) {
                    try await Self.deliverMetadata(
                        wait: .musicBrainzBusy,
                        to: app,
                        run
                    )
                }
                let words = try Self.panelWords(run)
                #expect(words.contains("Downloading metadata"), "\(words)")
                #expect(words.contains("MusicBrainz is busy"), "\(words)")
                // With no problem listed, a button without a ring shows
                // the pause symbol.
                #expect(try run.element(named: "Activity", as: .button) != nil)
                #expect(try !Self.drawsRing(run))

                try run.key(.escape)
                try await run.settled("the panel and its button to leave") {
                    try run.popover == nil
                        && run.element(named: "Activity", as: .button) == nil
                }
            }
        }
    }

    @Test("A Subsonic server whose network is gone names the network")
    func theSubsonicProblemNamesItsNetwork() async throws {
        try await Self.openWithSettings(after: nil) {
            app,
            run,
            settingsWindow in
            app.handle.fakeSettings.oweSubsonic(
                BridgeSubsonicView(
                    status: .notRunning(
                        // No Mac has an interface of this name, so the
                        // problem names it as core does.
                        causes: [.networkGone(interface: "wlan0")],
                        tone: .warning
                    ),
                    networks: [],
                    passwordSaved: true
                )
            )
            try await run.settled("the Activity button to show") {
                try run.element(named: "Activity", as: .button) != nil
            }
            try await run.withKeyFocus {
                try await Self.openActivity(run)
                let settings = try await run.layerControl(
                    named: "Open Subsonic settings",
                    "Open Subsonic settings"
                )
                try await run.checkBudget(.activity(.openSubsonicSettings)) {
                    try run.press(settings)
                    try await run.settled("the panel to close") {
                        run.popover == nil
                    }
                }
                #expect(settingsWindow.window.isVisible)
                #expect(app.service.settingsPageForTesting == .subsonic)

                try await run.focus()
                try await Self.openActivity(run)
                let problem = try await run.layerElement(
                    "Subsonic server is not running"
                )
                try await run.checkBudget(.activity(.openProblem)) {
                    try run.press(problem)
                    try await run.settled("the problem's alert to open") {
                        run.popover == nil && run.window.attachedSheet != nil
                    }
                }
                try await run.closeAlert(saying: "wlan0 is not connected")
            }
        }
    }
}

extension TitleBarInteractionTests {
    /// The open of another library that failed, which the panel lists.
    private static var failedOpen: LoadError? {
        LoadError(
            .libraryOpen(libraryId: "other", offersReset: false),
            BridgeError.Diagnostic(
                category: .internal,
                detail: "the file could not be read"
            )
        )
    }

    /// The main window of the running app over `delegate` and a fake core with
    /// a cloud home.
    private static func openSynced(
        over delegate: AppDelegate,
        on app: FakeApp,
        _ body: (GridWindow) async throws -> Void
    ) async throws {
        app.handle.deliverSyncStatus(.fakeSynced())
        try await GridWindow.open(
            .landscape,
            hosting: .primaryWindow(delegate),
            on: app,
            minimumCardRows: 0,
            body
        )
    }

    /// `openSynced` after the open of another library failed.
    private static func openAfterFailedOpen(
        _ body: (FakeApp, GridWindow) async throws -> Void
    ) async throws {
        try await FakeApp.with(handle: FakeAppHandle(albumRows: [])) { app in
            let delegate = app.appDelegate()
            delegate.loadError = failedOpen
            try await openSynced(over: delegate, on: app) { run in
                try await body(app, run)
            }
        }
    }

    /// `openSynced` with the Settings window that the panel opens, after
    /// `loadError` where the case has one.
    private static func openWithSettings(
        after loadError: LoadError?,
        _ body: (FakeApp, GridWindow, CompanionWindow) async throws -> Void
    ) async throws {
        try await FakeApp.with(handle: FakeAppHandle(albumRows: [])) { app in
            let delegate = app.appDelegate()
            delegate.loadError = loadError
            let settings = try CompanionWindow(
                modalWindows: app.modalWindows,
                size: CGSize(width: 690, height: 600)
            )
            delegate.settingsWindow = settings.controller
            defer { settings.window.close() }
            try await openSynced(over: delegate, on: app) { run in
                try await body(app, run, settings)
            }
        }
    }

    /// Core's word on sync: nothing moves, a queue is held when `held`, and
    /// sync has failed when `failing`.
    private static func deliverSync(
        held: Bool = false,
        failing: Bool = false,
        to app: FakeApp,
        _ run: GridWindow
    ) async throws {
        app.handle.deliverSyncIndicator(
            BridgeSyncIndicator(
                ring: nil,
                held: held,
                metadataWaiting: false,
                failure: failing
                    ? .Diagnostic(category: .internal, detail: "dns error")
                    : nil,
                fullDisk: nil
            )
        )
        try await run.settled("sync's new state")
    }

    /// Clicks the Activity button and waits for its panel, in a key focus
    /// scope.
    private static func openActivity(_ run: GridWindow) async throws {
        try await run.settled("the Activity button to show") {
            try run.element(named: "Activity", as: .button) != nil
        }
        try run.click(at: run.middle(of: "Activity", as: .button))
        try await run.settled("the Activity panel to open") {
            run.popover != nil
        }
    }

    /// Core's word while it downloads metadata, or while the downloads wait
    /// for `wait`: the indicator and the Downloading metadata line.
    private static func deliverMetadata(
        wait: BridgeMetadataWait?,
        to app: FakeApp,
        _ run: GridWindow
    ) async throws {
        app.handle.deliverSyncIndicator(
            BridgeSyncIndicator(
                ring: wait == nil
                    ? .fills(line: .downloadingMetadata) : nil,
                held: false,
                metadataWaiting: wait != nil,
                failure: nil,
                fullDisk: nil
            )
        )
        app.handle.deliverDownloadingMetadataLine(
            BridgeMetadataActivity(
                batch: BridgeTransferBatch(done: 3, total: 12),
                share: 0.25,
                wait: wait
            )
        )
        try await run.settled("the downloads' new state")
    }

    /// Whether the main window draws a progress ring: the Activity button's.
    private static func drawsRing(_ run: GridWindow) throws -> Bool {
        let content = try #require(run.window.contentView)
        return content.firstDescendant(ofType: ProgressRingNSView.self) != nil
    }

    private static func panelWords(_ run: GridWindow) throws -> [String] {
        try run.layerWords(in: try #require(run.popover))
    }

    private static func pressLineButton(
        _ name: String,
        calling call: RecordedCall,
        on app: FakeApp,
        _ run: GridWindow
    ) async throws {
        let button = try await run.layerControl(
            named: name,
            "the line's \(name)"
        )
        try await run.checkInteraction(
            .activity(.pressPause),
            on: app.line,
            call: call
        ) {
            try run.press(button)
        }
    }

    /// The share each of the panel's bars of bytes shows, from the top line
    /// down.
    private static func barShares(_ run: GridWindow) throws -> [Double?] {
        func bars(in view: NSView) -> [ShareBarNSView] {
            (view as? ShareBarNSView).map { [$0] }
                ?? view.subviews.flatMap(bars(in:))
        }
        let panel = try #require(run.popover?.contentView)
        return bars(in: panel)
            .sorted {
                $0.convert($0.bounds, to: nil).midY
                    > $1.convert($1.bounds, to: nil).midY
            }
            .map(\.progress)
    }

    private static func uploads(paused: Bool) -> BridgeUploadQueueActivity {
        BridgeUploadQueueActivity(
            batch: BridgeTransferBatch(done: 1, total: 3),
            wait: paused ? .paused : nil,
            paused: paused
        )
    }

    private static func downloads(paused: Bool) -> BridgeDownloadQueueActivity {
        BridgeDownloadQueueActivity(
            batch: BridgeTransferBatch(done: 0, total: 2),
            wait: paused ? .paused : nil,
            paused: paused
        )
    }
}
