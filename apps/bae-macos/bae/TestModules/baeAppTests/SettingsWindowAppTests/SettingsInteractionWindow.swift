import AppKit
import ApplicationServices
import BaeKit
import BaeKitServices
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacServices
@testable import SettingsWindow
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
struct SettingsInteractionWindow {
    let window: NSWindow
    let host: NSView
    let app: FakeApp
    let counter: ViewWorkCounter

    static func open(
        _ pane: SettingsTab = .appearance,
        config: BridgeConfig = .fake(),
        seed: LibrarySessionSeed = .fake,
        appearance: AppearanceMode? = nil,
        animatesSystemAlerts: Bool = true,
        copySubsonicAddress: @escaping @MainActor (String) -> Void = { _ in },
        prepare: (FakeApp) -> Void = { _ in },
        body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await GridHost.alone {
            try await FakeApp.with(
                albums: [],
                config: config,
                seed: seed,
                prepare: prepare
            ) { app in
                let navigation = SettingsNavigation()
                navigation.selectedTab = pane
                let name = "SettingsInteractionWindow.\(UUID().uuidString)"
                let defaults = try #require(UserDefaults(suiteName: name))
                defer { defaults.removePersistentDomain(forName: name) }
                if let appearance {
                    defaults.set(appearance.rawValue, forKey: "appearance.mode")
                }

                let (controller, counter) = makeController(
                    app: app,
                    navigation: navigation,
                    defaults: defaults,
                    animatesSystemAlerts: animatesSystemAlerts,
                    copySubsonicAddress: copySubsonicAddress
                )
                let window = try #require(controller.window)
                defer {
                    window.close()
                    window.contentViewController = nil
                }
                let host = try #require(window.contentView)
                try await AppHostedWindow.putOnDisplay(window)
                window.animationBehavior = .none
                NSApp.activate(ignoringOtherApps: true)
                window.makeKeyAndOrderFront(nil)
                try await Wait.until(
                    notices: [
                        Wait.Notice(
                            NSWindow.didBecomeKeyNotification,
                            of: window
                        ),
                        Wait.Notice(
                            NSApplication.didBecomeActiveNotification,
                            of: NSApp
                        ),
                    ]
                ) { window.isKeyWindow && NSApp.isActive }
                let settings = Self(
                    window: window,
                    host: host,
                    app: app,
                    counter: counter
                )
                try await settings.settled()
                try await body(settings)
            }
        }
    }

    private static func makeController(
        app: FakeApp,
        navigation: SettingsNavigation,
        defaults: UserDefaults,
        animatesSystemAlerts: Bool,
        copySubsonicAddress: @escaping @MainActor (String) -> Void
    ) -> (HostingWindowController, ViewWorkCounter) {
        let counter = ViewWorkCounter()
        let updates = AppHost.delegate.requiredApplicationServices
            .checkForUpdatesViewModel
        let content = app.service
            .installEnvironment(
                MacSettingsWindow(
                    checkForUpdatesViewModel: updates,
                    onResetDevice: {},
                    onRestoreFromCode: {},
                    onRenameLibrary: {},
                    onRemoveLibrary: {},
                    copySubsonicAddress: copySubsonicAddress
                )
                .environment(navigation)
            )
            .appAppearance()
            .defaultAppStorage(defaults)
            .environment(\.viewWorkCounter, counter)
            .modalWindows(
                animatesSystemAlerts
                    ? app.modalWindows
                    : ModalWindows(
                        animates: false,
                        bugReporter: BugReports.recording()
                    )
            )

        let controller = HostingWindowController(
            content: content,
            contentSize: NSSize(width: 690, height: 600),
            sizing: [.minSize, .maxSize],
            bridging: [],
            configureWindow: { window in
                window.showOnlyWindowButtons()
                window.title = "Settings"
                window.identifier = ErrorAlertWindow.settings.identifier
            },
            onClose: {}
        )
        return (controller, counter)
    }

    func settled() async throws {
        try await Wait.untilSettled(window: window, fake: app.line) {
            // A sheet can attach before AppKit transfers keyboard focus.
            // Settings redraws its controls when that transfer completes.
            window.attachedSheet?.isKeyWindow ?? true
        }
    }

    func interact(
        _ interaction: Interaction,
        calls expected: [RecordedCall] = [],
        _ input: () async throws -> Void,
        check: () throws -> Void
    ) async throws {
        // Reading a control’s accessibility frame can schedule work of its
        // own. Finish the setup before measuring the person’s input.
        if !NSApp.isActive { NSApp.activate(ignoringOtherApps: true) }
        try await settled()
        let before = app.line.calls.all.count
        try await CountedInteraction.run("\(interaction)", counter: counter) {
            try await input()
            try await settled()
        }
        let over = WorkBudgets.overBudget(interaction, counter: counter)
        #expect(over.isEmpty, "\(interaction): \(over.joined(separator: "\n"))")
        #expect(Array(app.line.calls.all.dropFirst(before)) == expected)
        try check()
    }
}

extension SettingsInteractionWindow {
    func nodes(in window: NSWindow? = nil) throws -> [AccessibilityTree.Node] {
        let tree = try AccessibilityTree.read(
            of: self.window,
            subject: "Settings"
        )
        guard let window, window !== self.window else { return tree.nodes }
        return tree.nodes.filter { node in
            var parent = node.parent
            while let index = parent {
                let ancestor = tree.nodes[index]
                if ancestor.role == kAXSheetRole { return true }
                parent = ancestor.parent
            }
            return false
        }
    }

