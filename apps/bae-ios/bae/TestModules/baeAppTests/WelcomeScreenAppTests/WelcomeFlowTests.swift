import BaeKit
import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The welcome's flows over a fake host that reads the codes the person
/// enters: an invite, a pairing code and a restore code, and a restore from a
/// saved code.
///
/// Spec, §5.6, *Adding and removing*, *Adding a device by pairing* and *The
/// S3 key*.
final class WelcomeFlowTests: HostedTestCase {
    private typealias Fixture = WelcomeFlowFixture

    /// The welcome with `code` typed on the Enter code sheet.
    @MainActor
    private func codeSheet(
        _ code: String,
        host: FakeBridgeHost = Fixture.host(),
        onLibraryReady: @escaping @MainActor (OpenedLibrary, BridgeError?) -> Void = { _, _ in }
    ) async throws -> HostedScreen {
        let screen = try await HostedScreen.welcome(
            over: host,
            onLibraryReady: onLibraryReady,
            for: self
        )
        try await screen.settledTap(.button("Add library"))
        try await screen.settledTap(.button("Enter code"))
        try await screen.type(code)
        try await screen.untilSettled()
        return screen
    }

    @MainActor
    func testContinueOnAnInviteAsksThePersonsName() async throws {
        let screen = try await codeSheet(Fixture.inviteCode)
        try await screen.checkWork(.readInvite, activating: .button("Continue"))
        _ = try await screen.element(.text("You are invited to Household"))
        _ = try await screen.element(.text("Your name"))
        let nameField = HostedQuery.field("Your name")
        _ = try await screen.element(nameField)
        try await screen.type("Ines", into: nameField)
        try await screen.untilSettled()
        XCTAssertEqual(screen.find(nameField)?.value, "Ines")
    }

    @MainActor
    func testJoinShowsTheCodeToTellTheInviter() async throws {
        let host = Fixture.host()
        host.bootstrapStates.change { $0 = [Fixture.waiting] }
        host.line.hold(call: "joinWithInvite")
        host.bootstrapResult.change {
            $0 = .prepared(
                prepared: BridgePreparedLibrary(
                    library: OpenedLibrary(noHandle: OpenedLibrary.NoHandle()),
                    warning: nil
                )
            )
        }
        var opened = 0
        let screen = try await codeSheet(
            Fixture.inviteCode,
            host: host,
            onLibraryReady: { _, _ in opened += 1 }
        )
        try await screen.settledTap(.button("Continue"))
        try await screen.type("Ines")
        try await screen.untilSettled()
        try await screen.checkWork(.joinLibrary, activating: .button("Join"))
        _ = try await screen.element(.text("Tell Lena Torvell this code"))
        XCTAssertTrue(
            host.line.calls.all.contains(
                RecordedCall("joinWithInvite", "\(Fixture.inviteCode), Ines")
            )
        )
        // The inviter lets this iPhone in, and the welcome hands the library
        // to the app.
        XCTAssertEqual(opened, 0)
        host.line.handOnHeld(call: "joinWithInvite")
        try await screen.untilSettled("the joined library to be handed to the app") {
            opened == 1
        }
    }

    @MainActor
    func testOKOnAnEndedInviteReturnsToTheWelcome() async throws {
        let host = Fixture.host()
        host.bootstrapResult.change { $0 = .declined }
        let screen = try await codeSheet(Fixture.inviteCode, host: host)
        try await screen.settledTap(.button("Continue"))
        try await screen.type("Ines")
        try await screen.untilSettled()
        try await screen.settledTap(.button("Join"))
        _ = try await screen.element(.text("Ask Lena Torvell for a new one."))
        try await screen.checkWork(.acknowledgeEndedInvite, activating: .button("OK"))
        _ = try await screen.element(.button("Add library"))
    }

    @MainActor
    func testContinueOnAPairingCodeShowsTheCodeToCheck() async throws {
        let host = Fixture.host()
        host.bootstrapStates.change { $0 = [Fixture.waiting] }
        host.line.hold(call: "joinWithPairing")
        let screen = try await codeSheet(Fixture.pairingCode, host: host)
        try await screen.checkWork(.readPairingCode, activating: .button("Continue"))
        _ = try await screen.element(.text("Check that your other device shows this code"))
        XCTAssertTrue(
            host.line.calls.all.contains(RecordedCall("joinWithPairing", Fixture.pairingCode))
        )
    }

