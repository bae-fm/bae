import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import SettingsWindow
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

final class WelcomeHost: FakeBridgeHost, @unchecked Sendable {
    let openError = Recorded<BridgeOpenError?>(nil)
    /// The handle of the library opened last from this Mac's list.
    let openedHandle = Recorded<FakeAppHandle?>(nil)
    private let closing = Recorded<FakeLibraryClosing?>(nil)
    private let opening = Recorded<BridgeLibraryOpening?>(nil)
    private let removalHandle = Recorded<FakeAppHandle?>(nil)
    private let creationSetup = Recorded<BridgeLibrarySetup?>(nil)

    func welcomeWiring() -> HostWiring {
        let base = wiring()
        return HostWiring(
            openProgress: { [self] in
                let progress = base.openProgress()
                opening.change { $0 = progress.opening }
                return progress
            },
            closingSteps: { [self] in
                let steps = base.closingSteps()
                closing.change { $0 = steps.closing as? FakeLibraryClosing }
                return steps
            },
            setupSteps: { [self] in
                let steps = base.setupSteps()
                creationSetup.change { $0 = steps.setup }
                return steps
            },
            resetSteps: base.resetSteps,
            unanswered: base.unanswered,
            openHandle: { [self] id, restore, progress in
                line.record(
                    "openForRemoval",
                    "\(id), \(restore), \(progressArgument(progress))"
                )
                let handle = try base.openHandle(id, restore, progress)
                removalHandle.change { $0 = handle as? FakeAppHandle }
                return handle
            }
        )
    }

    /// Makes the next confirmation of a reset of `libraryId` open the library.
    func succeedReset(of libraryId: String) {
        bootstrapError.change { $0 = nil }
        bootstrapResult.change { [line] in
            $0 = .opened(library: CreatedLibrary(id: libraryId, line: line))
        }
    }

    /// Whether `progress` is the one the app made for this open.
    func progressArgument(_ progress: BridgeLibraryOpening) -> String {
        progress === opening.value ? "progress" : "other progress"
    }

    /// Reports `step` on the closing the app gave the removal call.
    func showRemovalStep(
        _ step: BridgeClosingStep,
        key: String,
        unopenable: Bool = false
    ) throws {
        let closing = try #require(closing.value)
        let received =
            unopenable
            ? unopenableRemovalClosing.value
            : try #require(removalHandle.value).removalClosing.value
        #expect(received === closing)
        closing.steps.owe([
            BridgeFastValueChange(
                key: Data(),
                value: .closingStep(
                    progress: BridgeClosingProgress(step: step, key: key)
                )
            )
        ])
    }

    override func createLibrary(
        name: String?,
        creatorName: String,
        deviceName: String,
        setup: BridgeLibrarySetup
    ) async throws -> OpenedLibrary {
        let setupArgument =
            setup === creationSetup.value ? "setup" : "other setup"
        return try await line.call(
            "createLibrary",
            "\(String(reflecting: name)), \(creatorName), \(deviceName), \(setupArgument)"
        ) {
            let id = "new-library"
            libraries = [.fake(id: id, name: "New library", isActive: true)]
            return CreatedLibrary(id: id, line: line)
        }
    }
}

final class CreatedLibrary: OpenedLibrary, @unchecked Sendable {
    let id: String
    let line: OwedAnswers

    init(id: String, line: OwedAnswers) {
        self.id = id
        self.line = line
        super.init(noHandle: OpenedLibrary.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("use init(id:line:)")
    }

    override func libraryId() -> String { id }

    override func open(restorePlayback: Bool) throws -> AppHandle {
        line.record("openCreatedLibrary", "\(restorePlayback)")
        return FakeAppHandle(line: line, albumRows: [], libraryId: id)
    }
}

@MainActor
final class WelcomeWindow {
    let app: FakeWelcomeApp
    let host: WelcomeHost
    var window: NSWindow { app.window }
    var popover: NSWindow? {
        window.childWindows?.first { $0 is NSPanel && $0.isVisible }
    }
    private var callOffset = 0

