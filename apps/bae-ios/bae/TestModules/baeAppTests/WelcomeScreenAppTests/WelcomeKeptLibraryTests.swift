import BaeKit
import FakeCore
import UIKit
import XCTest

@testable import baeAppTestSupport

/// The welcome over a library that a computer keeps, over a fake host, while
/// that computer does not answer.
///
/// Spec, §6.5.
@MainActor
final class WelcomeKeptLibraryTests: HostedTestCase {
    private typealias Fixture = WelcomeFlowFixture

    private static let notReached = "The computer that keeps this library does not answer"
    private static let localNetworkOff = "bae cannot use your local network"
    private static let computerNotReached = BridgeError.Diagnostic(
        category: .storage(failure: .computerNotReached),
        detail: "no address answered"
    )
    private static let connecting = BridgeBootstrapState(status: .connecting, cancellable: true)

    /// A host whose restores do not reach the computer, while iOS refuses bae
    /// the local network when `localNetworkRefused`.
    private func unreachedHost(
        localNetworkRefused: Bool = false,
        savedCodes: [BridgeSavedRestoreEntry] = []
    ) -> FakeBridgeHost {
        let host = Fixture.host(savedCodes: savedCodes)
        host.localNetworkRefused.change { $0 = localNetworkRefused }
        host.bootstrapError.change { $0 = Self.computerNotReached }
        return host
    }

    /// The welcome once `code` was typed on the Enter code sheet and Continue
    /// tapped. `openURL` opens the addresses that the screen opens.
    private func continued(
        _ code: String,
        over host: FakeBridgeHost,
        openURL: (@MainActor (URL) -> Void)? = nil
    ) async throws -> HostedScreen {
        let screen = try await HostedScreen.welcome(over: host, openURL: openURL, for: self)
        try await screen.settledTap(.button("Add library"))
        try await screen.settledTap(.button("Enter code"))
        try await screen.type(code)
        try await screen.untilSettled()
        try await screen.settledTap(.button("Continue"))
        return screen
    }

    private func calls(_ name: String, on host: FakeBridgeHost) -> [RecordedCall] {
        host.line.calls.all.filter { $0.name == name }
    }

    func testTheCodeStaysWhileTheComputerDoesNotAnswer() async throws {
        let host = Fixture.host()
        host.bootstrapStates.change { $0 = [Fixture.waiting] }
        host.line.hold(call: "joinWithInvite")
        let screen = try await continued(Fixture.inviteCode, over: host)
        try await screen.type("Ines")
        try await screen.untilSettled()
        try await screen.settledTap(.button("Join"))
        _ = try await screen.element(.text("Tell \(Fixture.inviter) this code"))
        XCTAssertNil(screen.find(.any(containing: Self.notReached)))

        var unanswered = Fixture.waiting
        unanswered.unanswered = true
        try await screen.checkWork(.unreachedComputer(.followJoin)) {
            host.moveBootstrap(to: unanswered)
        }
        _ = try await screen.element(.any(containing: Self.notReached))
        _ = try await screen.element(.any(containing: "bae keeps trying."))
        _ = try await screen.element(.any(containing: Fixture.confirmation))

        host.moveBootstrap(to: Fixture.waiting)
        try await screen.untilSettled("the notice to go") {
            screen.find(.any(containing: Self.notReached)) == nil
        }
        _ = try await screen.element(.any(containing: Fixture.confirmation))
    }

    func testTryAgainRunsARestoreThatDidNotReachTheComputer() async throws {
        let host = unreachedHost()
        let screen = try await continued(Fixture.restoreCode, over: host)
        _ = try await screen.element(.any(containing: Self.notReached))
        XCTAssertNil(screen.find(.button("Continue")))
        XCTAssertNil(screen.find(.button("Open Settings")))

        host.bootstrapStates.change { $0 = [Self.connecting] }
        host.line.hold(call: "restoreFromCode")
        try await screen.checkWork(
            .unreachedComputer(.tryCodeAgain),
            activating: .button("Try again")
        )
        try await screen.gone(.field("Restore code or invite"))
        let restore = RecordedCall("restoreFromCode", "\(Fixture.restoreCode), no key")
        XCTAssertEqual(calls("restoreFromCode", on: host), [restore, restore])
    }

