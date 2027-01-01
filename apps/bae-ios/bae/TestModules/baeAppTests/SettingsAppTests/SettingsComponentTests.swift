import BaeKit
import BaeKitServices
import FakeCore
import SwiftUI
import Synchronization
import WorkBudgetTable
import XCTest

@testable import baeAppTestSupport
@testable import IosComponents
@testable import IosServices
@testable import IosSession
@testable import IosSettings
@testable import IosSync
@testable import ShotsHarness

/// Settings components in a test window with a fake host.
final class SettingsComponentTests: HostedTestCase {
    @MainActor
    func testPageScrollAnchorWithoutScrollViewLeavesTitleInactive() async throws {
        let scroll = IosPageScroll()
        let messages = SessionMessages()
        let reporter = PageScrollBugReporter()
        let screen = try await HostedScreen.viewOnFakeHost(
            Text("Page header")
                .background { IosPageScrollAnchor(scroll: scroll) }
                .environment(messages)
                .environment(BugReports(reporter)),
            for: self
        )
        try await screen.wait(for: "the layout failure") {
            messages.shown != nil
        }
        guard case .failure(let error, _) = messages.shown else {
            return XCTFail("The layout fault did not show as a failure")
        }
        XCTAssertEqual(error.line, "Something went wrong.")
        XCTAssertTrue(error.isBug)
        XCTAssertEqual(
            error.detail,
            "attach the page's scroll view: the scroll anchor has no scroll view ancestor"
        )
        _ = try await screen.element(.text("Page header"))
        XCTAssertTrue(reporter.didReport)
        XCTAssertNil(scroll.scrollView)
        XCTAssertEqual(scroll.strength, 0)
    }

    /// A signed-out state's line says what signing in takes: an iPhone signs
    /// in from bae where it holds no sign-in, and in Settings where iCloud
    /// refuses the account, and an S3 library has no sign-in.
    @MainActor
    func testASignOutSaysWhereToSignIn() {
        let line = { (cause: BridgeSyncCause) in
            var shown = BridgeSyncShown.fixtureOffline
            shown.cause = cause
            return shown.iosCauseLine(now: .now)
        }
        XCTAssertEqual(
            line(.iCloudAccountRefused),
            "Sign in to iCloud in Settings to keep syncing."
        )
        XCTAssertEqual(
            line(.signedOut(provider: .cloudKit)),
            "Your changes stay on this device until you sign in to iCloud again."
        )
        XCTAssertEqual(
            line(.signedOut(provider: .dropbox)),
            "Your changes stay on this device until you sign in to Dropbox again."
        )
        XCTAssertEqual(
            line(.signedOut(provider: .s3)),
            "Your changes stay on this device."
        )
    }

    /// The causes that name the device are worded for an iPhone.
    @MainActor
    func testDeviceCausesAreWordedForTheDevice() {
        let line = { (cause: BridgeSyncCause) in
            var shown = BridgeSyncShown.fixtureOffline
            shown.cause = cause
            return shown.iosCauseLine(now: .now)
        }
        XCTAssertEqual(
            line(.noAccess(provider: .cloudKit)),
            "This device can no longer reach the library in iCloud. Ask the person who shared it to give you access again."
        )
        XCTAssertEqual(
            line(.noAccess(provider: .s3)),
            "This device can no longer reach the library in S3 storage. Ask the person who shared it to give you access again."
        )
        XCTAssertEqual(
            line(.clockWrong),
            "The storage service refuses this device’s requests because its clock is off. Set the date and time automatically in Settings."
        )
        XCTAssertEqual(
            line(.removed(removal: .device)),
            "An admin removed this device from the library, so it no longer syncs. To reconnect, add this device from one of your other devices."
        )
        XCTAssertEqual(
            line(.removed(removal: .member)),
            "An admin removed you from the library, so this device no longer syncs. To reconnect, ask an admin to re-add you."
        )
        XCTAssertEqual(
            line(.deviceKeysUnreadable),
            "bae could not read its saved keys on this device. Restart bae."
        )
        XCTAssertEqual(
            line(.awaitingFreshCopy),
            "This device needs a fresh copy of the library from your other devices, so nothing comes in or goes out. Open bae on one of them so it can save one."
        )
        XCTAssertEqual(
            line(.offline(unsentChanges: false)),
            "Syncing resumes when this device reconnects."
        )
        XCTAssertEqual(
            line(.offline(unsentChanges: true)),
            "Syncing resumes when this device reconnects. Your changes stay here until then."
        )
        XCTAssertEqual(
            line(.localNetworkOff(computer: "Ana’s Mac")),
            "bae cannot look for Ana’s Mac on your local network. Turn on Local Network for bae in Settings."
        )
        XCTAssertEqual(
            line(
                .computerNotReached(computer: "Ana’s Mac", since: nil, unsentChanges: false)
            ),
            "Ana’s Mac does not answer. Check that it is awake and that this library is open there in bae. Until it answers, this device plays what it has."
        )
    }

    /// The reset's question says what the reset costs, so the page's line is
    /// where an iPhone says why sync stopped.
    @MainActor
    func testAReplacedDeviceSaysWhyItNeedsAReset() {
        var shown = BridgeSyncShown.fixtureOffline
        shown.cause = .deviceReplaced
        XCTAssertEqual(
            shown.iosCauseLine(now: .now),
            "Another copy of bae replaced this device in the library."
        )
    }

