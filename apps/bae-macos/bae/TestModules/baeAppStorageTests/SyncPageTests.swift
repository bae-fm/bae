import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The Sync page over a library with storage.
@MainActor
@Suite("A library with storage")
struct SyncPageTests {
    private static let size = NSSize(width: 620, height: 700)
    private static let restoreCode = BridgeRestoreCodeShare.fake

    @Test("the Library pane's Sync page says the library is synced")
    func syncPageSaysSynced() async throws {
        try await Self.withLibraryPane { window, app, counter, row in
            let calls = app.line.calls.all
            try await CountedInteraction.run(
                "open Sync",
                counter: counter,
                settle: {
                    try await Wait.untilSettled(window: window, fake: app.line)
                },
                body: {
                    try HostedInput.click(
                        at: row.center(in: window),
                        in: window
                    )
                    try await Wait.untilSettled(
                        "the Sync page to show its status",
                        window: window,
                        fake: app.line
                    ) {
                        let words = try Self.nodes(in: window)
                            .compactMap(\.textWords)
                        return words.contains("Status")
                            && words.contains("Synced")
                    }
                }
            )
            #expect(app.line.calls.all == calls)
            Self.expectWork(.openSyncSettings, counter: counter)
        }
    }

    @Test("the Sync page shows the restore code core returns")
    func syncPageShowsRestoreCode() async throws {
        try await Self.withLibraryPane { window, app, counter, row in
            try HostedInput.click(at: row.center(in: window), in: window)
            try await Wait.untilSettled(
                "the masked restore code",
                window: window,
                fake: app.line
            ) {
                try Self.showButton(in: window) != nil
            }
            #expect(
                try Self.nodes(in: window)
                    .contains {
                        $0.description == "Restore code, partly hidden"
                    }
            )
            let show = try #require(try Self.showButton(in: window))
            let calls = app.line.calls.all
            try await CountedInteraction.run(
                "show the restore code",
                counter: counter,
                settle: {
                    try await Wait.untilSettled(window: window, fake: app.line)
                },
                body: {
                    try HostedInput.click(
                        at: show.center(in: window),
                        in: window
                    )
                    try await Wait.untilSettled(
                        "the shown restore code",
                        window: window,
                        fake: app.line
                    ) {
                        try Self.nodes(in: window)
                            .contains { $0.textWords == Self.restoreCode.code }
                    }
                }
            )
            #expect(app.line.calls.all == calls)
            Self.expectWork(.showRestoreCode, counter: counter)
        }
    }

    private static func withLibraryPane(
        _ body: (NSWindow, FakeApp, ViewWorkCounter, AccessibilityTree.Node)
            async throws -> Void
    ) async throws {
        try await GridHost.inForeground {
            try await FakeApp.with(
                albums: [],
                recordedStorage: .fakeS3(),
                restoreCode: restoreCode
            ) { app in
                let counter = ViewWorkCounter()
                let pendingWork = WindowPendingWork()
                app.handle.deliverSyncStatus(.fakeSynced())
                try await SnapshotTestSupport.withHostedWindow(
                    AppHost.installed(
                        pane
                            .environment(\.viewWorkCounter, counter)
                            .environment(\.windowPendingWork, pendingWork),
                        in: .stores,
                        over: app.service
                    ),
                    size: size
                ) { window, _ in
                    window.pendingViewWork = pendingWork
                    try await AppHostedWindow.putOnDisplay(window)
                    try await Wait.untilSettled(
                        "the Library pane to request the restore code and show its Sync row",
                        window: window,
                        fake: app.line
                    ) {
                        try syncRow(in: window) != nil
                            && !restoreCodeCalls(app).isEmpty
                    }
                    #expect(
                        restoreCodeCalls(app) == [
                            RecordedCall("generateRestoreCode")
                        ]
                    )
                    try await body(
                        window,
                        app,
                        counter,
                        try #require(try syncRow(in: window))
                    )
                }
            }
        }
    }

    private static func restoreCodeCalls(_ app: FakeApp) -> [RecordedCall] {
        app.line.calls.all.filter { $0.name == "generateRestoreCode" }
    }

    private static func expectWork(
        _ interaction: Interaction,
        counter: ViewWorkCounter
    ) {
        let over = WorkBudgets.overBudget(interaction, counter: counter)
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
    }

    private static func nodes(in window: NSWindow) throws -> [AccessibilityTree
        .Node]
    {
        try AccessibilityTree.read(of: window, subject: "Library settings")
            .nodes
    }

    private static func syncRow(in window: NSWindow) throws -> AccessibilityTree
        .Node?
    {
        try nodes(in: window)
            .first {
                $0.role == NSAccessibility.Role.button.rawValue
                    && $0.description?.hasPrefix("Sync, ") == true
            }
    }

    private static func showButton(in window: NSWindow) throws
        -> AccessibilityTree.Node?
    {
        try nodes(in: window)
            .first {
                $0.role == NSAccessibility.Role.button.rawValue
                    && $0.controlName == "Show"
            }
    }

    private static var pane: LibrarySettingsTab {
        LibrarySettingsTab(
            onResetDevice: {},
            onRestoreFromCode: {},
            onCheckForUpdates: {},
            onRenameLibrary: {},
            onRemoveLibrary: {}
        )
    }
}
