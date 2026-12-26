import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import ShownClock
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
/// key*: the page of an S3 library replaces the library's key; §6.2, *The
/// folder in Settings*: the page offers *Open in browser*.
@MainActor
@Suite("Sync page interactions", .serialized)
struct SyncPageInteractionTests {
    static let keyId = "AKIAFAKEKEY"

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
    @Test(
        "A folder page that no app opens says so under the button, and the line leaves at the next press"
    )
    func aFailedOpenShowsUnderTheButtonUntilTheNextTry() async throws {
        let page = "https://www.dropbox.com/home/Music"
        let failure = "No app on this device opened the folder’s page."
        var opened: [String] = []
        var refuses = true
        let record: @MainActor (URL) -> OpenURLAction.Result = {
            opened.append($0.absoluteString)
            return refuses ? .discarded : .handled
        }
        let dropbox = BridgeStorageLocation.dropbox(
            location: .sharedFolder(namespaceId: "fixture-space"),
            accountLabel: "mara.quill@example.com",
            folderLabel: BridgeFolderLabel(name: "Music", webUrl: page)
        )
        try await Self.open(
            storage: .test(storage: dropbox),
            openURL: record
        ) { settings in
            let button = try settings.control(
                "Open in browser",
                role: kAXButtonRole
            )
            try await settings.interact(.syncPage(.openFolderPageRefused)) {
                try settings.click(button)
            } check: {
                let words = try Self.words(settings)
                let under = try #require(
                    words.firstIndex(of: "Open in browser")
                )
                #expect(words.dropFirst(under + 1).first == failure)
            }

            refuses = false
            let again = try settings.control(
                "Open in browser",
                role: kAXButtonRole
            )
            try await settings.interact(.syncPage(.openFolderPage)) {
                try settings.click(again)
            } check: {
                let words = try Self.words(settings)
                #expect(!words.contains(failure))
                #expect(opened == [page, page])
            }
        }
    }

    @Test("A folder's web address that isn't a URL is reported without it")
    func anAddressThatDoesNotParseReportsABug() async throws {
        var opened: [URL] = []
        let record: @MainActor (URL) -> OpenURLAction.Result = {
            opened.append($0)
            return .handled
        }
        let dropbox = BridgeStorageLocation.dropbox(
            location: .sharedFolder(namespaceId: "fixture-space"),
            accountLabel: "mara.quill@example.com",
            folderLabel: BridgeFolderLabel(
                name: "Music",
                webUrl: "https://[mara.quill"
            )
        )
        try await Self.open(
            storage: .test(storage: dropbox),
            openURL: record
        ) { settings in
            let button = try settings.control(
                "Open in browser",
                role: kAXButtonRole
            )
            try await settings.interact(.syncPage(.openBrokenFolderPage)) {
                try settings.click(button)
            } check: {
                try settings.expectText("Something went wrong.")
                #expect(
                    settings.app.reportedBugs.operations
                        == ["open the folder in the browser"]
                )
                #expect(
                    !settings.app.reportedBugs.details
                        .contains { $0.contains("mara.quill") }
                )
                #expect(opened.isEmpty)
            }
        }
    }

    @Test("The line of a saved key names the old key to delete until Dismiss")
    func aSavedKeyNamesTheOldKeyUntilDismissed() async throws {
        try await Self.expectSavedKeyLine(
            oldKey: "AKIA4EXAMPLEOLD",
            notice: [
                "Saved the new S3 key.",
                "Delete the old key, AKIA4EXAMPLEOLD, in your S3 provider’s console.",
            ]
        )
    }

    @Test("The line of a saved key with no old key shows until Dismiss")
    func aSavedKeyWithNoOldKeyShowsUntilDismissed() async throws {
        try await Self.expectSavedKeyLine(
            oldKey: nil,
            notice: ["Saved the new S3 key."]
        )
    }

    @Test("A failed key's line shows in the box, and Details opens its causes")
    func aRefusedKeyShowsItsLineAndOpensItsCauses() async throws {
        let failure = BridgeError.Diagnostic(
            category: .network,
            detail: "Fixture failure"
        )
        let line = try #require(DisplayError(failure)).line
        try await Self.open(
            accessKeyOutcome: .failed(error: failure)
        ) { settings in
            try await settings.withKeyFocus {
                settings.app.line.hold(call: "useAccessKey")
                let sheet = try await Self.saveS3Key(settings)
                // A key that fails after the person closed its sheet shows
                // its line on the page.
                try settings.click(
                    settings.control(
                        "Cancel",
                        role: kAXButtonRole,
                        in: sheet
                    ),
                    in: sheet
                )
                try await settings.settled("the sheet to close") {
                    settings.window.attachedSheet == nil
                }
                #expect(settings.app.line.handOnHeld(call: "useAccessKey"))
                try await settings.settled("the key's line to show") {
                    try Self.words(settings).contains(line)
                }
                try settings.expectText("Could not use this key")

                let details = try settings.control(
                    "Details",
                    role: kAXButtonRole
                )
                try await settings.interact(
                    .syncPage(.openKeyFailureDetails)
                ) {
                    try settings.click(details)
                    try await settings.settled("the causes to open") {
                        settings.window.attachedSheet != nil
                    }
                } check: {
                    let causes = try #require(settings.window.attachedSheet)
                    try settings.expectLabel(
                        containing: "Could not use this key",
                        in: causes
                    )
                    try settings.expectLabel(containing: line, in: causes)
                }
            }
        }
    }
}