    @MainActor
    func testContinueOnARestoreCodeRestoresTheLibrary() async throws {
        let host = Fixture.host()
        host.bootstrapResult.change {
            $0 = .prepared(
                prepared: BridgePreparedLibrary(
                    library: OpenedLibrary(noHandle: OpenedLibrary.NoHandle()),
                    warning: nil
                )
            )
        }
        host.bootstrapStates.change {
            $0 = [BridgeBootstrapState(status: .connecting, cancellable: true)]
        }
        host.line.hold(call: "restoreFromCode")
        var opened = 0
        let screen = try await codeSheet(
            Fixture.restoreCode,
            host: host,
            onLibraryReady: { _, _ in opened += 1 }
        )
        try await screen.checkWork(.restoreFromCode, activating: .button("Continue"))
        _ = try await screen.element(.button("Cancel"))
        try await screen.gone(.field("Restore code or invite"))
        XCTAssertEqual(opened, 0)
        host.line.handOnHeld(call: "restoreFromCode")
        try await screen.untilSettled("the restored library to be handed to the app") {
            opened == 1
        }
        XCTAssertTrue(
            host.line.calls.all.contains(
                RecordedCall("restoreFromCode", "\(Fixture.restoreCode), no key")
            )
        )
    }

    @MainActor
    func testContinueOnARestoreCodeWithoutAKeyAsksForTheS3Key() async throws {
        let screen = try await codeSheet(Fixture.restoreCodeWithoutKey)
        try await screen.checkWork(.readRestoreCodeWithoutKey, activating: .button("Continue"))
        _ = try await screen.element(.text("S3 key"))
        _ = try await screen.element(.field("Access key ID"))
        let add = try await screen.element(.button("Add"))
        XCTAssertFalse(add.isEnabled)
    }

    @MainActor
    func testAddOnTheS3KeyRestoresWithTheTypedKey() async throws {
        let host = Fixture.host()
        host.line.hold(call: "restoreFromCode")
        let screen = try await codeSheet(Fixture.restoreCodeWithoutKey, host: host)
        try await screen.settledTap(.button("Continue"))
        try await screen.type("AKIAEXAMPLE", into: .field("Access key ID"))
        try await screen.type("secret", into: .field("Secret access key"))
        try await screen.untilSettled()
        try await screen.checkWork(.addS3Key, activating: .button("Add"))
        try await screen.gone(.field("Access key ID"))
        XCTAssertTrue(
            host.line.calls.all.contains(
                RecordedCall(
                    "restoreFromCode",
                    "\(Fixture.restoreCodeWithoutKey), AKIAEXAMPLE"
                )
            )
        )
    }
}

// MARK: - A saved code

extension WelcomeFlowTests {
    @MainActor
    private func savedCodes() async throws -> (HostedScreen, FakeBridgeHost) {
        let host = Fixture.host(savedCodes: [.readable(code: FakeSavedRestoreCode())])
        let screen = try await HostedScreen.welcome(over: host, for: self)
        try await screen.untilSettled("the saved code to show") {
            screen.find(.button(starting: "Studio")) != nil
        }
        return (screen, host)
    }

    @MainActor
    func testATapOnASavedCodeRestoresItsLibrary() async throws {
        let (screen, host) = try await savedCodes()
        host.line.hold(call: "restoreFromSavedCode")
        try await screen.checkWork(.restoreSavedCode, activating: .button(starting: "Studio"))
        XCTAssertTrue(
            host.line.calls.all.contains(RecordedCall("restoreFromSavedCode", "library-9"))
        )
        XCTAssertNil(screen.find(.button("Add library")))
    }

    @MainActor
    func testDeleteOnASavedCodeAsksFirst() async throws {
        let (screen, host) = try await savedCodes()
        try await screen.tap(.button("Options for Studio"))
        let delete = try await screen.element(.button("Delete…"))
        try await screen.checkWork(.askToDeleteSavedCode) {
            try await screen.activate(delete)
        }
        _ = try await screen.element(.text("Delete this restore code?"))
        XCTAssertFalse(host.line.calls.all.contains { $0.name == "forgetSavedRestoreCode" })
    }

