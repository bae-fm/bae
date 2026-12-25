import AppKit
import BaeKit
import BaeKitViews
import Observation
import SwiftUI
import Testing

@testable import FormFields
@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A boxed field's `FocusState` and its AppKit field move the keyboard
/// together: the state gives it to the field it names, or to the field that
/// takes it whenever it is on, and follows it where the person puts it.
@MainActor
@Suite("Boxed field focus")
struct BoxedFieldFocusTests {
    /// The S3 key fields open on the first field that is still empty.
    @Test(arguments: [("", false), ("AKIAEXAMPLE", true)])
    func theEmptyKeyFieldTakesTheKeyboard(
        accessKey: String,
        secretTakesIt: Bool
    ) async throws {
        let size = NSSize(width: 480, height: 120)
        try await SnapshotTestSupport.withHostedWindow(
            MacS3KeyFields(
                accessKey: .constant(accessKey),
                secretKey: .constant("")
            )
            .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            let fields = SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? NSTextField }
                .filter(\.isEditable)
            try #require(fields.count == 2)
            let expected = try #require(
                fields.first { $0 is NSSecureTextField == secretTakesIt }
            )
            try await Wait.untilLaidOut(host) {
                expected.currentEditor() != nil
                    && expected.currentEditor() === window.firstResponder
            }
        }
    }

    /// The welcome's and the folder picker's name fields.
    @Test("a field that takes the keyboard has it as it appears and turns on")
    func aFieldThatTakesTheKeyboardHasItWheneverItIsOn() async throws {
        let size = NSSize(width: 480, height: 60)
        let power = Power()
        try await SnapshotTestSupport.withHostedWindow(
            SwitchedField(power: power)
                .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let fields = SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? NSTextField }
                .filter(\.isEditable)
            try #require(fields.count == 1)
            let field = fields[0]
            let hasKeyboard = {
                field.currentEditor() != nil
                    && field.currentEditor() === window.firstResponder
            }

            try await Wait.untilLaidOut(host) { hasKeyboard() }
            power.on = false
            try await Wait.untilLaidOut(host) { !hasKeyboard() }
            power.on = true
            try await Wait.untilLaidOut(host) { hasKeyboard() }
        }
    }

    /// AppKit colours a field editor in the Mac's accent each time it sets
    /// it up, which bae never shows.
    @Test("a field selects its text and points in the chosen accent")
    func aFieldSelectsInTheChosenAccent() async throws {
        let size = NSSize(width: 480, height: 60)
        let accent = AccentChoice.mint
        try await SnapshotTestSupport.withHostedWindow(
            SwitchedField(power: Power())
                .frame(width: size.width, height: size.height)
                .appearance(mode: .dark, accent: accent, tone: .midnight),
            size: size
        ) { window, host in
            window.appearance = NSAppearance(named: .darkAqua)
            try await Wait.untilLaidOut(host) {
                window.firstResponder is NSTextView
            }
            let editor = try #require(window.firstResponder as? NSTextView)
            let selection = try #require(
                editor.selectedTextAttributes[.backgroundColor] as? NSColor
            )
            var colours: [NSColor?] = []
            window.effectiveAppearance.performAsCurrentDrawingAppearance {
                colours = [
                    selection, accent.textSelectionColor,
                    editor.insertionPointColor, accent.appKitColor,
                ]
                .map { $0.usingColorSpace(.sRGB) }
            }
            #expect(colours[0] == colours[1])
            #expect(colours[2] == colours[3])
        }
    }

    /// The ring draws from the state, and a caller commits as it leaves.
    @Test("a caller's focus state follows the keyboard to the field and away")
    func theFocusStateFollowsTheKeyboard() async throws {
        let size = NSSize(width: 480, height: 60)
        var reported: [Bool] = []
        try await SnapshotTestSupport.withHostedWindow(
            FocusProbe(onFocus: { reported.append($0) })
                .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let fields = SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? NSTextField }
                .filter(\.isEditable)
            try #require(fields.count == 1)
            let field = fields[0]

            #expect(window.makeFirstResponder(field))
            try await Wait.untilLaidOut(host) { reported == [true] }

            #expect(window.makeFirstResponder(nil))
            try await Wait.untilLaidOut(host) { reported == [true, false] }
        }
    }
}

/// A `BoxedField` on a `FocusState` of its caller, which says each change.
private struct FocusProbe: View {
    let onFocus: (Bool) -> Void

    @FocusState
    private var focused: Bool

    var body: some View {
        BoxedField(text: .constant("Home music"), focus: $focused, equals: true)
            .onChange(of: focused) { _, on in onFocus(on) }
    }
}

/// Whether `SwitchedField` is on.
@MainActor
@Observable
private final class Power {
    var on = true
}

/// A `BoxedField` that takes the keyboard whenever it is on.
private struct SwitchedField: View {
    let power: Power

    var body: some View {
        BoxedField(text: .constant("Home music"), focusesWhenOn: true)
            .disabled(!power.on)
    }
}
