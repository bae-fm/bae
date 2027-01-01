import BaeKit
import BaeKitServices
import FakeCore
import ShownClock
import XCTest

@testable import baeAppTestSupport

/// The Sync page over a fake core that gives the library S3 storage and a sync
/// status. Each test performs one interaction as the person does, waits until
/// the app has settled, reads the budget check before it reads the window's
/// accessibility tree, then checks what the screen shows and which call the
/// screen made.
///
/// Spec, §6.4 The Sync page; §6.2 Replacing the S3 key; the restore code's
/// Show code and Copy (§5); §11.6: each view's work in an interaction stays
/// within its budget.
@MainActor
final class SyncInteractionTests: HostedTestCase {
    func testTappingSyncOnTheLibraryPageOpensTheSyncPageWithItsStatusAndCloudHome() async throws {
        let sync = try await SyncFixture.open(for: self, onSyncPage: false)
        let screen = sync.screen
        let row = try await screen.element(.button(starting: "Sync"))
        let over = try await screen.performing(
            .openSyncPage,
            settling: "the Sync page to show its cloud home and its restore code",
            until: {
                screen.find(.button("Replace key")) != nil
                    && screen.find(.button("Show code")) != nil
            }
        ) {
            try await screen.activate(row)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await screen.element(.any(starting: "Synced"))
    }

    func testTappingTheStatusFixRetriesSyncNow() async throws {
        let sync = try await SyncFixture.open(
            for: self,
            shown: SyncFixture.offline(fix: .retryNow)
        )
        let screen = sync.screen
        let fix = try await screen.element(.button(containing: "Retry"))
        let over = try await screen.performing(
            .retrySyncNow,
            settling: "the call to reach the core",
            until: { sync.calls.contains("retryNow") }
        ) {
            try await screen.activate(fix)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    func testOpenSettingsOpensBaesSettings() async throws {
        var opened: [URL] = []
        let sync = try await SyncFixture.open(
            for: self,
            shown: SyncFixture.offline(fix: .turnOnLocalNetwork),
            openURL: { opened.append($0) }
        )
        let screen = sync.screen
        let fix = try await screen.element(.button("Open Settings"))
        let over = try await screen.performing(
            .openSettingsFromSync,
            settling: "the settings to open",
            until: { !opened.isEmpty }
        ) {
            try await screen.activate(fix)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(opened.map(\.absoluteString), [UIApplication.openSettingsURLString])
    }

    func testAReconnectThatFailsAfterLeavingTheSyncPageShowsAnAlert() async throws {
        let sync = try await SyncFixture.open(
            for: self,
            shown: SyncFixture.offline(fix: .reconnect)
        )
        let screen = sync.screen
        let refusal = BridgeError.Diagnostic(category: .config, detail: "Test reconnect refusal")
        sync.library.handle.fakeSync.reconnectError.change { $0 = refusal }
        sync.library.line.hold(call: "reconnectSync")
        let reconnect = try await screen.element(.button("Reconnect"))
        let back = try await screen.element(.button("Library"))
        let over = try await screen.performing(
            .leaveSyncPageWhileReconnecting,
            settling: "the failed reconnect to show"
        ) {
            try await screen.activate(reconnect)
            try await screen.untilSettled("the reconnect to be asked for") {
                sync.calls.contains("reconnectSync")
            }
            try await screen.activate(back)
            try await screen.untilSettled("the Sync page to close")
            XCTAssertTrue(
                sync.library.line.handOnHeld(call: "reconnectSync"),
                "Leaving the page ended the reconnect"
            )
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let line = try XCTUnwrap(DisplayError(refusal)).line
        _ = try await screen.element(.any(containing: "Could not reconnect sync: \(line)"))
    }

    func testAReconnectThatFailsOnTheSyncPageShowsItsCauseThere() async throws {
        let sync = try await SyncFixture.open(
            for: self,
            shown: SyncFixture.offline(fix: .reconnect)
        )
        let screen = sync.screen
        let refusal = BridgeError.Diagnostic(category: .config, detail: "Test reconnect refusal")
        sync.library.handle.fakeSync.reconnectError.change { $0 = refusal }
        let reconnect = try await screen.element(.button("Reconnect"))
        let line = try XCTUnwrap(DisplayError(refusal)).line
        let over = try await screen.performing(
            .failReconnectOnSyncPage,
            settling: "the failure to show on the page",
            until: { screen.find(.text(line)) != nil }
        ) {
            try await screen.activate(reconnect)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(sync.calls.contains("reconnectSync"))
    }

    func testACountdownUnderTheStatusCountsDownAndLaysOutNothing() async throws {
        let until = Date(timeIntervalSinceReferenceDate: 0)
        let clock = ShownClock(until.addingTimeInterval(-9.9))
        var shown = BridgeSyncShown.fixtureOffline
        shown.cause = .message(
            message: BridgeMessage(
                key: "core.sync.cause.provider_wait",
                args: [BridgeMessageArg(name: "provider", value: "Dropbox")]
            ),
            countdown: BridgeCountdown(
                key: "core.sync.cause.provider_wait.countdown",
                until: until
            )
        )
        shown.lastSynced = nil
        let sync = try await SyncFixture.open(for: self, shown: shown, clock: clock)
        let screen = sync.screen
        // The status row is one element, which reads the line with the rest.
        let status = try await screen.element(.any(containing: "Resuming in 10 seconds."))
        XCTAssertTrue(status.label.contains(shown.statusLine), status.label)
        XCTAssertTrue(status.traits.contains(.staticText), "\(status.traits.rawValue)")
        XCTAssertTrue(status.traits.contains(.updatesFrequently), "\(status.traits.rawValue)")
        let over = try await screen.performing(
            .countDown,
            settling: "the countdown to reach 9 seconds",
            until: { screen.find(.any(containing: "Resuming in 9 seconds.")) != nil }
        ) {
            clock.now = until.addingTimeInterval(-8.9)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    func testTappingSignInToS3OpensTheKeySheet() async throws {
        let sync = try await SyncFixture.open(
            for: self,
            shown: SyncFixture.offline(fix: .enterAccessKey)
        )
        let screen = sync.screen
        let fix = try await screen.element(.button("Sign in to S3"))
        let over = try await screen.performing(
            .openS3KeySheetFromSignIn,
            settling: "the S3 key sheet to show",
            until: { screen.find(.text("S3 key")) != nil }
        ) {
            try await screen.activate(fix)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let save = try await screen.element(.button("Save"))
        XCTAssertFalse(save.isEnabled)
    }

    func testTappingReplaceKeyOpensTheKeySheetWithSaveOff() async throws {
        let sync = try await SyncFixture.open(for: self)
        let screen = sync.screen
        let replace = try await screen.element(.button("Replace key"))
        let over = try await screen.performing(
            .openS3KeySheet,
            settling: "the S3 key sheet to show",
            until: { screen.find(.text("S3 key")) != nil }
        ) {
            try await screen.activate(replace)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let save = try await screen.element(.button("Save"))
        XCTAssertFalse(save.isEnabled)
    }

    func testTypingBothFieldsTurnsSaveOnAndSavingChecksTheKeyAndShowsTheOldKey() async throws {
        let sync = try await SyncFixture.open(for: self)
        let screen = sync.screen
        try await screen.tap(.button("Replace key"))
        _ = try await screen.element(.text("S3 key"))
        sync.library.handle.fakeSync.accessKeyOutcome = .saved(replaced: SyncFixture.keyId)
        let over = try await screen.performing(
            .replaceS3Key,
            settling: "the page to say the key was saved",
            until: { screen.find(.text("S3 key")) == nil }
        ) {
            try await screen.type("AKIANEWKEY", into: .field("Access key ID"))
            let save = try await screen.element(.button("Save"))
            XCTAssertFalse(save.isEnabled, "Save stays off until both fields hold text")
            try await screen.type("secret-text", into: .field("Secret access key"))
            try await screen.untilSettled("Save to turn on") {
                screen.find(.button("Save"))?.isEnabled == true
            }
            try await screen.tap(.button("Save"))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertTrue(
            sync.calls.contains("useAccessKey(AKIANEWKEY, secret-text)"),
            "\(sync.calls)"
        )
    }

    func testTappingShowCodeShowsTheWholeCodeAndHideMasksItAgain() async throws {
        let sync = try await SyncFixture.open(for: self)
        let screen = sync.screen
        let show = try await screen.element(.button("Show code"))
        let over = try await screen.performing(
            .showRestoreCode,
            settling: "the restore code to show",
            until: { screen.find(.button("Hide")) != nil }
        ) {
            try await screen.activate(show)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await screen.element(.any(containing: BridgeRestoreCodeShare.fake.code))
    }

    func testTheSyncPageNamesTheComputerThatKeepsTheLibrary() async throws {
        let computer = "Study Mac"
        let location = BridgeStorageLocation.ownComputer(computer: computer)
        let sync = try await SyncFixture.open(
            for: self,
            recordedStorage: BridgeRecordedStorage(location: location, access: nil),
            cloudHome: .keptOn(computer: computer, route: .localNetwork)
        )
        let screen = sync.screen
        _ = try await screen.element(.any(containing: "Kept on \(computer)"))
        _ = try await screen.element(.any(containing: "On your local network"))
        _ = try await screen.element(
            .any(containing: "It cannot bring the library back if you lose \(computer).")
        )
        XCTAssertNil(screen.find(.button("Replace key")))

        // The computer stops answering, and the page says so.
        var shown = BridgeSyncShown.fixtureOffline
        shown.cause = .computerNotReached(computer: computer, since: nil, unsentChanges: false)
        shown.fix = .retryNow
        sync.library.handle.deliverSyncStatus(
            BridgeSyncStatusSnapshot(
                shown: shown,
                setupRunning: false,
                cloudHome: .keptOn(computer: computer, route: nil),
                undoneSetup: nil
            )
        )
        try await screen.untilSettled("the page to offer to retry") {
            screen.find(.button(containing: "Retry")) != nil
        }
        XCTAssertNil(screen.find(.any(containing: "On your local network")))
        XCTAssertNil(screen.find(.any(containing: "Kept on \(computer)")))
    }
}

/// A library over the fake core with the Sync page open: S3 storage unless a
/// test names another, a synced status and a restore code.
@MainActor
struct SyncFixture {
    static let keyId = "AKIAFAKEKEY"

    let library: FakeLibrary
    let screen: HostedScreen

    var calls: PlayerFixture.Calls {
        PlayerFixture.Calls(all: library.line.calls.all.map(\.description))
    }

    /// A status that says sync is offline and offers `fix`.
    static func offline(fix: BridgeSyncFix) -> BridgeSyncShown {
        var shown = BridgeSyncShown.fixtureOffline
        shown.fix = fix
        return shown
    }

    static func open(
        for test: HostedTestCase,
        shown: BridgeSyncShown = .fixtureSynced,
        recordedStorage: BridgeRecordedStorage = .fakeS3(keyId: keyId),
        cloudHome: BridgeCloudHome = .recorded(location: .fakeS3),
        onSyncPage: Bool = true,
        openURL: (@MainActor (URL) -> Void)? = nil,
        clock: ShownClock? = nil
    ) async throws -> SyncFixture {
        let library = FakeLibrary(recordedStorage: recordedStorage, restoreCode: .fake)
        let settings = library.handle.fakeSettings
        settings.libraryName = SettingsFixture.libraryName
        settings.ratingSystems = .fake(canChange: true)
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Twelve Discs, Wilder Fenn",
            openURL: openURL,
            clock: clock,
            for: test
        )
        settings.deliverMembership(BridgeMembership(members: [], selfIsAdmin: true))
        library.handle.deliverSyncStatus(
            BridgeSyncStatusSnapshot(
                shown: shown,
                setupRunning: false,
                cloudHome: cloudHome,
                undoneSetup: nil
            )
        )
        try await screen.tap(.button("More"))
        try await screen.tap(.button("Settings"))
        try await screen.tap(.button(starting: "Library"))
        // The page shows its Sync row before its name and ratings arrive. A
        // test that left the page then would have their first answers draw it
        // during the interaction.
        try await screen.wait(for: "the Library page to ask for its name and ratings") {
            let asked = library.line.openReads.map(\.subscription.name)
            return asked.contains("LibraryNameSubscription")
                && asked.contains("RatingSystemsSubscription")
        }
        try await screen.untilSettled("the Library page to show its name and ratings") {
            screen.find(.any(containing: SettingsFixture.libraryName)) != nil
                && screen.find(.any(containing: "Applies to everyone in this library")) != nil
        }
        if onSyncPage {
            try await screen.tap(.button(starting: "Sync"))
            try await screen.untilSettled("the Sync page to show its restore code") {
                screen.find(.button("Show code")) != nil
            }
        }
        return SyncFixture(library: library, screen: screen)
    }
}