    init(app: FakeWelcomeApp, host: WelcomeHost) {
        self.app = app
        self.host = host
    }

    static func with(
        libraries: [BridgeLibrary] = [],
        scannerCamera: @escaping ScannerCamera = { _ in .unavailable },
        prepare: (WelcomeHost) -> Void = { _ in },
        _ body: (WelcomeWindow) async throws -> Void
    ) async throws {
        let host = WelcomeHost(libraries: libraries)
        prepare(host)
        let openHandle = host.wiring().openHandle
        let openLocal: FakeWelcomeApp.OpenHandle = { id, restore, opening in
            host.line.record(
                "openLibrary",
                "\(id), \(restore), \(host.progressArgument(opening))"
            )
            if let error = host.openError.value { throw error }
            let handle = try openHandle(id, restore, opening)
            host.openedHandle.change { $0 = handle as? FakeAppHandle }
            return handle
        }
        try await FakeWelcomeApp.with(
            host: host,
            wiring: host.welcomeWiring(),
            scannerCamera: scannerCamera,
            openLocalHandle: openLocal
        ) { app in
            defer {
                #expect(throws: Never.self) { try HostedMenus.close() }
            }
            let welcome = WelcomeWindow(app: app, host: host)
            try await welcome.settle {
                if libraries.isEmpty {
                    return try welcome.control("Create new library…") != nil
                }
                return try welcome.shows("Your libraries")
            }
            try await body(welcome)
        }
    }

    func settle(_ condition: @MainActor () throws -> Bool = { true })
        async throws
    {
        let app = app
        try await Wait.untilSettled(
            window: window,
            fake: host.line,
            condition,
            libraryChange: { app.libraryChange }
        )
    }

    /// Runs `body` with the welcome window, or its sheet, as the active
    /// app's key window, and returns what `body` returns (`KeyFocusScope`).
    func withKeyFocus<Result>(_ body: () async throws -> Result)
        async throws -> Result
    {
        try await KeyFocusScope.run(
            window,
            key: window.attachedSheet,
            settle: { try await settle { !window.isKeyWindow } },
            body
        )
    }

    func count(
        _ interaction: Interaction,
        _ act: () async throws -> Void,
        until condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        callOffset = host.line.calls.all.count
        try await CountedInteraction.run(
            String(describing: interaction),
            counter: app.counter,
            settle: { try await settle() },
            body: {
                try await act()
                try await settle(condition)
            }
        )
        let over = WorkBudgets.overBudget(interaction, counter: app.counter)
        #expect(over.isEmpty, "\(interaction): \(over.joined(separator: "\n"))")
    }

}

extension WelcomeWindow {
    private var interactionCalls: ArraySlice<RecordedCall> {
        host.line.calls.all.dropFirst(callOffset)
    }

    func calls(_ name: String) -> [String] {
        interactionCalls.filter { $0.name == name }.map(\.arguments)
    }

    /// Returns once the app's call `name`, which the test holds, has reached
    /// the fake: the app makes it after steps that no settle counts, such as
    /// an alert's answer and the task that removes a library.
    func held(_ name: String) async throws {
        try await Wait.until("the app's \(name) call to reach the fake") {
            !calls(name).isEmpty
        }
    }

    func expectChooserReads() {
        #expect(
            interactionCalls.map(\.name).sorted() == [
                "listLibraries", "savedRestoreCodes",
            ]
        )
    }

    func openLibraryMenu() async throws {
        try press("More", role: "AXPopUpButton")
        try await settle { !OpenMenu.titles().isEmpty }
    }

    func askToRemove(_ title: String = "Remove…") async throws {
        try await openLibraryMenu()
        try OpenMenu.press(title)
        try await settle { window.attachedSheet != nil }
    }

