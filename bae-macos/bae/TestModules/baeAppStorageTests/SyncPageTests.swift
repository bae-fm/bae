import AppKit
import BaeKit
import BaeKitServices
import SwiftUI
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A library with storage, which the app keeps in memory: the Sync page over
/// it, and a second device in the test's process that reaches its storage.
@MainActor
@Suite("A library with storage")
struct SyncPageTests {
    private static let size = NSSize(width: 620, height: 700)

    @Test("the Library pane's Sync page says the library is synced")
    func syncPageSaysSynced() async throws {
        let pane = LibrarySettingsTab(
            onResetDevice: {},
            onRestoreFromCode: {},
            onCheckForUpdates: {},
            onRenameLibrary: {},
            onRemoveLibrary: {}
        )
        try await HostedInApp.hosting(pane, size: Self.size) { window, host in
            @MainActor
            func tree() throws -> [AccessibilityTree.Node] {
                try AccessibilityTree.read(
                    of: window,
                    subject: "the Library pane"
                )
                .nodes
            }
            // The Sync row is one button, described by its title and state.
            @MainActor
            func syncRow() throws -> AccessibilityTree.Node? {
                try tree()
                    .first {
                        $0.role == NSAccessibility.Role.button.rawValue
                            && $0.description?.hasPrefix("Sync, ") == true
                    }
            }

            try await Wait.untilLaidOut(host) { try syncRow() != nil }
            let row = try #require(try syncRow())
            try HostedInput.click(at: row.center(in: window), in: window)

            // Status is the Sync page's own row.
            try await Wait.untilLaidOut(host) {
                let words = try tree().compactMap(\.textWords)
                return words.contains("Status") && words.contains("Synced")
            }
        }
    }

    @Test("a second device restores the library from the storage in memory")
    func secondDeviceRestores() async throws {
        let codes = Feed<String>()
        let restoreCode = try await HostedInApp.hosting(
            RestoreCodeReader(codes: codes),
            size: Self.size
        ) { _, _ in
            try await codes.next()
        }
        let libraryId = try await GridHost.service().libraryId
        let diagnostics = GridHost.delegate.requiredApplicationServices
            .diagnostics
        let second = TestHost.makeSharingMemoryStorage(diagnostics)

        let result = try await second.restoreFromCode(
            code: restoreCode,
            credentials: BridgeS3Credentials(
                accessKeyId: "test-access",
                secretAccessKey: "test-secret"
            ),
            deviceName: "Second Device",
            setup: BridgeLibrarySetup(host: second),
            cancellation: BridgeCancellation()
        )

        guard case .opened(let restored) = result else {
            Issue.record("the second device's restore ended as \(result)")
            return
        }
        #expect(restored.libraryId() == libraryId)
    }
}

/// Asks the open library for its restore code, as the Sync page does.
private struct RestoreCodeReader: View {
    let codes: Feed<String>

    @Environment(Sync.self)
    private var sync

    var body: some View {
        Color.clear.task {
            do {
                codes.emit(try await sync.generateRestoreCode().code)
            }
            catch {
                codes.fail(error)
            }
        }
    }
}