    @MainActor
    func testConfirmingDeleteRemovesTheSavedCode() async throws {
        let (screen, host) = try await savedCodes()
        try await screen.tap(.button("Options for Studio"))
        try await screen.tap(.button("Delete…"))
        try await screen.untilSettled("the question to show") {
            screen.find(.button("Delete")) != nil
        }
        try await screen.checkWork(.deleteSavedCode, activating: .button("Delete"))
        try await screen.gone(.button(starting: "Studio"))
        XCTAssertTrue(
            host.line.calls.all.contains(RecordedCall("forgetSavedRestoreCode", "library-9"))
        )
    }
}

// MARK: - A library's row

extension WelcomeFlowTests {
    @MainActor
    private func practiceRow() async throws -> (HostedScreen, FakeBridgeHost) {
        let host = Fixture.host(
            libraries: [
                .fake(
                    id: "welcome-library",
                    name: "Practice",
                    state: .openable(storage: Fixture.location)
                )
            ]
        )
        let screen = try await HostedScreen.welcome(over: host, for: self)
        try await screen.untilSettled("the library to show") {
            screen.find(.button(starting: "Practice")) != nil
        }
        try await screen.tap(.button("Options for Practice"))
        return (screen, host)
    }

    @MainActor
    func testDetailsOnALibraryRowShowsItsStorage() async throws {
        let (screen, host) = try await practiceRow()
        let details = try await screen.element(.button("Details…"))
        try await screen.checkWork(.welcomeLibrary(.openDetails)) {
            try await screen.activate(details)
        }
        _ = try await screen.element(.text("Provider"))
        _ = try await screen.element(.text("Bucket"))
        XCTAssertTrue(
            host.line.calls.all.contains(RecordedCall("libraryStanding", "welcome-library"))
        )
    }

    @MainActor
    func testRemoveOnALibraryRowAsksBeforeRemovingIt() async throws {
        let (screen, host) = try await practiceRow()
        let remove = try await screen.element(.button("Remove…"))
        try await screen.checkWork(.welcomeLibrary(.askToRemove)) {
            try await screen.activate(remove)
        }
        _ = try await screen.element(.text("Remove Practice from this iPhone?"))
        XCTAssertFalse(host.line.calls.all.contains { $0.name == "removeClosedLibrary" })
    }

    @MainActor
    func testConfirmingTheRemovalTakesTheLibraryOffTheWelcome() async throws {
        let (screen, host) = try await practiceRow()
        try await screen.tap(.button("Remove…"))
        try await screen.untilSettled("the question to show") {
            screen.find(.button("Remove")) != nil
        }
        // The removal is held while the question goes and the rows dim, so
        // both happen before the library leaves the list, on every run.
        host.line.hold(call: "removeClosedLibrary")
        let confirm = try await screen.element(.button("Remove"))
        try await screen.checkWork(.welcomeLibrary(.remove)) {
            try await screen.activate(confirm)
            try await screen.untilSettled("the removal to be under way")
            host.line.handOnHeld(call: "removeClosedLibrary")
        }
        try await screen.gone(.button(starting: "Practice"))
        XCTAssertTrue(
            host.line.calls.all.contains(RecordedCall("removeClosedLibrary", "welcome-library"))
        )
    }
}

// MARK: - A request that leaves no join

extension WelcomeFlowTests {
    @MainActor
    func testARequestThatLeavesNoJoinUnderWaySaysSomethingWentWrong() async throws {
        let host = Fixture.host()
        host.bootstrapError.change {
            $0 = .Diagnostic(
                category: .internal,
                detail: "the sent request left no unfinished join"
            )
        }
        let screen = try await codeSheet(Fixture.inviteCode, host: host)
        try await screen.settledTap(.button("Continue"))
        try await screen.type("Ines")
        try await screen.untilSettled()
        let before = host.line.calls.all.count
        try await screen.checkWork(.joinLeavingNoJoinUnderWay, activating: .button("Join"))
        _ = try await screen.element(.text("Something went wrong."))
        XCTAssertEqual(
            Array(host.line.calls.all.dropFirst(before)),
            [RecordedCall("joinWithInvite", "\(Fixture.inviteCode), Ines")]
        )
    }
}
