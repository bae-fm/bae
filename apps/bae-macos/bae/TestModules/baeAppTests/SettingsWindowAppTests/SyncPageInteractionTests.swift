import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §6.4, *The Sync page*: the Library pane's Sync page shows the
/// library's sync state, with the button of its fix, and the restore code,
/// partly hidden until Show; §6.2, *Replacing the S3
/// key*: the page of an S3 library replaces the library's key.
@MainActor
@Suite("Sync page interactions", .serialized)
struct SyncPageInteractionTests {
    private static let keyId = "AKIAFAKEKEY"

    @Test("Clicking Sync opens the page with the library's status")
    func syncOpensThePage() async throws {
        try await Self.openLibrary { settings in
            #expect(
                settings.app.line.calls.all.filter {
                    $0.name == "generateRestoreCode"
                } == [RecordedCall("generateRestoreCode")]
            )
            let sync = try #require(try Self.syncRow(settings))
            try await settings.interact(.syncPage(.openSyncPage)) {
                try settings.click(sync)
                try await settings.settled("the Sync page to open") {
                    try settings.nodes().contains { $0.textWords == "Status" }
                }
            } check: {
                try settings.expectText("Synced")
                try settings.expectText("Restore code, partly hidden")
            }
        }
    }

    @Test("Show beside the restore code shows the whole code")
    func showShowsTheRestoreCode() async throws {
        try await Self.open { settings in
            let show = try settings.control("Show", role: kAXButtonRole)
            try await settings.interact(.syncPage(.showRestoreCode)) {
                try settings.click(show)
            } check: {
                try settings.expectText(BridgeRestoreCodeShare.fake.code)
            }
        }
    }

    @Test("Retry now under a waiting status asks core to sync again")
    func retryNowAsksCoreToSync() async throws {
        try await Self.open(shown: Self.offline(fix: .retryNow)) { settings in
            let retry = try settings.control("Retry now", role: kAXButtonRole)
            try await settings.interact(
                .syncPage(.retrySyncNow),
                calls: [RecordedCall("retryNow")]
            ) {
                try settings.click(retry)
            } check: {
                try settings.expectText("Offline")
            }
        }
    }

    @Test("A sign-in runs on while the page says storage is being set up")
    func signInRunsThroughItsSetup() async throws {
        let signedOut = Self.offline(fix: .signIn(provider: .dropbox))
        try await Self.open(shown: signedOut) { settings in
            let button = try settings.control(
                "Sign in to Dropbox…",
                role: kAXButtonRole
            )
            let line = settings.app.line
            line.hold(call: "signInAgain")
            try await settings.interact(
                .syncPage(.signInToStorage),
                calls: [RecordedCall("signInAgain")]
            ) {
                try settings.click(button)
                try await settings.settled("the sign-in to reach core") {
                    line.calls.all.contains(RecordedCall("signInAgain"))
                }
            } check: {
                let running = try settings.control(
                    "Sign in to Dropbox…",
                    role: kAXButtonRole
                )
                #expect(!running.enabled)
            }
            // Core's status says this once the setup the sign-in runs
            // begins, and offers no fix meanwhile.
            var settingUp = BridgeSyncShown.fixtureSynced
            settingUp.statusKey = "core.sync.setting_up_storage"
            settingUp.tone = .neutral
            settings.app.handle.deliverSyncStatus(Self.status(settingUp))
            try await settings.settled("the page to say so") {
                try settings.nodes()
                    .contains {
                        $0.textWords == "Setting up your cloud home…"
                    }
            }
            #expect(
                line.handOnHeld(call: "signInAgain"),
                "the sign-in still runs"
            )
        }
    }

    @Test("Open System Settings… opens the settings and sets no storage up")
    func openSystemSettingsSetsNothingUp() async throws {
        var opened: [URL] = []
        let record: @MainActor (URL) -> OpenURLAction.Result = {
            opened.append($0)
            return .handled
        }
        try await Self.open(
            shown: Self.offline(fix: .openSystemSettings),
            openURL: record
        ) { settings in
            let button = try settings.control(
                "Open System Settings…",
                role: kAXButtonRole
            )
            try await settings.interact(.syncPage(.openSystemSettings)) {
                try settings.click(button)
            } check: {
                #expect(
                    opened.map(\.absoluteString) == [
                        "x-apple.systempreferences:com.apple.systempreferences.AppleIDSettings"
                    ]
                )
                let shown = try settings.control(
                    "Open System Settings…",
                    role: kAXButtonRole
                )
                #expect(shown.enabled)
            }
            // The person comes back to bae from System Settings.
            NotificationCenter.default.post(
                name: NSApplication.didBecomeActiveNotification,
                object: NSApp
            )
            #expect(settings.app.line.unanswered.commandsRunning == 0)
        }
    }

    @Test("Open System Settings… says so when the settings do not open")
    func openSystemSettingsSaysWhenNothingOpens() async throws {
        let discard: @MainActor (URL) -> OpenURLAction.Result = { _ in
            .discarded
        }
        try await Self.open(
            shown: Self.offline(fix: .openSystemSettings),
            openURL: discard
        ) { settings in
            let button = try settings.control(
                "Open System Settings…",
                role: kAXButtonRole
            )
            try await settings.interact(
                .syncPage(.openSystemSettingsRefused)
            ) {
                try settings.click(button)
            } check: {
                try settings.expectText("System Settings did not open.")
            }
        }
    }

    @Test(
        "Reset from cloud… opens the reset screen, which says why sync stopped",
        arguments: [
            (
                BridgeSyncResetCause.replaced,
                "Another copy of bae replaced this Mac in the library."
            ),
            (
                BridgeSyncResetCause.dataDamaged,
                "Some of the library’s data in the cloud is damaged and cannot be used."
            ),
        ]
    )
    func resetScreenSaysWhySyncStopped(
        cause: BridgeSyncResetCause,
        line: String
    ) async throws {
        try await Self.open(withMainWindow: true) { settings in
            let main = try #require(settings.main)
            // The Library pane's button names the status, so the status
            // that offers the reset arrives once the page is open.
            settings.app.handle.deliverSyncStatus(
                Self.status(Self.offline(fix: .resetDevice(cause: cause)))
            )
            try await settings.settled("the reset to be offered") {
                try settings.nodes()
                    .contains { $0.controlName == "Reset from cloud…" }
            }
            let reset = try settings.control(
                "Reset from cloud…",
                role: kAXButtonRole
            )
            // The reset screen replaces the library, whose view stops the
            // preview as it leaves.
            try await settings.interact(
                .syncPage(.openResetScreen),
                calls: [RecordedCall("previewStop")]
            ) {
                try settings.click(reset)
                try await settings.settled("the reset screen to open") {
                    try settings.nodes(in: main)
                        .contains { $0.textWords == "This device cannot sync." }
                }
            } check: {
                try settings.expectText(line, in: main)
            }
        }
    }

    @Test("Sync's page says why an update is needed and offers Update…")
    func updateNeededNamesTheOtherDeviceAndOffersUpdate() async throws {
        var shown = BridgeSyncShown.fixtureSynced
        shown.statusKey = "core.sync.status.update_needed"
        shown.cause = .message(
            message: BridgeMessage(
                key: "core.sync.cause.update_bae",
                args: []
            ),
            countdown: nil
        )
        shown.fix = .checkForUpdates
        try await Self.open(shown: shown) { settings in
            try settings.expectText(
                "Another device uses a newer bae. Update this one to keep "
                    + "syncing with it."
            )
            _ = try settings.control("Update…", role: kAXButtonRole)
        }
    }

    @Test("Replace key… opens the S3 key sheet with Save off")
    func replaceKeyOpensTheKeySheet() async throws {
        try await Self.open { settings in
            try await settings.withKeyFocus {
                try settings.expectText(Self.keyId)
                let replace = try settings.control(
                    "Replace key…",
                    role: kAXButtonRole
                )
                try await settings.interact(.syncPage(.openS3KeySheet)) {
                    try settings.click(replace)
                    try await settings.settled("the S3 key sheet to open") {
                        settings.window.attachedSheet != nil
                    }
                } check: {
                    try Self.expectKeySheet(settings)
                }
            }
        }
    }

    @Test("Back to Library in the heading goes back to the Library pane")
    func libraryGoesBack() async throws {
        try await Self.open { settings in
            let back = try settings.control(
                "Back to Library",
                role: kAXButtonRole
            )
            try await settings.interact(.syncPage(.leaveSyncPage)) {
                try settings.click(back)
            } check: {
                _ = try settings.control("Show in Finder", role: kAXButtonRole)
            }
        }
    }

}

