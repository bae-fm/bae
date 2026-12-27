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
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(screen.find(.field("PIN"))?.value, "4821")
        XCTAssertEqual(sheet.codesEntered, ["4821"])
    }
}

/// The pairing sheet of a cast that the Play on sheet started to a receiver
/// of the fake core, with a PIN typed in its field.
@MainActor
private struct PinSheet {
    let screen: HostedScreen
    let handle: FakeAppHandle

    /// The codes the person entered for the receiver's requests.
    var codesEntered: [String] { handle.fakePlayback.airPlayCodesEntered }

    /// Taps a receiver that makes `requests`, the first for a PIN, and types
    /// the PIN. Calls the cast off when `test` ends.
    static func open(
        asking requests: [BridgeAirPlayCodeRequest],
        for test: HostedTestCase
    ) async throws -> PinSheet {
        let receiver = FakePlaybackState.receiver("Kitchen")
        let library = FakeLibrary(
            config: .fake(castEnabled: true),
            castReceivers: [receiver]
        )
        library.handle.fakePlayback
            .seedAirPlayCodeRequests(requests, of: receiver.receiver.id)
        let screen = try await HostedScreen.fakeSheet(
            IosPlaybackCastPicker(),
            in: library,
            for: test
        )
        let row = HostedQuery.button(containing: "Kitchen")
        try await screen.untilSettled("the receiver's row") {
            screen.find(row) != nil
        }
        try await screen.activate(screen.element(row))
        try await screen.untilSettled("the PIN field") {
            screen.find(.field("PIN")) != nil
        }
        test.addTeardownBlock { @MainActor in
            try await screen.activate(screen.element(.button("Cancel")))
        }
        try await screen.type("4821", into: .field("PIN"))
        try await screen.untilSettled("the PIN to show") {
            screen.find(.field("PIN"))?.value == "4821"
        }
        return PinSheet(screen: screen, handle: library.handle)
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
