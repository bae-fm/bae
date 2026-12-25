import AppKit
import BaeKit
import Observation
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// Whether a `SwitchedField` is on.
@MainActor
@Observable
public final class FieldPower {
    public var on: Bool

    public init(on: Bool = true) {
        self.on = on
    }
}

/// A field that a test turns off and on.
public struct SwitchedField<Field: View>: View {
    private let power: FieldPower
    private let field: Field

    public init(power: FieldPower, @ViewBuilder field: () -> Field) {
        self.power = power
        self.field = field()
    }

    public var body: some View {
        field
            .disabled(!power.on)
            .environment(BugReports.recording())
    }
}

extension SnapshotTestSupport {
    /// Check that `field`, which takes the keyboard whenever it is on,
    /// turns off drawing as a field that was never on, with no focus ring,
    /// and takes the keyboard back as it turns on. AppKit ends a field's
    /// editing as the field turns off and reports nothing, so the field
    /// drops its own ring.
    @MainActor
    public static func expectNoRingWhileOff(
        _ field: some View,
        size: NSSize
    ) async throws {
        // The Swift runtime crashes as it makes the metadata of a view type
        // built over this function's generic field, so its type is erased.
        let framed = AnyView(
            field.frame(width: size.width, height: size.height)
        )
        let power = FieldPower()
        let switched = SwitchedField(power: power) { framed }
        try await withHostedWindow(switched, size: size) { window, host in
            try await Wait.untilLaidOut(host) {
                window.firstResponder is NSTextView
            }
            try await settle(host)
            power.on = false
            try await Wait.untilLaidOut(host) {
                !(window.firstResponder is NSTextView)
            }
            try await settle(host)

            let neverOn = SwitchedField(power: FieldPower(on: false)) { framed }
            let untouched = try await picture(of: neverOn, size: size)
            #expect(try picture(of: host) == untouched)

            power.on = true
            try await Wait.untilLaidOut(host) {
                window.firstResponder is NSTextView
            }
        }
    }
}
