import BaeKit
import BaeKitServices
import FakeCore
import SwiftUI
import XCTest

@testable import IosWelcome
@testable import baeAppTestSupport

/// The screen that restores a library over this iPhone's copy with the
/// person's current restore code, or finishes such a restore that stopped
/// partway, over a fake host that reads the codes the person enters.
///
/// Spec, §5.6, *Adding and removing* and *The S3 key*; §6.4; §11.6: each
/// view's work in an interaction stays within its budget.
final class RestoreOverInteractionTests: HostedTestCase {
    private typealias Fixture = WelcomeFlowFixture

    private static let libraryId = "library-1"
    private static let codeField = HostedQuery.field("Restore code")

    /// How often the screen called each of its two ways out.
    private final class Exits {
        var backs = 0
        var opened = 0
    }

    /// The screen for `entry`, with the form the app makes for it.
    @MainActor
    private func restoreOver(
        _ entry: BootstrapCodeForm.Entry = .restoreOver(libraryId: libraryId),
        over host: FakeBridgeHost
    ) async throws -> (HostedScreen, Exits) {
        let exits = Exits()
        let setup = host.librarySetup(
            deviceName: "iPhone",
            wiring: host.wiring(),
            bugReporter: BugReports(RecordingBugReporter())
        )
        let screen = try await HostedScreen.viewOnFakeHost(
            RestoreOverScreen(
                form: setup.bootstrapForm(entry: entry) { _, _ in exits.opened += 1 },
                title: "Restore this library",
                message: "Another device replaced your keys.",
                onBack: { exits.backs += 1 }
            ),
            over: host,
            for: self
        )
        return (screen, exits)
    }

    /// The screen with `code` typed into its field.
    @MainActor
    private func typed(
        _ code: String,
        over host: FakeBridgeHost
    ) async throws -> (HostedScreen, Exits) {
        let (screen, exits) = try await restoreOver(over: host)
        try await screen.type(code, into: Self.codeField)
        try await screen.untilSettled()
        return (screen, exits)
    }

    /// A host whose restore stays connecting, open to Cancel, until the test
    /// hands its call on.
    private static func restoringHost() -> FakeBridgeHost {
        let host = Fixture.host()
        host.bootstrapStates.change {
            $0 = [BridgeBootstrapState(status: .connecting, cancellable: true)]
        }
        host.bootstrapResult.change {
            $0 = .opened(library: OpenedLibrary(noHandle: OpenedLibrary.NoHandle()))
        }
        host.line.hold(call: "restoreReplacingDevice")
        return host
    }

    /// The screen once the person chose Restore on a code and the restore
    /// shows its Cancel.
    @MainActor
    private func running(over host: FakeBridgeHost) async throws -> (HostedScreen, Exits) {
        let (screen, exits) = try await typed(Fixture.restoreCode, over: host)
        try await screen.settledTap(.button("Restore"))
        _ = try await screen.element(.button("Cancel"))
        return (screen, exits)
    }

    @MainActor
    func testTypingACodeTurnsRestoreOn() async throws {
        let host = Fixture.host()
        let (screen, _) = try await restoreOver(over: host)
        let off = try await screen.element(.button("Restore"))
        XCTAssertFalse(off.isEnabled)
        try await screen.focusField(Self.codeField)
        try await screen.checkWork(.restoreOver(.typeCode)) {
            try await screen.type(Fixture.restoreCode)
        }
        let on = try await screen.element(.button("Restore"))
        XCTAssertTrue(on.isEnabled)
        let filled = try await screen.element(Self.codeField)
        XCTAssertEqual(filled.value?.filter { $0 != " " }, Fixture.restoreCode)
        XCTAssertEqual(host.line.calls.all.map(\.name), [])
    }