extension SyncPageInteractionTests {
    @Test("Cancel closes the S3 key sheet and sends nothing")
    func cancelClosesTheKeySheet() async throws {
        try await Self.open { settings in
            try await settings.withKeyFocus {
                try settings.click(
                    settings.control("Replace key…", role: kAXButtonRole)
                )
                try await settings.settled("the S3 key sheet to open") {
                    settings.window.attachedSheet != nil
                }
                let sheet = try #require(settings.window.attachedSheet)
                let cancel = try settings.control(
                    "Cancel",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(.syncPage(.closeS3KeySheet)) {
                    try settings.click(cancel, in: sheet)
                    try await settings.settled("the sheet to close") {
                        settings.window.attachedSheet == nil
                    }
                } check: {
                    _ = try settings.control(
                        "Replace key…",
                        role: kAXButtonRole
                    )
                }
            }
        }
    }

    @Test(
        "Dismiss on the notice of a setup that ended undone names the setup and takes the notice away"
    )
    func dismissRemovesTheUndoneSetupNotice() async throws {
        let failure = BridgeError.Diagnostic(
            category: .storageSetupUndone,
            detail: "Fixture failure"
        )
        let line = try #require(DisplayError(failure)).line
        try await Self.open { settings in
            var undone = Self.status(.fixtureSynced)
            undone.undoneSetup = BridgeUndoneStorageSetup(
                operation: 1,
                error: failure
            )
            settings.app.handle.deliverSyncStatus(undone)
            try await settings.settled("the notice to show") {
                try Self.words(settings).contains(line)
            }
            let dismiss = try settings.control(
                "Dismiss",
                role: kAXButtonRole
            )
            try await settings.interact(
                .syncPage(.dismissUndoneSetup),
                calls: [RecordedCall("dismissUndoneStorageSetup", "1")]
            ) {
                try settings.click(dismiss)
            } check: {
                let words = try Self.words(settings)
                #expect(!words.contains(line))
                #expect(!words.contains("Dismiss"))
            }
        }
    }

    /// Core offers no fix while the setup that a sign-in runs is under way,
    /// so the fix's button is gone when the sign-in fails.
    @Test("A sign-in that fails after its fix left the page says why")
    func aSignInThatFailsAfterItsFixLeavesSaysWhy() async throws {
        let failure = BridgeError.Diagnostic(
            category: .network,
            detail: "Fixture failure"
        )
        let why = try #require(DisplayError(failure)).line
        let signedOut = Self.offline(fix: .signIn(provider: .dropbox))
        try await Self.open(shown: signedOut) { settings in
            let line = settings.app.line
            settings.app.handle.fakeSync.signInError.change { $0 = failure }
            line.hold(call: "signInAgain")
            try settings.click(
                settings.control(
                    "Sign in to Dropbox…",
                    role: kAXButtonRole
                )
            )
            try await settings.settled("the sign-in to reach core") {
                line.calls.all.contains(RecordedCall("signInAgain"))
            }
            var settingUp = BridgeSyncShown.fixtureSynced
            settingUp.statusKey = "core.sync.setting_up_storage"
            settingUp.tone = .neutral
            settings.app.handle.deliverSyncStatus(Self.status(settingUp))
            try await settings.settled("the fix to leave") {
                try !Self.words(settings).contains("Sign in to Dropbox…")
            }
            try await settings.interact(.syncPage(.signInRefused)) {
                #expect(line.handOnHeld(call: "signInAgain"))
                try await settings.settled("the failure to show") {
                    try Self.words(settings).contains(why)
                }
            } check: {
                try settings.expectText(why)
            }
        }
    }

    @Test("Each second of a countdown draws its line and no other view")
    func aSecondOfTheCountdownRendersOneLeaf() async throws {
        try await Self.open { settings in
            var waiting = BridgeSyncShown.fixtureOffline
            waiting.statusKey = "core.sync.status.waiting_to_sync"
            waiting.shortStatusKey = "core.sync.status.waiting_to_sync"
            waiting.cause = .message(
                message: BridgeMessage(
                    key: "core.sync.cause.provider_wait",
                    args: [
                        BridgeMessageArg(name: "provider", value: "Dropbox")
                    ]
                ),
                countdown: BridgeCountdown(
                    key: "core.sync.cause.provider_wait.countdown",
                    until: Date.now.addingTimeInterval(42)
                )
            )
            settings.app.handle.deliverSyncStatus(Self.status(waiting))
            try await settings.settled("the countdown to show") {
                try Self.secondsLeft(settings) != nil
            }
            // The count starts at the second that the line shows as the
            // count begins, and ends as a line draws again: SwiftUI's own
            // timer draws it, which no answer of the fake core does.
            var from = 0
            try await settings.interact(.syncPage(.countDownASecond)) {
                from = try #require(try Self.secondsLeft(settings))
                try await SnapshotTestSupport.untilWindows {
                    settings.screen.viewWork.bodyRuns["SyncCauseText"] != nil
                }
            } check: {
                let left = try Self.secondsLeft(settings)
                #expect(left == from - 1)
                #expect(
                    settings.screen.viewWork.bodyRuns == ["SyncCauseText": 1]
                )
            }
        }
    }

