import AppKit
import ApplicationServices
import BaeKit
import BaeKitViews
import Observation
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The keyboard's arrows in each kind of choice group.
@MainActor
@Suite("Arrow keys in choice groups")
struct ChoiceArrowKeysTests {
    @Test(arguments: [ChoiceKind.segments, .radioRows, .pictures])
    fileprivate func arrowsKeepChoiceFocusAfterReordering(
        kind: ChoiceKind
    ) async throws {
        let choices = Choices(kind.values)
        let counter = ViewWorkCounter()
        try await withChoices(kind, choices, counter: counter) {
            window,
            host in
            try await tab(in: window, host)
            // An arrow moves on before the last choice's answer is in, as
            // with a choice that a live query answers, and an arrow back to
            // the choice still selected chooses it.
            try await press(.rightArrow, in: window, host)
            try await press(.leftArrow, in: window, host)
            #expect(choices.asked == ["two", "one"])
            try await press(.rightArrow, in: window, host)
            try await press(.rightArrow, in: window, host)
            #expect(choices.asked == ["two", "one", "two", "three"])
            try choices.answer()
            try await SnapshotTestSupport.settle(host)
            #expect(try shownChoices(window) == ["three"])

            choices.reorder()
            try await SnapshotTestSupport.settle(host)
            #expect(try shownChoices(window) == ["three"])
            // Space chooses the choice that has the keyboard.
            try await press(.space, in: window, host)
            #expect(choices.asked.last == "three")
            try choices.answer()
            try await SnapshotTestSupport.settle(host)

            counter.startInteraction()
            try await press(.rightArrow, in: window, host)
            #expect(choices.asked.last == "two")
            try choices.answer()
            try await SnapshotTestSupport.settle(host)
            #expect(try shownChoices(window) == ["two"])
            #expect(counter.allWork.mapValues(\.bodies) == kind.bodiesPerArrow)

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
        let counter = ViewWorkCounter()
        try await withChoices(
            kind,
            choices,
            direction: .rightToLeft,
            counter: counter
        ) { window, host in
            try await tab(in: window, host)
            for (key, expected) in [
                (HostedInput.Key.rightArrow, values.count - 1),
                (.leftArrow, 0),
                (.leftArrow, 1),
            ] {
                counter.startInteraction()
                try await press(key, in: window, host)
                #expect(choices.asked.last == values[expected])
                try choices.answer()
                try await SnapshotTestSupport.settle(host)
                #expect(try shownChoices(window) == [values[expected]])
                #expect(
                    counter.allWork.mapValues(\.bodies) == kind.bodiesPerArrow
                )
            }
        }
    }

    @Test
    func theFocusedSwatchsRingIsACircle() async throws {
        let choices = Choices(ChoiceKind.accents.values)
        try await withChoices(
            .accents,
            choices,
            counter: ViewWorkCounter()
        ) { window, host in
            let disc = try #require(
                try frames(of: kAXRadioButtonRole, in: window).first
            )
            let beside = NSPoint(x: disc.minX - 1.5, y: disc.midY)
            let corner = disc.origin
            try await tab(in: window, host)
            let focused = try SnapshotTestSupport.bitmap(of: host)
            // The next Tab leaves the group.
            try await tab(in: window, host)
            let unfocused = try SnapshotTestSupport.bitmap(of: host)
            #expect(
                try colour(focused, beside, host)
                    != colour(unfocused, beside, host)
            )
            #expect(
                try colour(focused, corner, host)
                    == colour(unfocused, corner, host)
            )
        }
    }

    /// A choice of a name of another width moves the discs.
    @Test
    func theAccentsRadioButtonsStayOnTheirDiscs() async throws {
        let choices = Choices(ChoiceKind.accents.values)
        try await withChoices(
            .accents,
            choices,
            counter: ViewWorkCounter()
        ) { window, host in
            let before = try frames(of: kAXRadioButtonRole, in: window)
            try await tab(in: window, host)
            try await press(.rightArrow, in: window, host)
            try choices.answer()
            try await SnapshotTestSupport.settle(host)

            let group = try #require(
                try frames(of: kAXRadioGroupRole, in: window).first
            )
            let discs = try frames(of: kAXRadioButtonRole, in: window)
            #expect(discs != before)
            // The last disc ends the picker, to within the pixel grid.
            let last = try #require(discs.last)
            #expect(abs(last.maxX - group.maxX) < 1)
        }
    }

    /// The colour at `point` of `host`, from its top left, in `bitmap`.
    private func colour(
        _ bitmap: NSBitmapImageRep,
        _ point: NSPoint,
        _ host: NSView
    ) throws -> NSColor {
        let scale = CGFloat(bitmap.pixelsWide) / host.bounds.width
        return try #require(
            bitmap.colorAt(x: Int(point.x * scale), y: Int(point.y * scale))
        )
    }

    /// The frames of the window's elements of `role`, from its top left.
    private func frames(of role: String, in window: NSWindow) throws
        -> [CGRect]
    {
        try AccessibilityTree.read(of: window, subject: "the choices").nodes
            .filter { $0.role == role }
            .map {
                CGRect(x: $0.x, y: $0.y, width: $0.width, height: $0.height)
            }
    }

    /// The names of the radio buttons that the window shows as selected.
    private func shownChoices(_ window: NSWindow) throws -> [String] {
        try AccessibilityTree.read(of: window, subject: "the choices").nodes
            .filter { node in
                guard node.role == kAXRadioButtonRole,
                    case .number(let value) = node.value
                else { return false }
                return value == 1
            }
            .compactMap(\.controlName)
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
        direction: LayoutDirection = .leftToRight,
        counter: ViewWorkCounter,
        _ body: (NSWindow, NSView) async throws -> Void
    ) async throws {
        let size = NSSize(width: 480, height: 320)
        try await SnapshotTestSupport.withHostedWindow(
            ChoicesProbe(kind: kind, choices: choices)
                .frame(width: size.width, height: size.height)
                .environment(\.layoutDirection, direction)
                .environment(\.choiceFocus, .edit)
                .environment(\.viewWorkCounter, counter)
                .environment(BugReports.recording()),
            size: size
        ) { window, host in
            try await takeTheKeyboard(window, host)
            try await body(window, host)
        }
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

    /// The bodies that one arrow press and its answer run: the group's for
    /// each of the two, and each radio row's with them.
    var bodiesPerArrow: [String: Int] {
        switch self {
        case .segments: ["MacSegmentedControl": 2]
        case .radioRows:
            [
                "MacRadioRows": 2, "MacRadioRow": 6, "MacRadio": 2,
                "MacRadioMark": 2,
            ]
        case .pictures: ["MacPictureChoice": 2, "MacRadioMark": 2]
        case .accents: ["MacAccentPicker": 2]
        }
    }
}

@MainActor
@Observable
private final class Choices {
    private(set) var values: [String]
    private(set) var selected: String
    /// The choices asked for, in order. `selected` changes as the test
    /// answers one.
    private(set) var asked: [String] = []
    /// The presses of Space after the group.
    private(set) var pressedAfter = 0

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

    func reorder() {
        values.reverse()
    }

    func pressAfter() {
        pressedAfter += 1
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
                    choices.pressAfter()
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
                choices.values.map { value in
                    .init(
                        value,
                        .init(
                            title: Text(verbatim: value),
                            accessibilityLabel: value
                        )
                    )
                },
                selected: choices.selected,
                choose: { choices.choose($0) }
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
