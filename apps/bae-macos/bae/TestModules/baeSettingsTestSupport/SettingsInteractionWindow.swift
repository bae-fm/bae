import AppKit
import ApplicationServices
import BaeKit
import BaeKitServices
import BaeKitViews
import FakeCore
import ScratchDefaults
import ShownClock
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
    let screen: HarnessWindow
    let host: NSView
    /// The library's own window, when the test opens it beside Settings.
    let main: NSWindow?
    /// The app's delegate, which opens with the library's own window.
    let delegate: AppDelegate?
    /// The page the Settings window is on, which another window can change.
    let navigation: SettingsNavigation
    /// The Settings window's file panels, and the folders it asked Finder for.
    let panels: SystemPanel.Asked

    var window: NSWindow { screen.window }
    var app: FakeApp { screen.app }

    /// Opens Settings on `pane` and runs `body`. With `withMainWindow`, the
    /// library's window opens beside it, and a control there that opens
    /// Settings brings forward the window under test, as the app does with
    /// the one Settings window a person has.
    static func open(
        _ pane: SettingsPage = .appearance,
        config: BridgeConfig = .fake(),
        seed: LibrarySessionSeed = .fake,
        restoreCode: BridgeRestoreCodeShare? = nil,
        appearance: AppearanceMode? = nil,
        copyText: CopyTextAction = CopyTextAction { _ in true },
        openURL: @escaping @MainActor (URL) -> OpenURLAction.Result = { _ in
            .handled
        },
        withMainWindow: Bool = false,
        outputs: (@MainActor (FakeApp) -> Outputs)? = nil,
        debounceClock: ManualClock = ManualClock(),
        clock: ShownClock = ShownClock(),
        updates: CheckForUpdatesViewModel? = nil,
        build: BuildStamp = .ofThisApp,
        prepare: (FakeApp) -> Void = { _ in },
        body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        let choices = Choices(
            pane: pane,
            appearance: appearance,
            copyText: copyText,
            openURL: openURL,
            outputs: outputs,
            debounceClock: debounceClock,
            clock: clock,
            updates: updates,
            build: build
        )
        try await GridHost.alone {
            try await FakeApp.with(
                albums: [],
                restoreCode: restoreCode,
                config: config,
                seed: seed,
                prepare: { app in
                    app.handle.fakePlayback.seedCastReceivers([])
                    prepare(app)
                }
            ) { app in
                // One store for both windows, as the app has one for all.
                let defaults = ScratchDefaults()
                if let appearance = choices.appearance {
                    defaults.set(
                        appearance.rawValue,
                        forKey: "appearance.mode"
                    )
                }
                if withMainWindow {
                    try await MainWindowOverDelegate.with(
                        app,
                        defaults: defaults
                    ) { main in
                        try await present(
                            app,
                            choices,
                            defaults: defaults,
                            over: main,
                            body
                        )
                    }
                }
                else {
                    try await present(
                        app,
                        choices,
                        defaults: defaults,
                        over: nil,
                        body
                    )
                }
            }
        }
    }

    private struct Choices {
        let pane: SettingsPage
        let appearance: AppearanceMode?
        /// Takes each text the panes copy, so a test writes nothing to the
        /// computer's pasteboard, and answers whether it was copied.
        let copyText: CopyTextAction
        /// Takes each address the panes open, so a test opens nothing on the
        /// computer, and answers whether it was opened.
        let openURL: @MainActor (URL) -> OpenURLAction.Result
        /// Gives the panes these outputs in place of the app's.
        let outputs: (@MainActor (FakeApp) -> Outputs)?
        /// The clock of the panes' debounced waits.
        let debounceClock: ManualClock
        /// The moment the panes show as now.
        let clock: ShownClock
        /// The update check in place of the app's, which a test does not
        /// start, as a development build does not.
        let updates: CheckForUpdatesViewModel?
        /// The build the About pane names.
        let build: BuildStamp
    }

    private struct Surroundings {
        let navigation: SettingsNavigation
        let defaults: UserDefaults
        let updates: CheckForUpdatesViewModel
        let panels: SystemPanel.Asked
    }

    private static func present(
        _ app: FakeApp,
        _ choices: Choices,
        defaults: UserDefaults,
        over main: MainWindowOverDelegate?,
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        let navigation = SettingsNavigation()
        navigation.selectedPage = choices.pane
        let counter = main?.counter ?? ViewWorkCounter()
        let panels = SystemPanel.Asked()
        let updater = SPUStandardUpdaterController(
            startingUpdater: false,
            updaterDelegate: nil,
            userDriverDelegate: nil
        )
        try await HarnessWindow.present(
            content(
                app: app,
                delegate: main?.delegate,
                counter: counter,
                surroundings: Surroundings(
                    navigation: navigation,
                    defaults: defaults,
                    updates: choices.updates
                        ?? CheckForUpdatesViewModel(updater: updater.updater),
                    panels: panels
                ),
                choices: choices
            ),
            on: app,
            size: NSSize(width: 690, height: 600),
            sizing: [.minSize, .maxSize],
            viewWork: counter,
            subject: "Settings",
            beside: main.map { [$0.window] } ?? [],
            configureWindow: Self.setUp
        ) { screen in
            let settings = Self(
                screen: screen,
                host: try #require(screen.window.contentView),
                main: main?.window,
                delegate: main?.delegate,
                navigation: navigation,
                panels: panels
            )
            if let main {
                // The window under test is the app's open Settings window.
                // A second controller over it would replace the object that
                // its views count their unfinished work on.
                main.delegate.settingsWindow = try #require(
                    screen.controller as? HostingWindowController
                )
                // The app's service keeps the chosen pane, which starts at
                // Appearance.
                if choices.pane == .library {
                    try settings.click(
                        settings.control("Library", role: kAXButtonRole)
                    )
                    try await settings.settled()
                }
                else {
                    try #require(choices.pane == .appearance)
                }
            }
            try await body(settings)
        }
    }

    /// The window as the app sets up its Settings window.
    private static func setUp(_ window: NSWindow) {
        window.showOnlyWindowButtons()
        window.title = "Settings"
        window.identifier = ErrorAlertWindow.settings.identifier
    }

    private static func content(
        app: FakeApp,
        delegate: AppDelegate?,
        counter: ViewWorkCounter,
        surroundings: Surroundings,
        choices: Choices
    ) -> ModalHosted<some View> {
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
            var panes = AnyView(
                MacSettingsWindow(
                    checkForUpdatesViewModel: surroundings.updates,
                    onResetDevice: { _, _ in },
                    onRestoreFromCode: { _ in },
                    onRenameLibrary: {},
                    onRemoveLibrary: {},
                    build: choices.build
                )
                .environment(surroundings.navigation)
            )
            if let outputs = choices.outputs?(app) {
                panes = AnyView(panes.environment(outputs))
            }
            settings = AnyView(app.service.installEnvironment(panes))
        }
        return
            settings
            .shownClock(choices.clock)
            .appAppearance()
            .environment(
                \.openURL,
                OpenURLAction { choices.openURL($0) }
            )
            // A popover's links open here too.
            .layerEnvironment {
                $0.environment(
                    \.openURL,
                    OpenURLAction { choices.openURL($0) }
                )
            }
            .defaultAppStorage(surroundings.defaults)
            .environment(\.viewWorkCounter, counter)
            .environment(\.filePanels, surroundings.panels)
            .environment(\.copyText, choices.copyText)
            .environment(\.debounceClock, DebounceClock(choices.debounceClock))
            .modalWindows(
                ModalWindows(
                    animates: false,
                    bugReporter: BugReports.recording()
                )
            )
    }
}

