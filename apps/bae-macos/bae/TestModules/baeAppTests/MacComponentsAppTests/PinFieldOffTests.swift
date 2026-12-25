import AppKit
import BaeKit
import BaeKitServices
import Observation
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct PinFieldOffTests {
    /// AppKit ends a field's editing as the field turns off and reports
    /// nothing, so the field drops its own ring.
    @Test("a PIN field turned off with the keyboard draws no ring")
    func aFieldTurnedOffDrawsNoRing() async throws {
        let size = NSSize(width: 300, height: 60)
        let power = Power()
        try await SnapshotTestSupport.withHostedWindow(
            SwitchedPinField(power: power)
                .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            try await Wait.untilLaidOut(host) {
                window.firstResponder is NSTextView
            }
            try await SnapshotTestSupport.settle(host)
            power.on = false
            try await Wait.untilLaidOut(host) {
                !(window.firstResponder is NSTextView)
            }
            try await SnapshotTestSupport.settle(host)

            let neverOn = Power()
            neverOn.on = false
            let untouched = try await SnapshotTestSupport.picture(
                of: SwitchedPinField(power: neverOn)
                    .frame(width: size.width, height: size.height),
                size: size
            )
            #expect(try SnapshotTestSupport.picture(of: host) == untouched)
        }
    }
}

/// Whether `SwitchedPinField` is on.
@MainActor
@Observable
private final class Power {
    var on = true
}

/// A PIN field that takes the keyboard whenever it is on.
private struct SwitchedPinField: View {
    let power: Power

    var body: some View {
        MacPinField(digits: 4, value: .constant("48"), focusesWhenOn: true)
            .disabled(!power.on)
            .environment(BugReports.recording())
    }
}
