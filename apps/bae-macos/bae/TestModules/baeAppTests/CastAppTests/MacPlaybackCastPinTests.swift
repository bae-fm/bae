import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The sheet that asks for an AirPlay receiver's PIN or password: the field
/// turns off while the code is out, and when the receiver refuses the code,
/// the field has the keyboard again with the refused code selected, so
/// typing replaces it.
@MainActor
@Suite("The AirPlay pairing sheet")
struct MacPlaybackCastPinTests {
    @Test("a refused PIN keeps the keyboard with the PIN selected")
    func refusedPinKeepsTheKeyboard() async throws {
        try await expectRefusedCodeSelected(
            .pin,
            typed: "4821",
            retyped: "7302",
            pairing: .playback(.pairAirPlayRefusedPin)
        )
    }

    @Test("a refused password keeps the keyboard with the password selected")
    func refusedPasswordKeepsTheKeyboard() async throws {
        try await expectRefusedCodeSelected(
            .password,
            typed: "gardenwall",
            retyped: "riverstone",
            pairing: .playback(.pairAirPlayRefusedPassword)
        )
    }

    @Test("a password asked for after a PIN starts empty with the keyboard")
    func aPasswordAfterAPinStartsEmptyWithTheKeyboard() async throws {
        let requests = [Self.request(.pin), Self.request(.password)]
        try await Self.pairing(requests) { run, line, sheet in
            try HostedInput.type("4821", in: sheet)
            let pair = try await run.layerControl(
                named: "Pair",
                "the sheet's Pair button"
            )
            try await run.checkPlaybackInteraction(
                .playback(.pairAirPlayPinThenPassword),
                on: line
            ) {
                try run.press(pair)
            } shows: { () throws in
                #expect(
                    run.app.handle.fakePlayback.airPlayCodesEntered == ["4821"]
                )
                try Self.expectEmptyPassword(
                    asking: requests[1],
                    in: sheet,
                    run: run
                )
            }
            try await Self.cancel(run)
        }
    }

    @Test("Undo and Redo change the PIN that Pair sends")
    func undoAndRedoChangeThePin() async throws {
        try await Self.pairing([Self.request(.pin)]) { run, line, sheet in
            try HostedInput.type("4821", in: sheet)

            try await run.checkPlaybackInteraction(
                .playback(.undoAirPlayPin),
                on: line
            ) {
                try HostedInput.undo(in: sheet)
            } shows: { () throws in
                #expect(Self.editor(in: sheet)?.string == "")
                let nodes = try AccessibilityTree.layerNodes(in: sheet)
                #expect(Self.pairIsOff(nodes, run: run), "Pair is off")
            }
            try await run.checkPlaybackInteraction(
                .playback(.redoAirPlayPin),
                on: line
            ) {
                try HostedInput.redo(in: sheet)
            } shows: {
                #expect(Self.editor(in: sheet)?.string == "4821")
            }
            try await Self.expectPairSends("4821", run: run)
        }
    }

    @Test("Undo takes the digits back after a typed letter")
    func undoAfterADroppedLetter() async throws {
        try await Self.pairing([Self.request(.pin)]) { run, line, sheet in
            try HostedInput.type("4x8", in: sheet)
            #expect(Self.editor(in: sheet)?.string == "48")

            try await run.checkPlaybackInteraction(
                .playback(.undoAirPlayPin),
                on: line
            ) {
                try HostedInput.undo(in: sheet)
            } shows: {
                #expect(Self.editor(in: sheet)?.string == "")
            }
            try await run.checkPlaybackInteraction(
                .playback(.redoAirPlayPin),
                on: line
            ) {
                try HostedInput.redo(in: sheet)
            } shows: {
                #expect(Self.editor(in: sheet)?.string == "48")
            }
            try HostedInput.type("21", in: sheet)
            try await Self.expectPairSends("4821", run: run)
        }
    }

    /// Sends `typed`, has the receiver refuse it, checks that the field has
    /// the keyboard with all of `typed` selected, and that typing `retyped`
    /// replaces it.
    private func expectRefusedCodeSelected(
        _ code: BridgeAirPlayCode,
        typed: String,
        retyped: String,
        pairing interaction: baeWorkBudgets.Interaction
    ) async throws {
        let requests = [
            Self.request(code),
            Self.request(code, lastTry: .wrongCode),
        ]
        try await Self.pairing(requests) { run, line, sheet in
            try HostedInput.type(typed, in: sheet)
            #expect(
                Self.editor(in: sheet)?.string == typed,
                "the field takes the keyboard as the sheet opens"
            )
            let pair = try await run.layerControl(
                named: "Pair",
                "the sheet's Pair button"
            )
            let refused = try #require(requests[1].localizedFieldLine)
            // Holds the receiver's answer to the code that Pair sends.
            line.hold(call: "castTo")
            try await run.checkPlaybackInteraction(interaction, on: line) {
                try run.press(pair)
                try await run.settled()
                #expect(
                    Self.editor(in: sheet) == nil,
                    "the field is off while the code is out"
                )
                #expect(line.handOnHeld(call: "castTo"))
            } shows: { () throws in
                let editor = try #require(Self.editor(in: sheet))
                #expect(editor.string == typed)
                #expect(
                    editor.selectedRange
                        == NSRange(location: 0, length: typed.utf16.count)
                )
                #expect(try run.layerWords(in: sheet).contains(refused))
                #expect(
                    run.app.handle.fakePlayback.airPlayCodesEntered == [typed]
                )
            }
            try HostedInput.type(retyped, in: sheet)
            try await run.settled()
            #expect(Self.editor(in: sheet)?.string == retyped)
            #expect(
                try !run.layerWords(in: sheet).contains(refused),
                "an edit takes away the line about the refused code"
            )
            try await Self.cancel(run)
        }
    }

    /// Casts to the Kitchen receiver from **Play on…**, whose pairing asks for
    /// each of `requests`, and runs `body` on the sheet that asks.
    private static func pairing(
        _ requests: [BridgeAirPlayCodeRequest],
        _ body: (GridWindow, OwedAnswers, NSWindow) async throws -> Void
    ) async throws {
        try await PlaybackInteractionWindow.openWithGrid(
            castEnabled: true
        ) { run, line in
            let playback = run.app.handle.fakePlayback
            playback.seedAirPlayCodeRequests(requests, of: kitchen.id)
            playback.findCastReceivers([
                BridgeListedCastReceiver(receiver: kitchen, isCasting: false)
            ])
            // The picker and the sheet take the Mac's key focus.
            try await run.withKeyFocus {
                try run.click(at: try run.middle(of: "Play on…"))
                try run.press(try await run.layerElement("Kitchen, AirPlay"))
                let sheet = try await run.openSheet()
                try await body(run, line, sheet)
            }
        }
    }

    /// Presses the sheet's Cancel, for a test whose cast still asks.
    private static func cancel(_ run: GridWindow) async throws {
        try run.press(
            try await run.layerControl(
                named: "Cancel",
                "the sheet's Cancel button"
            )
        )
        try await run.settled("the sheet to close") {
            run.window.attachedSheet == nil
        }
    }

    /// Presses Pair, and expects the cast to take `code` and close the sheet.
    private static func expectPairSends(
        _ code: String,
        run: GridWindow
    ) async throws {
        try run.press(
            try await run.layerControl(
                named: "Pair",
                "the sheet's Pair button"
            )
        )
        try await run.settled("the sheet to close") {
            run.window.attachedSheet == nil
        }
        #expect(run.app.handle.fakePlayback.airPlayCodesEntered == [code])
    }

    /// Expects `sheet` to ask `request` with nothing in its password field,
    /// which has the keyboard.
    private static func expectEmptyPassword(
        asking request: BridgeAirPlayCodeRequest,
        in sheet: NSWindow,
        run: HarnessWindow
    ) throws {
        #expect(
            try run.layerWords(in: sheet)
                .contains(request.localizedMessage(receiver: kitchen.name))
        )
        let editor = try #require(
            editor(in: sheet),
            "the keyboard is at \(String(describing: sheet.firstResponder))"
        )
        #expect(editor.delegate is NSSecureTextField)
        #expect(editor.string == "")
        // A PIN left in the field would turn Pair on.
        let nodes = try AccessibilityTree.layerNodes(in: sheet)
        #expect(pairIsOff(nodes, run: run))
    }

    private static func pairIsOff(
        _ nodes: [AccessibilityTree.Node],
        run: HarnessWindow
    ) -> Bool {
        nodes.contains {
            $0.role == "AXButton" && run.names($0).contains("Pair")
                && !$0.enabled
        }
    }

    /// The field editor that has the window's keyboard, if a field has it.
    private static func editor(in window: NSWindow) -> NSTextView? {
        guard let editor = window.firstResponder as? NSTextView,
            editor.isFieldEditor
        else { return nil }
        return editor
    }

    private static let kitchen = BridgeCastReceiver(
        id: "5855CA1A2B3C",
        name: "Kitchen",
        kind: .airPlay,
        model: nil,
        address: "192.168.1.40",
        takesVolume: true
    )

    private static func request(
        _ code: BridgeAirPlayCode,
        lastTry: BridgeAirPlayCodeRefused? = nil
    ) -> BridgeAirPlayCodeRequest {
        BridgeAirPlayCodeRequest(
            code: code,
            why: .firstPairing,
            lastTry: lastTry
        )
    }
}