    func control(
        _ name: String,
        role: String,
        in window: NSWindow? = nil
    ) throws -> AccessibilityTree.Node {
        let nodes = try nodes(in: window)
        return try #require(
            nodes.first { $0.role == role && $0.controlName == name },
            "Settings has no \(role) named \(name): \(nodes.map { ($0.role, $0.controlName) })"
        )
    }

    func click(_ control: AccessibilityTree.Node, in window: NSWindow? = nil)
        throws
    {
        let target = window ?? self.window
        let inSettings = control.center(in: self.window)
        let screen = self.window.convertPoint(toScreen: inSettings)
        try HostedInput.click(
            at: target.convertPoint(fromScreen: screen),
            in: target
        )
    }

    func expectText(_ words: String, in window: NSWindow? = nil) throws {
        let spoken = try nodes(in: window)
            .compactMap { $0.textWords ?? $0.controlName }
        #expect(spoken.contains(words), "Expected \(words) in \(spoken)")
    }

    func expectLabel(containing words: String) throws {
        let spoken = try nodes().compactMap { $0.textWords ?? $0.controlName }
        #expect(
            spoken.contains { $0.contains(words) },
            "Expected \(words) in \(spoken)"
        )
    }

    /// Bring a control in the right-hand scroll view into view before counting.
    func reveal(_ name: String, role: String) async throws {
        try await reveal(control(name, role: role))
    }

    func reveal(_ node: AccessibilityTree.Node) async throws {
        let point = node.center(in: window)
        let scroll = try #require(
            SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? NSScrollView }
                .first { scroll in
                    let frame = scroll.convert(scroll.bounds, to: nil)
                    return frame.minX <= point.x && frame.maxX >= point.x
                }
        )
        let document = try #require(scroll.documentView)
        let local = document.convert(point, from: nil)
        document.scrollToVisible(
            NSRect(x: local.x - 1, y: local.y - 12, width: 2, height: 24)
        )
        try await settled()
    }

    func expectRadio(_ name: String, selected: Bool) throws {
        let radio = try control(name, role: kAXRadioButtonRole)
        guard case .number(let value) = radio.value else {
            Issue.record("The \(name) radio button has no accessibility value")
            return
        }
        #expect(value == (selected ? 1 : 0))
    }

    func expectSwitch(_ name: String, on: Bool) throws {
        let toggle = try control(name, role: kAXCheckBoxRole)
        guard case .number(let value) = toggle.value else {
            Issue.record(
                "The \(name) switch has no numeric accessibility value"
            )
            return
        }
        #expect(value == (on ? 1 : 0))
    }

    func changeSwitch(
        _ name: String,
        to on: Bool,
        _ interaction: Interaction,
        calls: [RecordedCall] = [],
        check: () throws -> Void = {}
    ) async throws {
        try expectSwitch(name, on: !on)
        let toggle = try control(name, role: kAXCheckBoxRole)
        try await interact(interaction, calls: calls) {
            try HostedSwitches.press(toggle, in: window)
        } check: {
            try expectSwitch(name, on: on)
            try check()
        }
    }

    func expectChoice(
        _ value: String,
        in popUp: String,
        of target: NSWindow? = nil
    ) throws {
        let control = try control(popUp, role: kAXPopUpButtonRole, in: target)
        guard case .text(let chosen) = control.value else {
            Issue.record("The \(popUp) pop-up has no accessibility value")
            return
        }
        #expect(chosen == value)
    }

    func choose(
        _ value: String,
        in popUp: String,
        _ interaction: Interaction,
        calls: [RecordedCall] = [],
        window target: NSWindow? = nil,
        check: () throws -> Void = {}
    ) async throws {
        let control = try control(popUp, role: kAXPopUpButtonRole, in: target)
        try await interact(interaction, calls: calls) {
            try click(control, in: target)
            try await Wait.untilSettled(
                "the \(popUp) menu to open",
                window: window,
                fake: app.line
            ) { OpenMenu.line(value) != nil }
            try pressMenuItem(value)
        } check: {
            try expectChoice(value, in: popUp, of: target)
            try check()
        }
    }

    func pressMenuItem(_ name: String) throws {
        let item = try #require(
            OpenMenu.line(name),
            "The menu shows \(OpenMenu.titles())"
        )
        try #require(item.accessibilityPerformPress())
    }

    func type(
        _ text: String,
        into field: AccessibilityTree.Node,
        in target: NSWindow? = nil
    ) throws {
        let target = target ?? window
        try click(field, in: target)
        let editor = try #require(target.firstResponder as? NSTextView)
        let selection = NSRange(
            location: 0,
            length: (editor.string as NSString).length
        )
        editor.insertText(text, replacementRange: selection)
    }

    func radio(_ name: String, in group: String) throws
        -> NSAccessibilityElement
    {
        let radios = SnapshotTestSupport.descendants(of: host)
            .compactMap { $0 as? MacRadioGroupAccessibility.RadioGroupView }
            .first { $0.accessibilityLabel() == group }?
            .accessibilityChildren()?
            .compactMap { $0 as? NSAccessibilityElement }
        return try #require(radios?.first { $0.accessibilityLabel() == name })
    }

    func point(of element: NSAccessibilityElement) throws -> NSPoint {
        let frame = window.convertFromScreen(element.accessibilityFrame())
        try #require(!frame.isEmpty)
        return NSPoint(x: frame.midX, y: frame.midY)
    }
}