    @MainActor
    func testRestoreRunsTheRestoreOverThisCopy() async throws {
        let host = Self.restoringHost()
        let (screen, exits) = try await typed(Fixture.restoreCode, over: host)
        try await screen.checkWork(.restoreOver(.restore), activating: .button("Restore"))
        _ = try await screen.element(.button("Cancel"))
        try await screen.gone(Self.codeField)
        XCTAssertEqual(
            host.line.calls.all,
            [
                RecordedCall(
                    "restoreReplacingDevice",
                    "\(Self.libraryId), \(Fixture.restoreCode), no key"
                )
            ]
        )
        XCTAssertEqual(exits.opened, 0)
        host.line.handOnHeld(call: "restoreReplacingDevice")
        try await screen.untilSettled("the restored library to be handed to the app") {
            exits.opened == 1
        }
    }

    @MainActor
    func testRestoreOnACodeThatDoesNotReadSaysSo() async throws {
        let host = Fixture.host()
        let (screen, _) = try await typed("not a code", over: host)
        try await screen.checkWork(
            .restoreOver(.restoreUnreadableCode),
            activating: .button("Restore")
        )
        _ = try await screen.element(.text("Something went wrong with your settings."))
        _ = try await screen.element(Self.codeField)
        XCTAssertEqual(host.line.calls.all.map(\.name), [])
    }

    @MainActor
    func testTryAgainRunsARestoreThatDidNotReachTheComputer() async throws {
        let host = Self.restoringHost()
        host.line.release(call: "restoreReplacingDevice")
        host.bootstrapError.change {
            $0 = .Diagnostic(
                category: .storage(failure: .computerNotReached),
                detail: "no address answered"
            )
        }
        let (screen, _) = try await typed(Fixture.restoreCode, over: host)
        try await screen.settledTap(.button("Restore"))
        let notice = HostedQuery.any(
            containing: "The computer that keeps this library does not answer"
        )
        _ = try await screen.element(notice)
        XCTAssertNil(screen.find(.button("Restore")))

        host.line.hold(call: "restoreReplacingDevice")
        try await screen.checkWork(
            .unreachedComputer(.tryRestoreOverAgain),
            activating: .button("Try again")
        )
        XCTAssertNil(screen.find(notice))
        XCTAssertEqual(
            host.line.calls.all.map(\.name),
            ["restoreReplacingDevice", "restoreReplacingDevice"]
        )
    }

    @MainActor
    func testRestoreOnACodeWithoutAKeyAsksForTheS3Key() async throws {
        let host = Fixture.host()
        let (screen, _) = try await typed(Fixture.restoreCodeWithoutKey, over: host)
        try await screen.checkWork(.restoreOver(.askForKey), activating: .button("Restore"))
        _ = try await screen.element(.text("S3 key"))
        let add = try await screen.element(.button("Add"))
        XCTAssertFalse(add.isEnabled)
        XCTAssertEqual(host.line.calls.all.map(\.name), [])
    }

    /// The screen with the S3 key sheet up over its field.
    @MainActor
    private func askedForKey(over host: FakeBridgeHost) async throws -> HostedScreen {
        let (screen, _) = try await typed(Fixture.restoreCodeWithoutKey, over: host)
        try await screen.settledTap(.button("Restore"))
        _ = try await screen.element(.field("Access key ID"))
        return screen
    }

    @MainActor
    func testAddOnTheS3KeyRestoresWithTheTypedKey() async throws {
        let host = Self.restoringHost()
        let screen = try await askedForKey(over: host)
        try await screen.type("AKIAEXAMPLE", into: .field("Access key ID"))
        try await screen.type("secret", into: .field("Secret access key"))
        try await screen.untilSettled()
        try await screen.checkWork(.restoreOver(.addKey), activating: .button("Add"))
        _ = try await screen.element(.button("Cancel"))
        try await screen.gone(.field("Access key ID"))
        XCTAssertEqual(
            host.line.calls.all,
            [
                RecordedCall(
                    "restoreReplacingDevice",
                    "\(Self.libraryId), \(Fixture.restoreCodeWithoutKey), AKIAEXAMPLE"
                )
            ]
        )
    }

