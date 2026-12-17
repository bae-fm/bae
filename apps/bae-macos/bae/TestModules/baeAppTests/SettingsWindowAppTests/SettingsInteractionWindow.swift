import AppKit
import ApplicationServices
import BaeKit
import BaeKitServices
import BaeKitViews
import FakeCore
import Sparkle
import SwiftUI
import Testing

@testable import MacComponents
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
    /// The library's own window, when the test opens it beside Settings.
    let main: NSWindow?

    static var defaultConfig: BridgeConfig {
        var config = BridgeConfig.fake()
        config.lookupCatalogs = [
            BridgeLookupCatalogSetting(
                catalog: .musicBrainz,
                availability: .on,
                canChange: false
            ),
            BridgeLookupCatalogSetting(
                catalog: .discogs,
                availability: .notConfigured,
                canChange: true
            ),
        ]
        return config
    }

    static func open(
        _ pane: SettingsTab = .appearance,
        config: BridgeConfig = defaultConfig,
        seed: LibrarySessionSeed = .fake,
        appearance: AppearanceMode? = nil,
        copySubsonicAddress: @escaping @MainActor (String) -> Void = { _ in },
        withMainWindow: Bool = false,
        prepare: (FakeApp) -> Void = { _ in },
        body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        let choices = Choices(
            pane: pane,
            appearance: appearance,
            copySubsonicAddress: copySubsonicAddress
        )
        try await GridHost.inForeground(using: AppHost.foregroundSession) {
            try await FakeApp.with(
                albums: [],
                config: config,
                seed: seed,
                prepare: { app in
                    app.handle.fakePlayback.seedCastReceivers([])
                    prepare(app)
                }
            ) { app in
                if withMainWindow {
                    try await MainWindowOverDelegate.with(app) { main in
                        try await present(app, choices, over: main, body)
                    }
                }
                else {
                    try await present(app, choices, over: nil, body)
                }
            }
        }
    }

    private struct Choices {
        let pane: SettingsTab
        let appearance: AppearanceMode?
        let copySubsonicAddress: @MainActor (String) -> Void
    }

    private struct Surroundings {
        let navigation: SettingsNavigation
        let defaults: UserDefaults
        let updates: CheckForUpdatesViewModel
    }

    private static func present(
        _ app: FakeApp,
        _ choices: Choices,
        over main: MainWindowOverDelegate?,
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        let navigation = SettingsNavigation()
        navigation.selectedTab = choices.pane
        let name = "SettingsInteractionWindow.\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: name))
        defer { defaults.removePersistentDomain(forName: name) }
        if let appearance = choices.appearance {
            defaults.set(appearance.rawValue, forKey: "appearance.mode")
        }
        let updater = SPUStandardUpdaterController(
            startingUpdater: false,
            updaterDelegate: nil,
            userDriverDelegate: nil
        )
        let (controller, counter) = makeController(
            app: app,
            delegate: main?.delegate,
            counter: main?.counter ?? ViewWorkCounter(),
            surroundings: Surroundings(
                navigation: navigation,
                defaults: defaults,
                updates: CheckForUpdatesViewModel(updater: updater.updater)
            ),
            copySubsonicAddress: choices.copySubsonicAddress
        )
        let window = try #require(controller.window)
        defer {
            window.close()
            window.contentViewController = nil
        }
        let host = try #require(window.contentView)
        try await showOnDisplay(window)
        let settings = Self(
            window: window,
            host: host,
            app: app,
            counter: counter,
            main: main?.window
        )
        try await settings.settled()
        if main != nil {
            // The app's service keeps the chosen pane.
            try #require(choices.pane == .library)
            try settings.click(
                settings.control("Library", role: kAXButtonRole)
            )
            try await settings.settled()
        }
        try await body(settings)
    }

    static func showOnDisplay(_ window: NSWindow) async throws {
        window.animationBehavior = .none
        try await AppHostedWindow.putOnDisplay(window)
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
        try await Wait.until(
            notices: [
                Wait.Notice(NSWindow.didBecomeKeyNotification, of: window),
                Wait.Notice(
                    NSApplication.didBecomeActiveNotification,
                    of: NSApp
                ),
            ]
        ) { window.isKeyWindow && NSApp.isActive }
    }

    private static func makeController(
        app: FakeApp,
        delegate: AppDelegate?,
        counter: ViewWorkCounter,
        surroundings: Surroundings,
        copySubsonicAddress: @escaping @MainActor (String) -> Void
    ) -> (HostingWindowController, ViewWorkCounter) {
        let settings: AnyView
        if let delegate {
            settings = AnyView(
                SettingsWindowRoot(
                    appDelegate: delegate,
                    checkForUpdatesViewModel: surroundings.updates
                )
                .environment(surroundings.navigation)
            )
        }
        else {
            settings = AnyView(
                app.service.installEnvironment(
                    MacSettingsWindow(
                        checkForUpdatesViewModel: surroundings.updates,
                        onResetDevice: {},
                        onRestoreFromCode: {},
                        onRenameLibrary: {},
                        onRemoveLibrary: {},
                        copySubsonicAddress: copySubsonicAddress
                    )
                    .environment(surroundings.navigation)
                )
            )
        }
        let content =
            settings
            .appAppearance()
            .defaultAppStorage(surroundings.defaults)
            .environment(\.viewWorkCounter, counter)
            .environment(\.debounceClock, ManualClock())
            .modalWindows(
                ModalWindows(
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

    func interactHolding(
        _ interaction: Interaction,
        call: RecordedCall,
        then following: [RecordedCall] = [],
        input: () throws -> Void,
        whileHeld: () throws -> Void = {},
        check: () throws -> Void
    ) async throws {
        let line = app.line
        let before = line.calls.all.count
        line.hold(call: call.name)
        defer { line.handOnHeld(call: call.name) }
        try await interact(interaction, calls: [call] + following) {
            try input()
            try await Wait.untilSettled(
                "the \(call.name) call to reach core",
                window: window,
                fake: line
            ) { line.calls.all.dropFirst(before).contains(call) }
            try whileHeld()
            try #require(line.handOnHeld(call: call.name))
        } check: {
            try check()
        }
    }

}

extension SettingsInteractionWindow {
    func nodes(in window: NSWindow? = nil) throws -> [AccessibilityTree.Node] {
        if let window, window !== self.window {
            return try AccessibilityTree.layerNodes(in: window)
        }
        return try AccessibilityTree.read(of: self.window, subject: "Settings")
            .nodes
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
        try HostedInput.click(control, in: window ?? self.window)
    }

    func expectText(_ words: String, in window: NSWindow? = nil) throws {
        let spoken = try nodes(in: window)
            .compactMap { $0.textWords ?? $0.controlName }
        #expect(spoken.contains(words), "Expected \(words) in \(spoken)")
    }

    func expectLabel(containing words: String) throws {
        let spoken = try nodes()
            .compactMap { $0.textWords ?? $0.controlName }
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

    @discardableResult
    func expectChoiceState(_ name: String, role: String, selected: Bool)
        throws -> AccessibilityTree.Node
    {
        let choice = try control(name, role: role)
        guard case .number(let value) = choice.value else {
            Issue.record(
                "The \(name) control has no numeric accessibility value"
            )
            return choice
        }
        #expect(value == (selected ? 1 : 0))
        return choice
    }

    @discardableResult
    func expectSwitch(_ name: String, on: Bool) throws -> AccessibilityTree.Node
    {
        try expectChoiceState(name, role: kAXCheckBoxRole, selected: on)
    }

    func changeSwitch(
        _ name: String,
        to on: Bool,
        _ interaction: Interaction,
        calls: [RecordedCall] = [],
        check: () throws -> Void = {}
    ) async throws {
        let toggle = try expectSwitch(name, on: !on)
        try await interact(interaction, calls: calls) {
            try click(toggle)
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
        try OpenMenu.press(name)
    }

    func type(
        _ text: String,
        into field: AccessibilityTree.Node,
        in target: NSWindow? = nil
    ) throws {
        let target = target ?? window
        try click(field, in: target)
        let editor = try #require(target.firstResponder as? NSTextView)
        let edit = try #require(
            NSApp.mainMenu?.item(withTitle: "Edit")?.submenu
        )
        edit.update()
        let selectAll = edit.indexOfItem(withTitle: "Select All")
        try #require(selectAll >= 0)
        edit.performActionForItem(at: selectAll)
        #expect(
            editor.selectedRange()
                == NSRange(
                    location: 0,
                    length: (editor.string as NSString).length
                )
        )
        try HostedInput.type(text, in: target)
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

/// The library's own window over the app's delegate, which Settings' actions
/// call. Its views count their work on the counter the Settings window shares.
@MainActor
private struct MainWindowOverDelegate {
    let delegate: AppDelegate
    let window: NSWindow
    let counter: ViewWorkCounter

    static func with<Result>(
        _ app: FakeApp,
        _ body: (MainWindowOverDelegate) async throws -> Result
    ) async throws -> Result {
        let delegate = app.appDelegate()
        let folder = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        let recorder = try MotionRecorder(folder: folder)
        defer {
            do {
                try FileManager.default.removeItem(at: folder)
            }
            catch {
                Issue.record(error, "the recorder's folder was not removed")
            }
        }
        let controller = MainWindowController(
            appDelegate: delegate,
            library: { [unowned delegate] in
                delegate.appService?.mainAppMenuTarget
            },
            motionRecorder: recorder,
            filePanels: SystemPanel.Asked(),
            allowsAnimations: false,
            onClose: {}
        )
        let window = try #require(controller.window)
        defer {
            delegate.prepareForLibraryShutdown()
            if let sheet = window.attachedSheet { window.endSheet(sheet) }
            window.close()
            window.contentViewController = nil
        }
        try await AppHostedWindow.putOnDisplay(window)
        window.animationBehavior = .none
        controller.showWindow(nil)
        return try await body(
            MainWindowOverDelegate(
                delegate: delegate,
                window: window,
                counter: recorder.viewWork
            )
        )
    }
}

extension SettingsInteractionWindow {
    func settled() async throws {
        for shown in [window] + (main.map { [$0] } ?? []) {
            try await Wait.untilSettled(
                window: shown,
                fake: app.line,
                waitForWindow: {
                    try await waitForSheetFocus(of: shown, before: $0)
                }
            )
        }
    }

    private func waitForSheetFocus(
        of shown: NSWindow,
        before deadline: ContinuousClock.Instant
    ) async throws {
        guard let sheet = shown.attachedSheet, !sheet.isKeyWindow else {
            return
        }
        try await Wait.until(
            notices: [
                Wait.Notice(NSWindow.didBecomeKeyNotification, of: sheet),
                Wait.Notice(NSWindow.didEndSheetNotification, of: shown),
            ],
            by: deadline
        ) {
            sheet.isKeyWindow || shown.attachedSheet !== sheet
        }
    }
}
