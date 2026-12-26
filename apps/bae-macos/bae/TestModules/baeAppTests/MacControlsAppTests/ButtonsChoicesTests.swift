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
    static let size = NSSize(width: 100, height: 60)

    /// The switch's track, in the middle of the window.
    private static let track = NSRect(x: 34, y: 21, width: 32, height: 18)

    @Test(
        "Space, a click and a screen reader's press each turn the switch once"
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

            // First: the tree names no focus on a switch that it has already
            // given a screen reader while the app was inactive.
            try await checkTabAndSpace(
                in: window,
                host,
                counter: counter,
                stop: TabStop(named: "\(kAXCheckBoxRole) Restore on launch")
            ) {
                #expect(setting.turns == [true])
                let isOn = try knobIsOn(host)
                #expect(isOn)
                #expect(counter.work(of: "MacSwitch")?.bodies == 1)
            }

            let center = NSPoint(
                x: Self.size.width / 2,
                y: Self.size.height / 2
            )
            try await SnapshotTestSupport.settle(host)
            counter.startInteraction()
            try HostedInput.sendPointer(.leftMouseDown, at: center, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(setting.turns == [true])
            #expect(try knobIsOn(host))
            try HostedInput.sendPointer(.leftMouseUp, at: center, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(setting.turns == [true, false])
            #expect(try knobIsOn(host) == false)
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
            #expect(setting.turns == [true, false, true])
            #expect(try knobIsOn(host))
            #expect(counter.work(of: "MacSwitch")?.bodies == 1)
        }
    }

    @Test("a boxed icon button mixes primary text into its fill on hover")
    func boxedIconButtonMixesPrimaryTextIntoItsFillOnHover() async throws {
        let size = NSSize(width: 80, height: 80)
        // A point of the button's fill, left of its glyph.
        let sample = CGPoint(
            x: (size.width - BoxedIconButtonStyle.Size.control.side) / 2 + 3,
            y: size.height / 2
        )
        // What `host` draws at the sample, which lies at half its height.
        @MainActor
        func fill(of host: NSView) throws -> NSColor {
            try SnapshotTestSupport.colour(
                in: SnapshotTestSupport.bitmap(of: host),
                across: sample.x / size.width
            )
        }
        // The fill with 15 percent of the text colour over it.
        let mixed = try await SnapshotTestSupport.withHostedWindow(
            Rectangle()
                .fill(Theme.control)
                .overlay(Theme.textPrimary.opacity(0.15))
                .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            window.appearance = NSAppearance(named: .aqua)
            try await SnapshotTestSupport.settle(host)
            return try fill(of: host)
        }

        let counter = ViewWorkCounter()
        try await SnapshotTestSupport.withHostedWindow(
            MacIconButton(
                symbol: "shuffle",
                label: "Shuffle",
                iconSize: .large,
                look: .boxed(small: false)
            ) {}
            .frame(width: size.width, height: size.height)
            .environment(\.viewWorkCounter, counter),
            size: size
        ) { window, host in
            window.appearance = NSAppearance(named: .aqua)
            try await SnapshotTestSupport.settle(host)
            #expect(try fill(of: host) != mixed)

            counter.startInteraction()
            try HostedInput.hover(
                at: host.convert(sample, to: nil),
                in: host,
                of: window
            )
            try await SnapshotTestSupport.settle(host)

            #expect(try fill(of: host) == mixed)
            #expect(counter.bodyRuns == ["BoxedIconFace": 1])
        }
    }

    @Test("choices that do not fill keep their width in a column")
    func choicesThatDoNotFillKeepTheirWidthInAColumn() async throws {
        let size = NSSize(width: 640, height: 80)
        var width: CGFloat = 0
        try await SnapshotTestSupport.withHostedWindow(
            VStack(alignment: .leading) {
                MacSegmentedControl(segments: [
                    .init(label: "One", systemImage: nil, isSelected: true),
                    .init(label: "Two", systemImage: nil),
                ])
                .onGeometryChange(for: CGFloat.self) {
                    $0.size.width
                } action: {
                    width = $0
                }
            }
            .frame(width: 600, alignment: .leading),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let choices = try #require(
                SnapshotTestSupport.descendants(of: host)
                    .compactMap {
                        $0 as? MacRadioGroupAccessibility.RadioGroupView
                    }
                    .first
            )
            // The track ends its own padding after its last choice.
            #expect(abs(width - (choices.frame.width + 6)) < 0.5)
            #expect(width < 600)
        }
    }

    @Test(
        "named choice groups expose one selected child",
        arguments: ChoiceGroup.allCases
    )
    func namedChoiceGroupsExposeOneSelectedChild(
        _ choices: ChoiceGroup
    ) async throws {
        let tree = try await SnapshotTestSupport.withHostedWindow(
            choices.view.padding(),
            size: NSSize(width: 480, height: 200)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            return try AccessibilityTree.read(
                of: window,
                subject: "named choice groups"
            )
        }

        let group = try #require(
            tree.nodes.firstIndex {
                $0.role == NSAccessibility.Role.radioGroup.rawValue
                    && $0.names.contains(choices.name)
            },
            "\(tree.nodes.map { "\($0.role) \($0.names)" })"
        )
        let selected =
            AccessibilityTree.nodes(under: group, in: tree.nodes)
            .filter { $0.selected == true }
        #expect(selected.count == 1, "\(selected)")
        #expect(
            selected.first?.role
                == NSAccessibility.Role.radioButton.rawValue
        )
        #expect(selected.first?.names.contains(choices.chosen) == true)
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
}

/// A named group of choices with one of them selected.
enum ChoiceGroup: CaseIterable {
    case detail
    case accent

    /// The name a screen reader reads the group by.
    var name: String {
        switch self {
        case .detail: "Detail"
        case .accent: "Accent"
        }
    }

    /// The name of the selected choice.
    @MainActor
    var chosen: String {
        switch self {
        case .detail: "More detail"
        case .accent: AccentChoice.mint.title
        }
    }

    @MainActor
    @ViewBuilder
    var view: some View {
        switch self {
        case .detail:
            MacPictureChoice(
                label: name,
                values: [false, true],
                selected: true,
                title: { $0 ? chosen : "Less detail" },
                onSelect: { _ in },
                picture: { _ in
                    Color.gray.frame(width: 40, height: 40)
                }
            )
        case .accent:
            MacAccentPicker(selected: .mint, onSelect: { _ in })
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
    private var action = LatestActionSlot<@MainActor (Bool) -> Void>()

    var body: some View {
        MacSwitch(
            "Restore on launch",
            isOn: setting.isOn,
            set: action.keep(turn)
        )
        .frame(
            maxWidth: .infinity,
            maxHeight: .infinity
        )
    }

    private func turn(to isOn: Bool) {
        setting.turns.append(isOn)
        setting.isOn = isOn
    }
}
