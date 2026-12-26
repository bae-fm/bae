import AppKit
import ApplicationServices
import BaeKit
import BaeKitViews
import Observation
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

extension ButtonsChoicesTests {
    @Test(
        "Tab reaches the control while Keyboard navigation is on, and Space acts once",
        arguments: TabbedControl.allCases
    )
    fileprivate func spaceActsOnceOnTheControlThatTabReaches(
        _ control: TabbedControl
    ) async throws {
        let presses = Presses()
        let counter = ViewWorkCounter()
        try await SnapshotTestSupport.withHostedWindow(
            TabbedControlFixture(control: control, presses: presses)
                .appearance(mode: .dark, accent: .orchid, tone: .midnight)
                .environment(\.viewWorkCounter, counter),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            try await checkTabAndSpace(
                in: window,
                host,
                counter: counter,
                stop: control.stop
            ) {
                #expect(presses.count == 1)
                #expect(presses.isOn == (control == .checkbox))
                #expect(
                    counter.allWork.mapValues(\.bodies)
                        == control.bodiesPerPress
                )
            }
        }
    }

    @Test("keyboard focus rings a round button with an outline")
    func keyboardFocusRingsARoundButtonWithAnOutline() async throws {
        let counter = ViewWorkCounter()
        try await SnapshotTestSupport.withHostedWindow(
            MacMoreMenu(look: .overlay()) {
                MacMenuItem("Details…") {}
            }
            .frame(width: Self.size.width, height: Self.size.height)
            .appearance(mode: .dark, accent: .orchid, tone: .midnight)
            .environment(\.viewWorkCounter, counter),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let button = try #require(
                AccessibilityTree.read(of: window, subject: "the button").nodes
                    .first { $0.controlName == "More" }
            )
            .frame
            let unfocused = try SnapshotTestSupport.bitmap(of: host)

            try await SnapshotTestSupport.withKeyboardNavigation(in: window) {
                counter.startInteraction()
                HostedInput.selectNextKey(in: window)
                try await SnapshotTestSupport.settle(host)
                #expect(counter.bodyRuns == [:])
                let focused = try SnapshotTestSupport.bitmap(of: host)
                // Whether the focus draws at `x` and `y` from the button's
                // top left corner.
                @MainActor
                func drawn(_ x: CGFloat, _ y: CGFloat) throws -> Bool {
                    let point = NSPoint(x: button.minX + x, y: button.minY + y)
                    return try SnapshotTestSupport.colour(
                        in: focused,
                        at: point,
                        of: host
                    )
                        != SnapshotTestSupport.colour(
                            in: unfocused,
                            at: point,
                            of: host
                        )
                }
                let middle = button.height / 2
                // The ring is 3 points wide, outside the button, and leaves
                // its fill.
                #expect(try drawn(-1.5, middle))
                #expect(try !drawn(-4.5, middle))
                #expect(try !drawn(1.5, middle))
                // A circle leaves the corner of the button's square.
                #expect(try !drawn(0, 0))
            }
        }
    }

    /// Checks that Tab passes the hosted control by while Keyboard navigation
    /// is off, and that with it on Tab reaches it, as `stop` says, and gives
    /// it the ring, and Space acts on it. `acted` checks what the one press of
    /// Space did.
    func checkTabAndSpace(
        in window: NSWindow,
        _ host: NSView,
        counter: ViewWorkCounter,
        stop: TabStop,
        acted: @MainActor () throws -> Void
    ) async throws {
        let resting = try SnapshotTestSupport.picture(of: host)
        HostedInput.selectNextKey(in: window)
        try await SnapshotTestSupport.settle(host)
        #expect(try SnapshotTestSupport.picture(of: host) == resting)

        // Space acts, and the accessibility tree names the focused element,
        // only in the key window.
        try await SnapshotTestSupport.withKeyboardNavigation(in: window) {
            try await SnapshotTestSupport.withKeyWindow(
                window,
                settle: { try await SnapshotTestSupport.settle(host) }
            ) {
                try await SnapshotTestSupport.settle(host)
                let unfocused = try SnapshotTestSupport.picture(of: host)
                counter.startInteraction()
                HostedInput.selectNextKey(in: window)
                try await SnapshotTestSupport.settle(host)
                #expect(
                    try SnapshotTestSupport.picture(of: host) != unfocused
                )
                #expect(counter.bodyRuns == stop.bodies)
                let reached =
                    try AccessibilityTree.read(
                        of: window,
                        subject: "the control"
                    )
                    .nodes.filter { $0.focused == true }
                    .map { "\($0.role) \($0.controlName ?? "unnamed")" }
                #expect(reached.contains(stop.named), "\(reached)")

                counter.startInteraction()
                try HostedInput.keyDown(.space, in: window)
                try await SnapshotTestSupport.settle(host)
                try acted()
            }
        }
    }
}

/// What Tab's move to a control gives.
struct TabStop {
    /// The role and name of the focused control.
    let named: String
    /// The bodies that the move runs.
    var bodies: [String: Int] = [:]
}

/// A control that Tab reaches and Space presses, other than the switch.
private enum TabbedControl: CaseIterable {
    case button, checkbox

    var stop: TabStop {
        switch self {
        case .button: TabStop(named: "\(kAXButtonRole) Press")
        case .checkbox:
            TabStop(
                named: "\(kAXCheckBoxRole) Check",
                bodies: [
                    "AccentCheckboxStyle.Row": 1, "AccentCheckboxStyle.Box": 1,
                ]
            )
        }
    }

    /// The bodies that one press runs.
    var bodiesPerPress: [String: Int] {
        switch self {
        case .button: [:]
        case .checkbox:
            [
                "MacCheckbox": 1, "AccentCheckboxStyle.Row": 1,
                "AccentCheckboxStyle.Box": 1,
            ]
        }
    }
}

/// The presses of the button or the checkbox, and whether it is checked.
@MainActor
@Observable
private final class Presses {
    var count = 0
    var isOn = false
}

private struct TabbedControlFixture: View {
    let control: TabbedControl
    let presses: Presses

    var body: some View {
        Group {
            switch control {
            case .button:
                MacButton("Press") { presses.count += 1 }
            case .checkbox:
                MacCheckbox(
                    "Check",
                    isOn: Binding(
                        get: { presses.isOn },
                        set: {
                            presses.isOn = $0
                            presses.count += 1
                        }
                    )
                )
            }
        }
        .frame(
            maxWidth: .infinity,
            maxHeight: .infinity
        )
    }
}