    @MainActor
    func testMoreMenuFitsTheRowsMinimumHeight() async throws {
        var rowHeight: CGFloat?
        let screen = try await HostedScreen.viewOnFakeHost(
            IosList {
                IosRow(Text("Storage")) {
                    IosMoreMenu {
                        Button("Details") {}
                    }
                }
                .onGeometryChange(for: CGFloat.self) {
                    $0.size.height
                } action: {
                    rowHeight = $0
                }
            },
            for: self
        )
        let menu = try await screen.element(.button("More"))
        XCTAssertEqual(try XCTUnwrap(rowHeight), ThemeSize.hitTarget, accuracy: 1)
        XCTAssertEqual(menu.frame.height, ThemeSize.hitTarget, accuracy: 1)
    }

    @MainActor
    func testARowValueTakesItsWidthBesideShortWords() async throws {
        let value = "Signed out of Dropbox"
        var ownWidth: CGFloat?
        let screen = try await HostedScreen.viewOnFakeHost(
            VStack {
                IosList {
                    IosRow(Text("Account"), value: Text(verbatim: value))
                }
                // The value alone, at the width it takes uncut.
                Text(verbatim: value)
                    .themeText(.body)
                    .fixedSize()
                    .accessibilityHidden(true)
                    .onGeometryChange(for: CGFloat.self) {
                        $0.size.width
                    } action: {
                        ownWidth = $0
                    }
            },
            for: self
        )
        let shown = try await screen.element(.text(value))
        XCTAssertEqual(shown.frame.width, try XCTUnwrap(ownWidth), accuracy: 1)
    }

    /// A receiver states its own model, with no length limit.
    @MainActor
    func testALongReceiverModelShowsWholeInItsDetails() async throws {
        let model =
            "Bluewater Reference Network Audio Player and Streaming Amplifier, Second Edition"
        let screen = try await HostedScreen.fakeSheet(
            ReceiverDetailsSheet(
                receiver: BridgeCastReceiver(
                    id: "receiver",
                    name: "Test Room",
                    kind: .cast,
                    model: model,
                    address: "192.0.2.27",
                    takesVolume: true
                )
            ),
            in: FakeLibrary(),
            for: self
        )
        try await screen.untilSettled("the details sheet to show")
        let name = try await screen.element(.text("Model"))
        let shown = try await screen.element(.text(model))
        // A value that fits on one line, ending at the rows' edge.
        let type = try await screen.element(.text("Chromecast"))
        XCTAssertGreaterThanOrEqual(shown.frame.minX, name.frame.maxX)
        XCTAssertLessThanOrEqual(shown.frame.maxX, type.frame.maxX + 1)
        // Inside the width, only a value on more than one line shows the
        // whole model.
        XCTAssertGreaterThan(shown.frame.height, type.frame.height)
    }

    @MainActor
    func testARenameThatFailsWhileClosingShowsAnAlert() async throws {
        try await assertRenameFailureShowsAlert { screen in
            try await screen.tap(.button("Cancel"))
        }
    }

    @MainActor
    func testARenameThatFailsAfterSystemDismissalShowsAnAlert() async throws {
        try await assertRenameFailureShowsAlert { screen in
            try await screen.swipeSheetAway()
        }
    }

    @MainActor
    private func assertRenameFailureShowsAlert(
        dismiss: (HostedScreen) async throws -> Void
    ) async throws {
        let library = FakeLibrary()
        let answers = library.line
        answers.hold(call: "rename")
        let screen = try await HostedScreen.fakeSheet(
            FailingRenameSheet(answers: answers),
            in: library,
            for: self
        )
        try await screen.untilSettled("the name sheet to show")
        try await screen.tap(.button("Save"))
        try await Wait.until { answers.calls.all.contains { $0.name == "rename" } }
        screen.work.startInteraction()

        try await dismiss(screen)
        XCTAssertTrue(answers.handOnHeld(call: "rename"))
        try await screen.untilSettled("the rename alert to settle")
        XCTAssertEqual(
            answers.calls.all.filter { $0.name == "rename" },
            [RecordedCall("rename", "Name")]
        )
        XCTAssertNil(screen.find(.button("Save")), "The name sheet should close.")
        XCTAssertNotNil(
            screen.find(.text(FailingRenameSheet.alertPrefix + FailingRenameSheet.failureLine)),
            "The alert should say what was not saved, then why."
        )
        XCTAssertNotNil(screen.find(.button("OK")), "The alert should offer OK.")
        XCTAssertEqual(WorkBudgets.overDefaultBudget(counter: screen.work), [])
    }
}

private final class PageScrollBugReporter: BridgeBugReporter {
    private let reported = Mutex(false)

    var didReport: Bool {
        reported.withLock { $0 }
    }

    func report(operation _: String, detail _: String, fields _: [BridgeErrorField]) {
        reported.withLock { $0 = true }
    }

    func reportPanic(
        operation: String,
        detail: String,
        addresses _: [UInt64]
    ) {
        report(operation: operation, detail: detail, fields: [])
    }
}

/// The name sheet over a write that fails once the test hands its answer on.
private struct FailingRenameSheet: View {
    nonisolated static let failureLine = "The profile write failed."
    nonisolated static let alertPrefix = "Not saved: "

    private struct Failure: LocalizedError {
        let errorDescription: String?
    }

    let answers: OwedAnswers

    var body: some View {
        IosNameSheet(
            Text("Your name"),
            action: Text("Save"),
            current: " Name ",
            placeholder: Text("Name"),
            label: Text("Name"),
            onSave: { name in
                try await answers.call("rename", name) {
                    throw Failure(errorDescription: Self.failureLine)
                }
            },
            onFailure: { _ in },
            alertLine: { "\(Self.alertPrefix)\($0)" }
        ) {
            EmptyView()
        }
    }
}
