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

@MainActor
@Suite("Buttons and choices")
struct ButtonsChoicesTests {
    private static let size = NSSize(width: 100, height: 60)

    /// The switch's track, in the middle of the window.
    private static let track = NSRect(x: 34, y: 21, width: 32, height: 18)

    /// No step presses Tab or Space. AppKit puts a button, and so the switch,
    /// in Tab's order while macOS's Keyboard navigation setting is on, which
    /// it reads from the person's global preferences: a test can't set it for
    /// its own process. Space runs the button's action, as the click does.
    @Test(
        "A click and a screen reader's press each turn the switch once",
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
            #expect(setting.turns == [true, false])
            #expect(try knobIsOn(host) == false)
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

    @Test(arguments: [ChoiceKind.segments, .radioRows, .pictures])
    fileprivate func arrowsKeepChoiceFocusAfterReordering(
        kind: ChoiceKind
    ) async throws {
        let choices = Choices(kind.values)
        try await withChoices(kind, choices) { window, host in
            try await tab(in: window, host)
            // The keyboard moves on before the choice's answer is in, as
            // with a choice that a live query answers.
            try await press(.rightArrow, in: window, host)
            try await press(.rightArrow, in: window, host)
            #expect(choices.asked == ["two", "three"])
            try choices.answer()
            try await SnapshotTestSupport.settle(host)

            choices.values.reverse()
            try await SnapshotTestSupport.settle(host)
            try await press(.rightArrow, in: window, host)
            #expect(choices.asked == ["two", "three", "two"])
            try choices.answer()
            try await SnapshotTestSupport.settle(host)

            // The group is one stop: Tab enters it again, and the next Tab
            // leaves it.
            try await takeTheKeyboard(window, host)
            try await tab(in: window, host)
            try await tab(in: window, host)
            try await press(.space, in: window, host)
            #expect(choices.pressedAfter == 1)
        }
    }

    @Test(arguments: ChoiceKind.allCases)
    fileprivate func horizontalArrowsFollowRightToLeftChoices(
        kind: ChoiceKind
    ) async throws {
        let values = kind.values
        let choices = Choices(values)
        try await withChoices(kind, choices, .rightToLeft) { window, host in
            try await tab(in: window, host)
            for (key, expected) in [
                (HostedInput.Key.rightArrow, values.count - 1),
                (.leftArrow, 0),
                (.leftArrow, 1),
            ] {
                try await press(key, in: window, host)
                #expect(choices.asked.last == values[expected])
                try choices.answer()
                try await SnapshotTestSupport.settle(host)
            }
        }
    }

    /// Gives the hosted view the keyboard, from which Tab moves to a choice:
    /// a choice has no AppKit view of its own.
    private func takeTheKeyboard(
        _ window: NSWindow,
        _ host: NSView
    ) async throws {
        try #require(window.makeFirstResponder(host))
        try await SnapshotTestSupport.settle(host)
    }

    private func tab(in window: NSWindow, _ host: NSView) async throws {
        HostedInput.selectNextKey(in: window)
        try await SnapshotTestSupport.settle(host)
    }

    private func press(
        _ key: HostedInput.Key,
        in window: NSWindow,
        _ host: NSView
    ) async throws {
        try HostedInput.keyDown(key, in: window)
        try await SnapshotTestSupport.settle(host)
    }

    private func withChoices(
        _ kind: ChoiceKind,
        _ choices: Choices,
        _ direction: LayoutDirection = .leftToRight,
        _ body: (NSWindow, NSView) async throws -> Void
    ) async throws {
        let size = NSSize(width: 480, height: 320)
        try await SnapshotTestSupport.withHostedWindow(
            ChoicesProbe(kind: kind, choices: choices)
                .frame(width: size.width, height: size.height)
                .environment(\.layoutDirection, direction)
                .environment(\.choiceFocus, .edit)
                .environment(BugReports.recording()),
            size: size
        ) { window, host in
            try await takeTheKeyboard(window, host)
            try await body(window, host)
        }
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

private enum ChoiceKind: CaseIterable {
    case segments, radioRows, pictures, accents

    var values: [String] {
        switch self {
        case .segments, .radioRows, .pictures: ["one", "two", "three"]
        case .accents: AccentChoice.allCases.map(\.title)
        }
    }
}

@MainActor
@Observable
private final class Choices {
    var values: [String]
    private(set) var selected: String
    /// The choices asked for, in order. `selected` changes as the test
    /// answers one.
    private(set) var asked: [String] = []
    /// The presses of Space after the group.
    var pressedAfter = 0

    init(_ values: [String]) {
        self.values = values
        selected = values[0]
    }

    func choose(_ value: String) {
        asked.append(value)
    }

    func answer() throws {
        selected = try #require(asked.last)
    }
}

private struct ChoicesProbe: View {
    let kind: ChoiceKind
    let choices: Choices

    var body: some View {
        VStack {
            group
            // Tab reaches it with the Mac's Keyboard navigation off too.
            Text(verbatim: "After")
                .focusable(true, interactions: .edit)
                .onKeyPress(.space) {
                    choices.pressedAfter += 1
                    return .handled
                }
        }
    }

    @ViewBuilder
    private var group: some View {
        switch kind {
        case .segments:
            MacSegmentedControl(
                selection: Binding(
                    get: { choices.selected },
                    set: { choices.choose($0) }
                ),
                options: choices.values.map { (tag: $0, label: $0) }
            )
        case .radioRows:
            MacRadioRows(
                choices.values,
                selected: choices.selected,
                choose: { choices.choose($0) },
                words: { value in
                    .init(
                        title: Text(verbatim: value),
                        accessibilityLabel: value
                    )
                }
            )
        case .pictures:
            MacPictureChoice(
                label: "Picture",
                values: choices.values,
                selected: choices.selected,
                title: { $0 },
                onSelect: { choices.choose($0) },
                picture: { _ in Color.gray.frame(width: 40, height: 40) }
            )
        case .accents:
            MacAccentPicker(
                selected: accent(choices.selected),
                onSelect: { choices.choose($0.title) }
            )
        }
    }

    private func accent(_ title: String) -> AccentChoice {
        guard
            let accent = AccentChoice.allCases.first(where: {
                $0.title == title
            })
        else {
            preconditionFailure("every choice is an accent's title")
        }
        return accent
    }
}
