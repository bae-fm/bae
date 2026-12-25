import AppKit
import BaeKit
import BaeKitServices
import Observation
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import WelcomeScreen
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct CodeFieldOffTests {
    /// The restore's screen turns its field off while a restore runs.
    @Test("a code field turned off draws no ring and takes the keyboard back")
    func theRingFollowsTheKeyboard() async throws {
        let size = NSSize(width: 400, height: 100)
        let power = Power()
        try await SnapshotTestSupport.withHostedWindow(
            SwitchedCodeField(form: Self.form(), power: power)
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
                of: SwitchedCodeField(form: Self.form(), power: neverOn)
                    .frame(width: size.width, height: size.height),
                size: size
            )
            #expect(try SnapshotTestSupport.picture(of: host) == untouched)

            power.on = true
            try await Wait.untilLaidOut(host) {
                window.firstResponder is NSTextView
            }
        }
    }

    private static func form() -> BootstrapCodeForm {
        LibrarySetup.stub()
            .bootstrapForm(entry: .code, onLibraryReady: { _, _ in })
    }
}

/// Whether `SwitchedCodeField` is on.
@MainActor
@Observable
private final class Power {
    var on = true
}

private struct SwitchedCodeField: View {
    let form: BootstrapCodeForm
    let power: Power

    var body: some View {
        CodeField(form: form)
            .disabled(!power.on)
            .environment(BugReports.recording())
    }
}