    /// The seconds in the countdown's line, none while the page shows no
    /// countdown.
    private static func secondsLeft(_ settings: SettingsInteractionWindow)
        throws -> Int?
    {
        try words(settings)
            .compactMap { words in
                words.wholeMatch(of: /Resuming in (\d+) seconds\./)
                    .flatMap { Int($0.1) }
            }
            .first
    }

    /// A setup that bae finishes on its own, whose status arrives before the
    /// recorded storage.
    @Test(
        "A page open while a setup runs shows the storage and the restore code once core records the storage"
    )
    func thePageFollowsARunningSetupToItsStorage() async throws {
        var running = BridgeSyncShown.fixtureSynced
        running.statusKey = "core.sync.setting_up_storage"
        running.tone = .neutral
        try await SettingsInteractionWindow.open(
            .library,
            seed: .withStorage(nil),
            restoreCode: .fake,
            prepare: { app in
                app.handle.deliverSyncStatus(
                    BridgeSyncStatusSnapshot(
                        shown: running,
                        setupRunning: true,
                        cloudHome: .settingUp,
                        undoneSetup: nil
                    )
                )
            },
            body: { settings in
                try await settings.settled("the Sync row to show") {
                    try Self.syncRow(settings) != nil
                }
                try settings.click(#require(try Self.syncRow(settings)))
                try await settings.settled("the Sync page to open") {
                    try settings.nodes().contains { $0.textWords == "Status" }
                }
                try settings.expectText("Setting up your cloud home…")
                let line = settings.app.line
                let asked = RecordedCall("generateRestoreCode")
                #expect(!line.calls.all.contains(asked))

                settings.app.handle.deliverSyncStatus(
                    Self.status(.fixtureSynced)
                )
                try await settings.settled("the setup to end") {
                    try Self.words(settings).contains("Synced")
                }
                settings.app.handle.fakeSettings.deliverRecordedStorage(
                    .fakeS3(keyId: Self.keyId)
                )
                try await settings.settled("the storage to show") {
                    try Self.words(settings).contains("Show")
                }
                #expect(line.calls.all.filter { $0 == asked } == [asked])
                try settings.expectText(Self.keyId)
            }
        )
    }
}

extension SyncPageInteractionTests {
    /// Saves a key that replaces `oldKey`, reads the page's line under
    /// Replace key…, and dismisses it.
    private static func expectSavedKeyLine(
        oldKey: String?,
        notice: [String]
    ) async throws {
        try await open(
            accessKeyOutcome: .saved(replaced: oldKey)
        ) { settings in
            try await settings.withKeyFocus {
                _ = try await saveS3Key(settings)
                try await settings.settled("the key to be saved") {
                    settings.window.attachedSheet == nil
                }
                #expect(try underReplaceKey(settings) == notice + ["Dismiss"])

                let dismiss = try settings.control(
                    "Dismiss",
                    role: kAXButtonRole
                )
                try await settings.interact(.syncPage(.dismissKeyLine)) {
                    try settings.click(dismiss)
                } check: {
                    let left = try underReplaceKey(settings)
                    #expect(left.isEmpty)
                }
            }
        }
    }

