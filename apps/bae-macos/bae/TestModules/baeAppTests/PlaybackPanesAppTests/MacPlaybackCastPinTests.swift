import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import Observation
import SwiftUI
import Testing

@testable import NowPlaying
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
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
        try await expectRefusedCodeSelected(.pin, typed: "4821")
    }

    @Test("a refused password keeps the keyboard with the password selected")
    func refusedPasswordKeepsTheKeyboard() async throws {
        try await expectRefusedCodeSelected(.password, typed: "gardenwall")
    }

    @Test("a password asked for after a PIN starts empty")
    func aPasswordAfterAPinStartsEmpty() async throws {
        let requests = [BridgeAirPlayCode.pin, .password]
            .map {
                BridgeAirPlayCodeRequest(
                    code: $0,
                    why: .firstPairing,
                    lastTry: nil
                )
            }
        try await Self.pairing(requests) { run, line, sheet in
            try HostedInput.type("4821", in: sheet)
            let pair = try await run.layerControl(
                named: "Pair",
                "the sheet's Pair button"
            )
            try await run.checkPlaybackInteraction(
                .pairAirPlayPinThenPassword,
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
        }
    }

    /// Casts to the Kitchen receiver from **Play on…**, whose pairing asks for
    /// each of `requests`, runs `body` on the sheet that asks, and then
    /// cancels it.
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
                try await run.settled("the receiver to ask for its code") {
                    run.window.attachedSheet != nil
                }
                try await body(
                    run,
                    line,
                    try #require(run.window.attachedSheet)
                )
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
        }
    }

    /// Expects `sheet` to ask `request` with nothing in its password field.
    private static func expectEmptyPassword(
        asking request: BridgeAirPlayCodeRequest,
        in sheet: NSWindow,
        run: HarnessWindow
    ) throws {
        #expect(
            try run.layerWords(in: sheet)
                .contains(request.localizedMessage(receiver: kitchen.name))
        )
        let nodes = try AccessibilityTree.layerNodes(in: sheet)
        let field = try #require(
            nodes.first { $0.role == "AXTextField" },
            "no password field: \(nodes)"
        )
        guard case .text(let entered) = field.value else {
            Issue.record("the password field has no value: \(field)")
            return
        }
        #expect(entered == "")
        // A PIN left in the field would turn Pair on.
        #expect(
            nodes.contains {
                $0.role == "AXButton" && run.names($0).contains("Pair")
                    && !$0.enabled
            }
        )
    }

    @Test("Undo and Redo change the PIN that Pair sends")
    func undoAndRedoChangeThePin() async throws {
        var paired: [String] = []
        let asking = Asking(Self.sheet(.pin, lastTry: nil, pairing: false))
        try await SnapshotTestSupport.withHostedWindow(
            AskingSheet(asking: asking, typed: "482") { paired.append($0) }
                .environment(BugReports.recording()),
            size: NSSize(width: 420, height: 260)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            try HostedInput.keyDown(.rightArrow, in: window)
            try HostedInput.type("1", in: window)
            try await SnapshotTestSupport.settle(host)

            try HostedInput.undo(in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(Self.editor(in: window)?.string == "482")
            try HostedInput.keyEquivalent(.return, in: host)
            #expect(paired.isEmpty, "Pair is off with a digit short")

            try HostedInput.redo(in: window)
            try await SnapshotTestSupport.settle(host)
            try HostedInput.keyEquivalent(.return, in: host)
            #expect(paired == ["4821"])
        }
    }

    @Test("Undo takes the digits back after a typed letter")
    func undoAfterADroppedLetter() async throws {
        let asking = Asking(Self.sheet(.pin, lastTry: nil, pairing: false))
        try await SnapshotTestSupport.withHostedWindow(
            AskingSheet(asking: asking, typed: "")
                .environment(BugReports.recording()),
            size: NSSize(width: 420, height: 260)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            try HostedInput.type("4x8", in: window)
            #expect(Self.editor(in: window)?.string == "48")
            try HostedInput.undo(in: window)
            #expect(Self.editor(in: window)?.string == "")
            try HostedInput.redo(in: window)
            #expect(Self.editor(in: window)?.string == "48")
        }
    }

    /// Sends `typed`, has the receiver refuse it, and checks that the field
    /// has the keyboard with all of `typed` selected.
    private func expectRefusedCodeSelected(
        _ code: BridgeAirPlayCode,
        typed: String
    ) async throws {
        let asking = Asking(Self.sheet(code, lastTry: nil, pairing: false))
        try await SnapshotTestSupport.withHostedWindow(
            AskingSheet(asking: asking, typed: typed)
                .environment(BugReports.recording()),
            size: NSSize(width: 420, height: 260)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            #expect(
                Self.editor(in: window)?.string == typed,
                "the field takes the keyboard as the sheet opens"
            )

            asking.sheet = Self.sheet(code, lastTry: nil, pairing: true)
            try await SnapshotTestSupport.settle(host)
            #expect(
                Self.editor(in: window) == nil,
                "the field is off while the code is out"
            )

            asking.sheet = Self.sheet(code, lastTry: .wrongCode, pairing: false)
            try await SnapshotTestSupport.settle(host)
            let editor = try #require(Self.editor(in: window))
            #expect(editor.string == typed)
            #expect(
                editor.selectedRange
                    == NSRange(location: 0, length: typed.utf16.count)
            )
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

    private static func sheet(
        _ code: BridgeAirPlayCode,
        lastTry: BridgeAirPlayCodeRefused?,
        pairing: Bool
    ) -> CastStart.CodeSheet {
        .drawn(
            BridgeAirPlayCodeRequest(
                code: code,
                why: .firstPairing,
                lastTry: lastTry
            ),
            of: kitchen,
            pairing: pairing
        )
    }
}

/// What the receiver asks, which the test moves through a pairing.
@MainActor
@Observable
private final class Asking {
    var sheet: CastStart.CodeSheet

    init(_ sheet: CastStart.CodeSheet) {
        self.sheet = sheet
    }
}

/// The pairing sheet for what `asking` holds, its field first holding
/// `typed`.
private struct AskingSheet: View {
    let asking: Asking
    let typed: String
    var onPair: (String) -> Void = { _ in }

    var body: some View {
        MacPlaybackCastPin(
            sheet: asking.sheet,
            typed: typed,
            onPair: onPair,
            onCancel: {}
        )
    }
}