extension SettingsInteractionWindow {
    func interact(
        _ interaction: Interaction,
        calls expected: [RecordedCall] = [],
        _ input: () async throws -> Void,
        check: () throws -> Void
    ) async throws {
        try await screen.interact(
            interaction,
            calls: expected,
            input,
            check: check
        )
    }

    func interactHolding(
        _ interaction: Interaction,
        call: RecordedCall,
        then following: [RecordedCall] = [],
        input: () throws -> Void,
        whileHeld: () throws -> Void = {},
        check: () throws -> Void
    ) async throws {
        try await screen.interactHolding(
            interaction,
            call: call,
            then: following,
            input: input,
            whileHeld: whileHeld,
            check: check
        )
    }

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

    func expectLabel(containing words: String, in window: NSWindow? = nil)
        throws
    {
        let spoken = try spokenLines(in: window)
        #expect(
            spoken.contains { $0.contains(words) },
            "Expected \(words) in \(spoken)"
        )
    }

    /// Whether a label in `window` contains `words`.
    func says(_ words: String, in window: NSWindow? = nil) throws -> Bool {
        try spokenLines(in: window).contains { $0.contains(words) }
    }

    /// The labels in `window`, with a plain space where a line keeps two
    /// words together.
    private func spokenLines(in window: NSWindow?) throws -> [String] {
        try nodes(in: window)
            .compactMap { $0.textWords ?? $0.controlName }
            .map { $0.replacingOccurrences(of: "\u{00a0}", with: " ") }
    }

    /// Bring a control in the right-hand scroll view into view before counting.
    func reveal(_ name: String, role: String) async throws {
        try await reveal(control(name, role: role))
    }

    func settled() async throws {
        try await screen.settled()
    }

    /// Returns once the Settings window and the main window beside it have
    /// settled, a sheet over the main window taking the keys once it opens,
    /// and `condition` holds then.
    func settled(
        _ what: @autoclosure () -> String,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () throws -> Bool
    ) async throws {
        try await screen.settled(what(), file: file, line: line, condition)
    }

    /// Runs `body`, whose steps open a pop-up menu, type or ask a question,
    /// with the Settings window as the active app's key window
    /// (`HarnessWindow.withKeyFocus`).
    func withKeyFocus<Result>(_ body: () async throws -> Result)
        async throws -> Result
    {
        try await screen.withKeyFocus(body)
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
            try OpenMenu.press(value)
        } check: {
            try expectChoice(value, in: popUp, of: target)
            try check()
        }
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
        defaults: UserDefaults,
        _ body: (MainWindowOverDelegate) async throws -> Result
    ) async throws -> Result {
        let delegate = app.appDelegate()
        return try await PrimaryWindow.with(
            over: delegate,
            defaults: defaults
        ) { window, counter in
            try await body(
                MainWindowOverDelegate(
                    delegate: delegate,
                    window: window,
                    counter: counter
                )
            )
        }
    }
}