extension SyncPageInteractionTests {
    /// The Mac's iCloud account is the sign-in, so the button's press sets
    /// storage up at once, and its words promise no step before that.
    @Test("The iCloud sign-in button reads with no ellipsis")
    func iCloudSignInOpensNothingFirst() async throws {
        try await Self.open(
            shown: Self.offline(fix: .signIn(provider: .cloudKit))
        ) { settings in
            _ = try settings.control(
                "Sign in to iCloud",
                role: kAXButtonRole
            )
        }
    }
}

extension SyncPageInteractionTests {
    private static func expectKeySheet(_ settings: SettingsInteractionWindow)
        throws
    {
        let sheet = try #require(settings.window.attachedSheet)
        try settings.expectText("S3 key", in: sheet)
        let save = try settings.control("Save", role: kAXButtonRole, in: sheet)
        #expect(!save.enabled)
    }

    /// A status that says sync is offline and offers `fix`.
    private static func offline(fix: BridgeSyncFix) -> BridgeSyncShown {
        var shown = BridgeSyncShown.fixtureOffline
        shown.fix = fix
        return shown
    }

    /// The status of a library with cloud storage that shows `shown`.
    private static func status(_ shown: BridgeSyncShown)
        -> BridgeSyncStatusSnapshot
    {
        BridgeSyncStatusSnapshot(
            shown: shown,
            setupRunning: false,
            hasCloudHome: true,
            undoneSetup: nil
        )
    }

