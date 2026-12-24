import AppKit
import BaeKit
import BaeKitServices
import Observation
import SwiftUI
import Testing

@testable import NowPlaying
@testable import baeAppTestSupport
@testable import baeTestSupport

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
        let asking = Asking(Self.sheet(.pin, lastTry: nil, pairing: false))
        try await SnapshotTestSupport.withHostedWindow(
            AskingSheet(asking: asking, typed: "")
                .environment(BugReports.recording()),
            size: NSSize(width: 420, height: 260)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            try HostedInput.type("4821", in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(Self.editor(in: window)?.string == "4821")

            asking.sheet = Self.sheet(.pin, lastTry: nil, pairing: true)
            try await SnapshotTestSupport.settle(host)
            asking.sheet = Self.sheet(.password, lastTry: nil, pairing: false)
            try await SnapshotTestSupport.settle(host)
            let editor = try #require(Self.editor(in: window))
            #expect(editor.string == "")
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
            of: BridgeCastReceiver(
                id: "5855CA1A2B3C",
                name: "Kitchen",
                kind: .airPlay,
                model: nil,
                address: "192.168.1.40",
                takesVolume: true
            ),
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

    var body: some View {
        MacPlaybackCastPin(
            sheet: asking.sheet,
            typed: typed,
            onPair: { _ in },
            onCancel: {}
        )
    }
}