    /// A restore that the person stopped leaves no notice, though the computer
    /// did not answer it.
    func testACancelledRestoreLeavesNoNotice() async throws {
        let host = Fixture.host()
        var unanswered = Self.connecting
        unanswered.unanswered = true
        host.bootstrapStates.change { $0 = [unanswered] }
        host.line.hold(call: "restoreFromCode")
        let screen = try await continued(Fixture.restoreCode, over: host)
        try await screen.settledTap(.button("Cancel"))
        _ = try await screen.element(.field("Restore code or invite"))
        _ = try await screen.element(.button("Continue"))
        XCTAssertNil(screen.find(.any(containing: Self.notReached)))
    }

    func testARefusedLocalNetworkOffersSettings() async throws {
        var opened: [URL] = []
        let host = unreachedHost(localNetworkRefused: true)
        let screen = try await continued(
            Fixture.restoreCode,
            over: host,
            openURL: { opened.append($0) }
        )
        _ = try await screen.element(.any(containing: Self.localNetworkOff))
        _ = try await screen.element(.button("Try again"))
        try await screen.checkWork(
            .unreachedComputer(.openSettingsFromCode),
            activating: .button("Open Settings")
        )
        XCTAssertEqual(opened.map(\.absoluteString), [UIApplication.openSettingsURLString])
    }

    /// The welcome once the saved code's restore did not reach the computer.
    private func unreachedSavedCode(
        over host: FakeBridgeHost,
        openURL: (@MainActor (URL) -> Void)? = nil
    ) async throws -> HostedScreen {
        let screen = try await HostedScreen.welcome(over: host, openURL: openURL, for: self)
        try await screen.untilSettled("the saved code to show") {
            screen.find(.button(starting: "Studio")) != nil
        }
        try await screen.settledTap(.button(starting: "Studio"))
        return screen
    }

    func testTryAgainRunsASavedCodesRestoreThatDidNotReachTheComputer() async throws {
        let host = unreachedHost(savedCodes: [.readable(code: FakeSavedRestoreCode())])
        let screen = try await unreachedSavedCode(over: host)
        _ = try await screen.element(.any(containing: Self.notReached))

        host.bootstrapStates.change { $0 = [Self.connecting] }
        host.line.hold(call: "restoreFromSavedCode")
        try await screen.checkWork(
            .unreachedComputer(.trySavedCodeAgain),
            activating: .button("Try again")
        )
        XCTAssertNil(screen.find(.any(containing: Self.notReached)))
        XCTAssertEqual(calls("restoreFromSavedCode", on: host).count, 2)
    }

    func testCancelLeavesASavedCodesRestoreThatDidNotReachTheComputer() async throws {
        let host = unreachedHost(savedCodes: [.readable(code: FakeSavedRestoreCode())])
        let screen = try await unreachedSavedCode(over: host)
        try await screen.checkWork(
            .unreachedComputer(.cancelSavedCode),
            activating: .button("Cancel")
        )
        XCTAssertNil(screen.find(.any(containing: Self.notReached)))
        XCTAssertNotNil(screen.find(.button(starting: "Studio")))
        XCTAssertEqual(calls("restoreFromSavedCode", on: host).count, 1)
    }

    func testASavedCodesRestoreOffersSettingsWhileTheLocalNetworkIsRefused() async throws {
        var opened: [URL] = []
        let host = unreachedHost(
            localNetworkRefused: true,
            savedCodes: [.readable(code: FakeSavedRestoreCode())]
        )
        let screen = try await unreachedSavedCode(over: host, openURL: { opened.append($0) })
        _ = try await screen.element(.any(containing: Self.localNetworkOff))
        try await screen.checkWork(
            .unreachedComputer(.openSettingsFromSavedCode),
            activating: .button("Open Settings")
        )
        XCTAssertEqual(opened.map(\.absoluteString), [UIApplication.openSettingsURLString])
    }
}