    /// The Library pane of a library with S3 storage whose sync status
    /// shows `shown`, once it shows the Sync row.
    private static func openLibrary(
        shown: BridgeSyncShown = .fixtureSynced,
        openURL: @escaping @MainActor (URL) -> OpenURLAction.Result = { _ in
            .handled
        },
        withMainWindow: Bool = false,
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await SettingsInteractionWindow.open(
            .library,
            seed: .withStorage(.fakeS3(keyId: keyId)),
            restoreCode: .fake,
            openURL: openURL,
            withMainWindow: withMainWindow,
            prepare: { app in
                app.handle.deliverSyncStatus(status(shown))
            },
            body: { settings in
                try await settings.settled("the Sync row to show") {
                    try syncRow(settings) != nil
                }
                try await body(settings)
            }
        )
    }

    /// The Library pane's Sync page of a library with S3 storage, showing
    /// `shown`.
    private static func open(
        shown: BridgeSyncShown = .fixtureSynced,
        openURL: @escaping @MainActor (URL) -> OpenURLAction.Result = { _ in
            .handled
        },
        withMainWindow: Bool = false,
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await openLibrary(
            shown: shown,
            openURL: openURL,
            withMainWindow: withMainWindow
        ) { settings in
            try settings.click(#require(try syncRow(settings)))
            try await settings.settled("the Sync page to open") {
                try settings.nodes().contains { $0.textWords == "Status" }
            }
            try await body(settings)
        }
    }

    /// The Library pane's Sync row, which names the sync status.
    private static func syncRow(_ settings: SettingsInteractionWindow) throws
        -> AccessibilityTree.Node?
    {
        try settings.screen.element(startingWith: "Sync, ", as: .button)
    }
}