    @MainActor
    func testCancelOnTheS3KeyReturnsToTheCode() async throws {
        let host = Fixture.host()
        let screen = try await askedForKey(over: host)
        try await screen.checkWork(.restoreOver(.cancelKey), activating: .button("Cancel"))
        try await screen.gone(.field("Access key ID"))
        let restore = try await screen.element(.button("Restore"))
        XCTAssertTrue(restore.isEnabled)
        XCTAssertEqual(host.line.calls.all.map(\.name), [])
    }

    @MainActor
    func testASwipeThatClosesTheS3KeyReturnsToTheCode() async throws {
        let host = Fixture.host()
        let screen = try await askedForKey(over: host)
        try await screen.checkWork(.restoreOver(.swipeKeyAway)) {
            try await screen.swipeSheetAway()
        }
        try await screen.gone(.field("Access key ID"))
        let restore = try await screen.element(.button("Restore"))
        XCTAssertTrue(restore.isEnabled)
        XCTAssertEqual(host.line.calls.all.map(\.name), [])
    }

    @MainActor
    func testCancelStopsTheRunningRestore() async throws {
        let host = Self.restoringHost()
        let (screen, exits) = try await running(over: host)
        try await screen.checkWork(.restoreOver(.cancelRestore), activating: .button("Cancel"))
        _ = try await screen.element(Self.codeField)
        let restore = try await screen.element(.button("Restore"))
        XCTAssertTrue(restore.isEnabled)
        XCTAssertEqual(exits.opened, 0)
        XCTAssertEqual(exits.backs, 0)
    }

    /// Core's states reach the running restore without running the screen
    /// around it.
    @MainActor
    func testANewStateRedrawsTheRunningRestore() async throws {
        let host = Self.restoringHost()
        let (screen, _) = try await running(over: host)
        try await screen.checkWork(.restoreOver(.followRestore)) {
            host.moveBootstrap(to: BridgeBootstrapState(status: .registering, cancellable: true))
        }
        _ = try await screen.element(.text("Registering this device…"))
    }

    @MainActor
    func testBackLeavesTheScreen() async throws {
        let host = Fixture.host()
        let (screen, exits) = try await restoreOver(over: host)
        try await screen.checkWork(.restoreOver(.back), activating: .button("Back"))
        XCTAssertEqual(exits.backs, 1)
        XCTAssertEqual(host.line.calls.all.map(\.name), [])
    }

    @MainActor
    func testASwipeFromTheEdgeLeavesTheScreen() async throws {
        let host = Fixture.host()
        let (screen, exits) = try await restoreOver(over: host)
        try await screen.checkWork(.restoreOver(.backBySwipe)) {
            try await screen.swipeBack(screen.window.bounds.width * 0.9)
        }
        XCTAssertEqual(exits.backs, 1)
        XCTAssertEqual(host.line.calls.all.map(\.name), [])
    }

    /// Finishing begins as the screen shows. When it fails, the screen says
    /// why over the field for the person's current code, and does not begin
    /// again by itself.
    @MainActor
    func testAFinishThatFailsSaysWhyAndAsksForTheCode() async throws {
        let host = Fixture.host()
        host.bootstrapError.change {
            $0 = .Diagnostic(category: .network, detail: "no route to the bucket")
        }
        host.line.hold(call: "resumeReplacement")
        let (screen, exits) = try await restoreOver(
            .finishRestore(libraryId: Self.libraryId),
            over: host
        )
        try await screen.untilSettled("the finish to be under way") {
            host.line.calls.all.contains { $0.name == "resumeReplacement" }
        }
        try await screen.checkWork(.restoreOver(.failFinish)) {
            host.line.handOnHeld(call: "resumeReplacement")
        }
        _ = try await screen.element(.text("Could not reach the cloud. Check your connection."))
        _ = try await screen.element(Self.codeField)
        XCTAssertEqual(
            host.line.calls.all,
            [RecordedCall("resumeReplacement", Self.libraryId)]
        )
        XCTAssertEqual(exits.opened, 0)
    }
}
