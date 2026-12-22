import AppKit
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// What a failed interaction says of the click it sent.
@MainActor
@Suite("HostedInput.LastClick")
struct LastClickTests {
    @Test("the report names what the click hit and whether the window took it")
    func reportNamesWhatTheClickHit() async throws {
        try await AppHostedWindow.with(
            Presses(),
            in: .stores,
            size: NSSize(width: 200, height: 100)
        ) { window, _ in
            try HostedInput.click(at: NSPoint(x: 50, y: 50), in: window)
            let taken = try #require(HostedInput.lastClick)
            #expect(!taken.views.isEmpty)
            #expect(taken.work != nil)
            #expect(taken.report.contains("AXButton Press"))
            try await Wait.untilSettled(window: window, core: nil)

            try HostedInput.click(at: NSPoint(x: 150, y: 50), in: window)
            let missed = try #require(HostedInput.lastClick)
            #expect(missed.work == nil)
            #expect(!missed.report.contains("AXButton Press"))
        }
    }

    /// A button in the left half that counts its presses.
    private struct Presses: View {
        @State
        private var count = 0

        var body: some View {
            HStack(spacing: 0) {
                Button {
                    count += 1
                } label: {
                    Color.gray.opacity(count.isMultiple(of: 2) ? 1 : 0.5)
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Press")
                Color.clear
            }
        }
    }
}