    /// Opens the S3 key sheet, types a key into it and presses Save.
    private static func saveS3Key(_ settings: SettingsInteractionWindow)
        async throws -> NSWindow
    {
        try settings.click(
            settings.control("Replace key…", role: kAXButtonRole)
        )
        let sheet = try await settings.screen.openSheet()
        for (name, text) in [
            ("Access key ID", "AKIA4EXAMPLENEW"),
            ("Secret access key", "secret"),
        ] {
            try settings.type(
                text,
                into: settings.control(
                    name,
                    role: kAXTextFieldRole,
                    in: sheet
                ),
                in: sheet
            )
            try await settings.settled()
        }
        try settings.click(
            settings.control("Save", role: kAXButtonRole, in: sheet),
            in: sheet
        )
        return sheet
    }

    /// The page's words in order.
    static func words(_ settings: SettingsInteractionWindow) throws
        -> [String]
    {
        try settings.nodes().compactMap { $0.textWords ?? $0.controlName }
    }

    /// The words between Replace key… and the restore code's section.
    private static func underReplaceKey(
        _ settings: SettingsInteractionWindow
    ) throws -> [String] {
        let words = try words(settings)
        let replace = try #require(words.firstIndex(of: "Replace key…"))
        let next = try #require(words.firstIndex(of: "Restore code"))
        return Array(words[(replace + 1)..<next])
    }

    private static func expectKeySheet(_ settings: SettingsInteractionWindow)
        throws
    {
        let sheet = try #require(settings.window.attachedSheet)
        try settings.expectText("S3 key", in: sheet)
        let save = try settings.control("Save", role: kAXButtonRole, in: sheet)
        #expect(!save.enabled)
    }

