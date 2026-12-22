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

    @Test("a press of an AppKit control is recorded as a click on it")
    func recordsPressesOfAControl() async throws {
        try await AppHostedWindow.with(
            AppKitButton(),
            in: .stores,
            size: NSSize(width: 200, height: 100)
        ) { window, _ in
            let content = try #require(window.contentView)
            let button = try #require(
                SnapshotTestSupport.descendants(of: content)
                    .compactMap { $0 as? NSButton }.first
            )
            HostedInput.forgetLastClick()
            HostedInput.press(button)
            #expect(HostedInput.lastClick?.views.first == "NSButton")
            #expect(
                HostedInput.lastClick?.report.contains("AXButton Press") == true
            )

            HostedInput.forgetLastClick()
            try HostedInput.track(
                button,
                at: button.convert(
                    NSPoint(x: button.bounds.midX, y: button.bounds.midY),
                    to: nil
                )
            )
            #expect(HostedInput.lastClick?.views.first == "NSButton")
        }
    }

    private struct AppKitButton: NSViewRepresentable {
        func makeNSView(context _: Context) -> NSButton {
            NSButton(title: "Press", target: nil, action: nil)
        }

        func updateNSView(_: NSButton, context _: Context) {}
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