    func openCodeSheet() async throws {
        try press("Enter code")
        try await settle { window.attachedSheet?.isKeyWindow == true }
    }

    /// Clicks the row of the library titled `title`. A click reaches the
    /// welcome's rows only while the window is key, so a case clicks in a key
    /// focus scope (`withKeyFocus`).
    func clickLibrary(_ title: String) throws {
        let node = try #require(try libraryRow(title))
        try click(node)
    }

    func click(_ node: AccessibilityTree.Node) throws {
        try HostedInput.click(node, in: window)
    }

    func libraryRow(_ title: String) throws -> AccessibilityTree.Node? {
        try nodes()
            .first {
                $0.textWords == title
                    || ($0.role == "AXButton" && $0.names.contains(title))
            }
    }

    /// Presses `title` and counts the work. `closesSheet` says that the press
    /// closes the window's sheet (`closeSheet`).
    func countPress(
        _ interaction: Interaction,
        _ title: String,
        role: String = "AXButton",
        closesSheet: Bool = false,
        until condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        let node = try button(title, role: role)
        try await settle()
        try await count(interaction) {
            if closesSheet {
                try closeSheet { try press(node) }
            }
            else {
                try press(node)
            }
        } until: {
            try condition()
        }
    }

    /// Runs `act`, which makes the window's sheet close, then lays the window
    /// out and expects the sheet to still be up. AppKit runs a run loop of its
    /// own to close a sheet, and can crash when a layout pass starts one.
    func closeSheet(_ act: () throws -> Void) throws {
        let sheet = try #require(window.attachedSheet)
        try act()
        window.layoutIfNeeded()
        #expect(
            window.attachedSheet === sheet,
            "the window's layout closed its sheet"
        )
    }

    func press(_ title: String, role: String = "AXButton") throws {
        try press(button(title, role: role))
    }

    private func button(_ title: String, role: String) throws
        -> AccessibilityTree.Node
    {
        let node = try #require(
            try control(title, role: role),
            "the window has no \(title) control"
        )
        try #require(node.enabled)
        return node
    }

    private func press(_ node: AccessibilityTree.Node) throws {
        try HostedInput.press(node, in: window.attachedSheet ?? window)
    }

    /// Clicks the field named `name` and types `text` in it.
    func fill(_ name: String, _ text: String) async throws {
        let found = try control(name, role: "AXTextField")
        let shown = try words()
        let field = try #require(found, "no \(name) field: \(shown)")
        try HostedInput.click(field, in: window.attachedSheet ?? window)
        try await settle()
        try type(text)
    }

    func type(_ text: String) throws {
        try HostedInput.type(text, in: window.attachedSheet ?? window)
    }

    /// The editor of the Enter code sheet's field while it has the keyboard.
    func codeEditor() -> NSTextView? {
        window.attachedSheet?.firstResponder as? NSTextView
    }

    func control(_ title: String, role: String = "AXButton") throws
        -> AccessibilityTree.Node?
    {
        try controls(title, role: role).first
    }

    func controls(_ title: String, role: String) throws -> [AccessibilityTree
        .Node]
    {
        try nodes().filter { $0.role == role && $0.names.contains(title) }
    }

    func shows(_ text: String) throws -> Bool {
        try nodes().contains { $0.textWords == text }
    }

    func words(in layer: NSWindow? = nil) throws -> [String] {
        try nodes(in: layer)
            .flatMap { node in
                let value: String? =
                    if case .text(let text)? = node.value { text }
                    else { nil }
                return node.names + [value].compactMap { $0 }
            }
    }

    func fieldValues() throws -> [String] {
        try nodes()
            .compactMap { node in
                guard case .text(let value)? = node.value
                else { return nil }
                return value
            }
    }

    private func nodes(in layer: NSWindow? = nil) throws -> [AccessibilityTree
        .Node]
    {
        try AccessibilityTree.read(
            of: layer ?? window,
            subject: "the welcome window"
        )
        .nodes
    }

}
