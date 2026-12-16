import AppKit
import BaeKit
import FakeCore
import SwiftUI
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The Sync page over a library with storage.
@MainActor
@Suite("A library with storage")
struct SyncPageTests {
    private static let size = NSSize(width: 620, height: 700)

    @Test("the Library pane's Sync page says the library is synced")
    func syncPageSaysSynced() async throws {
        try await HostedInApp.hosting(Self.pane, size: Self.size) {
            window,
            host in
            try await Wait.untilLaidOut(host) {
                try Self.syncRow(in: window) != nil
            }
            let row = try #require(try Self.syncRow(in: window))
            try HostedInput.click(at: row.center(in: window), in: window)

            try await Wait.untilLaidOut(host) {
                let words = try Self.nodes(in: window).compactMap(\.textWords)
                return words.contains("Status") && words.contains("Synced")
            }
        }
    }

    @Test("the Sync page shows the restore code core returns")
    func syncPageShowsRestoreCode() async throws {
        let restoreCode = BridgeRestoreCodeShare.fake
        try await GridHost.alone {
            try await FakeApp.with(
                albums: [],
                recordedStorage: .fakeS3(),
                restoreCode: restoreCode
            ) { app in
                app.handle.deliverSyncStatus(.fakeSynced())
                try await SnapshotTestSupport.withHostedWindow(
                    AppHost.installed(
                        Self.pane,
                        in: .stores,
                        over: app.service
                    ),
                    size: Self.size
                ) { window, _ in
                    try await AppHostedWindow.putOnDisplay(window)
                    try await Self.revealRestoreCode(
                        restoreCode.code,
                        in: window,
                        over: app
                    )
                }
                #expect(
                    app.line.calls.all.filter {
                        $0.name == "generateRestoreCode"
                    } == [RecordedCall("generateRestoreCode")]
                )
            }
        }
    }

    private static func revealRestoreCode(
        _ code: String,
        in window: NSWindow,
        over app: FakeApp
    ) async throws {
        try await Wait.untilSettled(
            "the Sync row",
            window: window,
            fake: app.line
        ) {
            try syncRow(in: window) != nil
        }
        let sync = try #require(try syncRow(in: window))
        try HostedInput.click(at: sync.center(in: window), in: window)

        @MainActor
        func showButton() throws -> AccessibilityTree.Node? {
            try nodes(in: window)
                .first {
                    $0.role == NSAccessibility.Role.button.rawValue
                        && $0.controlName == "Show"
                }
        }

        try await Wait.untilSettled(
            "the masked restore code",
            window: window,
            fake: app.line
        ) {
            try showButton() != nil
        }
        #expect(
            try nodes(in: window)
                .contains {
                    $0.description == "Restore code, partly hidden"
                }
        )
        let show = try #require(try showButton())
        try HostedInput.click(at: show.center(in: window), in: window)

        try await Wait.untilSettled(
            "the shown restore code",
            window: window,
            fake: app.line
        ) {
            try nodes(in: window).contains { $0.textWords == code }
        }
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
