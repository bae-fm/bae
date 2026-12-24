import BaeKit
import BaeKitServices
import FakeCore
import SwiftUI
import XCTest

@testable import IosPlayback
@testable import baeAppTestSupport

/// The sheet that asks for an AirPlay receiver's PIN or password, over a fake
/// core whose receiver asks for one code after another. Each test types the
/// PIN, taps Pair, waits until the app has settled, reads the budget check
/// before it reads the window's accessibility tree, then checks what the
/// field holds and which code the fake core got.
///
/// Spec, §7.7 Outputs: a password asked for after a PIN starts empty and has
/// the keyboard; a refused code of the same kind stays in the field with
/// core's line under it; §11.6: each view's work in an interaction stays
/// within its budget.
@MainActor
final class AirPlayCodeInteractionTests: HostedTestCase {
    func testAPasswordAskedForAfterAPinStartsEmptyWithTheKeyboard() async throws {
        let sheet = try await PinSheet.open(
            asking: [.pin(), .password()],
            for: self
        )
        let screen = sheet.screen
        let pair = try await screen.element(.button("Pair"))
        let over = try await screen.performing(
            .pairAirPlayPinThenPassword,
            settling: "the password field to show",
            until: { screen.find(.field("Password")) != nil }
        ) {
            try await screen.activate(pair)
            try await screen.wait(for: "the password field") {
                screen.find(.field("Password")) != nil
            }
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let keyboard = try XCTUnwrap(
            screen.views(of: UITextField.self).first { $0.isFirstResponder }
        )
        XCTAssertTrue(keyboard.isSecureTextEntry)
        XCTAssertEqual(keyboard.text, "")
        XCTAssertEqual(sheet.codesEntered, ["4821"])
    }

    func testARefusedPinStaysInTheFieldUnderWhyItWasRefused() async throws {
        let sheet = try await PinSheet.open(
            asking: [.pin(), .pin(lastTry: .wrongCode)],
            for: self
        )
        let screen = sheet.screen
        let pair = try await screen.element(.button("Pair"))
        let refusal = HostedQuery.any(containing: "That PIN did not match.")
        let over = try await screen.performing(
            .pairAirPlayRefusedPin,
            settling: "why the PIN was refused to show",
            until: { screen.find(refusal) != nil }
        ) {
            try await screen.activate(pair)
            try await screen.wait(for: "why the PIN was refused") {
                screen.find(refusal) != nil
            }
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(screen.find(.field("PIN"))?.value, "4821")
        XCTAssertEqual(sheet.codesEntered, ["4821"])
    }
}

/// The pairing sheet of a cast to a receiver of the fake core, with a PIN
/// typed in its field.
@MainActor
private struct PinSheet {
    let screen: HostedScreen
    let handle: FakeAppHandle

    /// The codes the person entered for the receiver's requests.
    var codesEntered: [String] { handle.fakePlayback.airPlayCodesEntered }

    /// Casts to a receiver that makes `requests`, the first for a PIN, and
    /// types the PIN. Calls the cast off when `test` ends.
    static func open(
        asking requests: [BridgeAirPlayCodeRequest],
        for test: HostedTestCase
    ) async throws -> PinSheet {
        let receiver = BridgeCastReceiver(
            id: "5855CA1A2B3C",
            name: "Kitchen",
            kind: .airPlay,
            model: nil,
            address: "192.168.1.40",
            takesVolume: true
        )
        let host = FakeBridgeHost()
        let handle = FakeAppHandle(line: host.line)
        handle.fakePlayback.seedAirPlayCodeRequests(requests, of: receiver.id)
        // Uncounted, since the cast's task runs as long as the sheet waits
        // for the person, and a counted one would keep the app from
        // settling.
        let castStart = CastStart(
            cast: Cast(handle: handle),
            counting: nil,
            report: { XCTFail("\($0)") }
        )
        let screen = try await HostedScreen.viewOnFakeHost(
            Color.clear
                .castCodeSheet(shown: true)
                .environment(castStart),
            over: host,
            for: test
        )
        test.addTeardownBlock { @MainActor in castStart.cancelCode() }
        castStart.cast(to: receiver)
        try await screen.wait(for: "the PIN field") {
            screen.find(.field("PIN")) != nil
        }
        try await screen.type("4821", into: .field("PIN"))
        try await screen.untilSettled("the PIN to show") {
            screen.find(.field("PIN"))?.value == "4821"
        }
        return PinSheet(screen: screen, handle: handle)
    }
}

extension BridgeAirPlayCodeRequest {
    fileprivate static func pin(
        lastTry: BridgeAirPlayCodeRefused? = nil
    ) -> BridgeAirPlayCodeRequest {
        BridgeAirPlayCodeRequest(code: .pin, why: .firstPairing, lastTry: lastTry)
    }

    fileprivate static func password() -> BridgeAirPlayCodeRequest {
        BridgeAirPlayCodeRequest(code: .password, why: .firstPairing, lastTry: nil)
    }
}