    /// A status that says sync is offline and offers `fix`.
    static func offline(fix: BridgeSyncFix) -> BridgeSyncShown {
        var shown = BridgeSyncShown.fixtureOffline
        shown.fix = fix
        return shown
    }

    /// The status of a library with cloud storage that shows `shown`.
    static func status(_ shown: BridgeSyncShown)
        -> BridgeSyncStatusSnapshot
    {
        BridgeSyncStatusSnapshot(
            shown: shown,
            setupRunning: false,
            cloudHome: .recorded(location: .fakeS3),
            undoneSetup: nil
        )
    }

    /// The Library pane of a library with `storage`, on S3 by default,
    /// whose sync status shows `shown`, once it shows the Sync row.
    static func openLibrary(
        shown: BridgeSyncShown = .fixtureSynced,
        storage: BridgeRecordedStorage = .fakeS3(keyId: keyId),
        accessKeyOutcome: BridgeAccessKeyOutcome = .saved(replaced: nil),
        openURL: @escaping @MainActor (URL) -> OpenURLAction.Result = { _ in
            .handled
        },
        withMainWindow: Bool = false,
        clock: ShownClock = ShownClock(),
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await SettingsInteractionWindow.open(
            .library,
            seed: .withStorage(storage),
            restoreCode: .fake,
            openURL: openURL,
            withMainWindow: withMainWindow,
            clock: clock,
            prepare: { app in
                app.handle.deliverSyncStatus(status(shown))
                app.handle.fakeSync.accessKeyOutcome = accessKeyOutcome
            },
            body: { settings in
                try await settings.settled("the Sync row to show") {
                    try syncRow(settings) != nil
                }
                try await body(settings)
            }
        )
    }

    /// The Library pane's Sync page of a library with `storage`, on S3 by
    /// default, showing `shown`.
    static func open(
        shown: BridgeSyncShown = .fixtureSynced,
        storage: BridgeRecordedStorage = .fakeS3(keyId: keyId),
        accessKeyOutcome: BridgeAccessKeyOutcome = .saved(replaced: nil),
        openURL: @escaping @MainActor (URL) -> OpenURLAction.Result = { _ in
            .handled
        },
        withMainWindow: Bool = false,
        clock: ShownClock = ShownClock(),
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await openLibrary(
            shown: shown,
            storage: storage,
            accessKeyOutcome: accessKeyOutcome,
            openURL: openURL,
            withMainWindow: withMainWindow,
            clock: clock
        ) { settings in
            try settings.click(#require(try syncRow(settings)))
            try await settings.settled("the Sync page to open") {
                try settings.nodes().contains { $0.textWords == "Status" }
            }
            try await body(settings)
        }
    }

    /// The Library pane's Sync row, which names the sync status.
    static func syncRow(_ settings: SettingsInteractionWindow) throws
        -> AccessibilityTree.Node?
    {
        try settings.screen.element(startingWith: "Sync, ", as: .button)
    }
}

extension SyncPageInteractionTests {
    @Test("A countdown under the status counts down and lays out nothing")
    func aCountdownUnderTheStatusCountsDown() async throws {
        let until = Date(timeIntervalSinceReferenceDate: 0)
        let clock = ShownClock(until.addingTimeInterval(-9.9))
        var shown = BridgeSyncShown.fixtureOffline
        shown.cause = .message(
            message: BridgeMessage(
                key: "core.sync.cause.provider_wait",
                args: [
                    BridgeMessageArg(name: "provider", value: "Dropbox")
                ]
            ),
            countdown: BridgeCountdown(
                key: "core.sync.cause.provider_wait.countdown",
                until: until
            )
        )
        shown.lastSynced = nil
        try await Self.open(shown: shown, clock: clock) { settings in
            try settings.expectText("Resuming in 10 seconds.")
            try await settings.interact(.syncPage(.countDown)) {
                clock.now = until.addingTimeInterval(-8.9)
            } check: {
                try settings.expectText("Resuming in 9 seconds.")
            }
        }
    }
}
