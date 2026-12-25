import AppKit
import ApplicationServices
import BaeKit
import BaeKitViews
import Observation
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
@Suite("Buttons and choices")
struct ButtonsChoicesTests {
    private static let size = NSSize(width: 100, height: 60)

    /// The switch's track, in the middle of the window.
    private static let track = NSRect(x: 34, y: 21, width: 32, height: 18)

    /// Beside the track's left end, where only the focus ring draws.
    private static let ring = NSRect(x: 31, y: 29, width: 3, height: 2)

    @Test(
        "A click, Space and a screen reader's press each turn the switch once",
        AppHost.foreground
    )
    func switchMovesOncePerActivationAndStopsRequestingFrames() async throws {
        let setting = SwitchSetting()
        let counter = ViewWorkCounter()
        try await SnapshotTestSupport.withHostedWindow(
            SwitchFixture(setting: setting)
                .appearance(mode: .dark, accent: .orchid, tone: .midnight)
                .environment(\.viewWorkCounter, counter),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            #expect(try knobIsOn(host) == false)
            let center = NSPoint(
                x: Self.size.width / 2,
                y: Self.size.height / 2
            )

            counter.startInteraction()
            try HostedInput.sendPointer(.leftMouseDown, at: center, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(setting.turns == [])
            #expect(try knobIsOn(host) == false)
            try HostedInput.sendPointer(.leftMouseUp, at: center, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(setting.turns == [true])
            #expect(try knobIsOn(host))
            #expect(counter.work(of: "MacSwitch")?.bodies == 1)

            // macOS puts a button, and so the switch, in Tab's order while
            // its Keyboard navigation setting is on. No process can set it,
            // so the case expects what this Mac's setting gives.
            let reached = NSApp.isFullKeyboardAccessEnabled
            let unfocused = try ringColour(host)
            HostedInput.selectNextKey(in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(try (ringColour(host) != unfocused) == reached)

            counter.startInteraction()
            try HostedInput.keyDown(.space, in: window)
            try await SnapshotTestSupport.settle(host)
            let afterSpace = reached ? [true, false] : [true]
            #expect(setting.turns == afterSpace)
            #expect(try knobIsOn(host) == !reached)
            #expect(
                counter.work(of: "MacSwitch")?.bodies == (reached ? 1 : nil)
            )

            counter.startInteraction()
            try await SnapshotTestSupport.settle(host)
            #expect(counter.work(of: "MacSwitch") == nil)

            counter.startInteraction()
            let switches = try AccessibilityTree.elements(
                of: window,
                roles: [kAXCheckBoxRole],
                subject: "the switch"
            )
            #expect(switches.count == 1)
            #expect(
                AXUIElementPerformAction(
                    try #require(switches.first),
                    kAXPressAction as CFString
                ) == .success
            )
            try await SnapshotTestSupport.settle(host)
            #expect(setting.turns == afterSpace + [reached])
            #expect(try knobIsOn(host) == reached)
            #expect(counter.work(of: "MacSwitch")?.bodies == 1)
        }
    }

    /// Whether the white knob is at the track's right end, the end that is
    /// on, after checking that it is at one end and not the other.
    private func knobIsOn(_ host: NSView) throws -> Bool {
        let drawn = try SnapshotTestSupport.bitmap(of: host, in: Self.track)
        // The knob's middle is 9 points in from either end of the track.
        let ends = try [9.0 / 32, 23.0 / 32]
            .map { part in
                let colour = try SnapshotTestSupport.colour(
                    in: drawn,
                    across: part
                )
                return colour.redComponent > 0.9 && colour.greenComponent > 0.9
                    && colour.blueComponent > 0.9
            }
        #expect(ends[0] != ends[1])
        return ends[1]
    }

    private func ringColour(_ host: NSView) throws -> NSColor {
        try SnapshotTestSupport.colour(
            in: SnapshotTestSupport.bitmap(of: host, in: Self.ring),
            across: 0.5
        )
    }
}

/// The value the switch shows, and each value it was turned to.
@MainActor
@Observable
private final class SwitchSetting {
    var isOn = false
    var turns: [Bool] = []
}

private struct SwitchFixture: View {
    let setting: SwitchSetting

    @State
    private var action = SwitchAction()

    var body: some View {
        MacSwitch(
            "Restore on launch",
            isOn: setting.isOn,
            action: action
        ) { isOn in
            setting.turns.append(isOn)
            setting.isOn = isOn
        }
        .frame(
            maxWidth: .infinity,
            maxHeight: .infinity
        )
    }
}
