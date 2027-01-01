import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import SettingsWindow
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

final class WelcomeHost: FakeBridgeHost, @unchecked Sendable {
    let openError = Recorded<BridgeOpenError?>(nil)
    /// Holds an open by id until the test signals it, so the test can act
    /// while the library opens.
    let openGate = Recorded<DispatchSemaphore?>(nil)
    /// How creating a library fails, when a test says it does.
    let createError = Recorded<BridgeError?>(nil)
    /// How each removal of a library that opens fails, while a test says
    /// that they do.
    let removalError = Recorded<BridgeError?>(nil)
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
                guard let fake = handle as? FakeAppHandle else {
                    throw line.fail(
                        "The wiring opened a handle that is not a fake's"
                    )
                }
                fake.removal.error.change { $0 = removalError.value }
                removalHandle.change { $0 = fake }
                return handle
            }
        )
    }

    /// Makes the next confirmation of a reset of `libraryId` open the library.
    func succeedReset(of libraryId: String) {
        bootstrapError.change { $0 = nil }
        bootstrapResult.change { [line] in
            $0 = .opened(
                library: FakeOpenedLibrary(id: libraryId, line: line)
            )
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
            ? removals.unopenableClosing.value
            : try #require(removalHandle.value).removal.closing.value
        #expect(received === closing)
        closing.steps.owe([
            BridgeFastValueChange(
                key: Data(),
                value: .closingStep(
                    progress: BridgeClosingProgress(
                        step: step,
                        key: key,
                        fraction: nil
                    )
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
        return try await line.cancellableCall(
            "createLibrary",
            "\(String(reflecting: name)), \(creatorName), \(deviceName), \(setupArgument)"
        ) {
            if let error = createError.value { throw error }
            let id = "new-library"
            libraries = [.fake(id: id, name: "New library", isActive: true)]
            return FakeOpenedLibrary(id: id, line: line)
        }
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

    /// Runs `body` over the welcome of a Mac that has `libraries`, once it
    /// shows its first screen, with the libraries or the first-run actions.
    /// `firstScreen` is what the window says first when something else takes
    /// that screen's place, such as a join that goes on. `launch` starts the
    /// app: on the welcome screen, unless a test launches it as the app does.
    /// `links` records the addresses that the window opens.
    static func with(
        libraries: [BridgeLibrary] = [],
        scannerCamera: @escaping ScannerCamera = { _ in .unavailable },
        links: OpenedLinks = OpenedLinks(),
        prepare: (WelcomeHost) -> Void = { _ in },
        firstScreen: String? = nil,
        launch: (AppDelegate) -> Void = { $0.screen = .home },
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
            host.openGate.value?.wait()
            if let error = host.openError.value { throw error }
            return try openHandle(id, restore, opening)
        }
        try await FakeWelcomeApp.with(
            host: host,
            wiring: host.welcomeWiring(),
            scannerCamera: scannerCamera,
            links: links,
            openLocalHandle: openLocal,
            launch: launch
        ) { app in
            defer {
                #expect(throws: Never.self) { try HostedMenus.close() }
            }
            let welcome = WelcomeWindow(app: app, host: host)
            try await welcome.settle {
                if let firstScreen {
                    return try welcome.words().contains(firstScreen)
                }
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
        try await app.settle(condition)
    }

    /// The popover over the window, once one shows and the accessibility API
    /// lists it, so that a test can read it.
    func openPopover() async throws -> NSWindow {
        try await settle { popover != nil }
        let opened = try #require(popover)
        try await Wait.untilListed(opened)
        return opened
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

    /// Counts the work of `act` and of what it starts until the app has
    /// settled. `condition`, which must then hold, is read after the count, so
    /// it may read the accessibility tree. `whileLoading` says that the count
    /// begins while the app's loading screen stays up.
    func count(
        _ interaction: Interaction,
        whileLoading: Bool = false,
        _ act: () async throws -> Void,
        until condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        callOffset = host.line.calls.all.count
        try await CountedInteraction.run(
            String(describing: interaction),
            counter: app.counter,
            settle: {
                if whileLoading {
                    try await settleLoading { true }
                }
                else {
                    try await settle()
                }
            },
            body: {
                try await act()
                try await settle()
            }
        )
        let over = WorkBudgets.overBudget(interaction, counter: app.counter)
        try await settle(condition)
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
    /// an alert's answer and the task that removes a library. `arguments`
    /// says which call, where an earlier one of the same name already has
    /// reached the fake.
    func held(_ name: String, arguments: String? = nil) async throws {
        try await Wait.until("the app's \(name) call to reach the fake") {
            calls(name).contains { arguments == nil || $0 == arguments }
        }
    }

    /// `settle` while the app's loading screen stays up
    /// (`FakeWelcomeApp.settleLoading`).
    func settleLoading(_ condition: @MainActor () throws -> Bool) async throws {
        try await app.settleLoading(condition)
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

    /// Clicks `library`, whose open fails as damaged, and goes on from its
    /// notice to the screen of a reset, which loads it `from` where it is
    /// stored.
    func openResetScreen(
        of library: BridgeLibrary,
        from: BridgeStoredAt = .cloud
    ) async throws {
        host.openError.change {
            $0 = .ResetOffered(
                from: from,
                error: .Diagnostic(
                    category: .databaseDamaged,
                    detail: "damaged"
                )
            )
        }
        try clickLibrary(library.title)
        let offer = bridgeResetWords(from: from).offer.localizedLine
        try await settle { try control(offer) != nil }
        try press(offer)
        try await settle { try control("Cancel") != nil }
    }

    /// Presses the button of a reset `from` where the library is stored on the
    /// reset screen, which shows its warning.
    func askToReset(from: BridgeStoredAt = .cloud) async throws {
        try press(bridgeResetWords(from: from).offer.localizedLine)
        try await settle { window.attachedSheet != nil }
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
    /// closes the window's sheet (`NSWindow.closeSheet`).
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
                try window.closeSheet { try press(node) }
            }
            else {
                try press(node)
            }
        } until: {
            try condition()
        }
    }

    func press(_ title: String, role: String = "AXButton") throws {
        try press(button(title, role: role))
    }

    private func button(_ title: String, role: String) throws
        -> AccessibilityTree.Node
    {
        let node = try #require(
            try reachableNodes()
                .first { $0.role == role && $0.names.contains(title) },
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

    /// The words of the window, or of `layer`, with the no-break spaces that
    /// keep a line's last words together read as plain ones.
    func words(in layer: NSWindow? = nil) throws -> [String] {
        try nodes(in: layer)
            .flatMap(\.namesAndValueWords)
            .map { $0.replacingOccurrences(of: "\u{00A0}", with: " ") }
    }

    /// The words that a press reaches: the sheet's while one is up, else the
    /// window's.
    func reachableWords() throws -> [String] {
        try reachableNodes().flatMap(\.namesAndValueWords)
    }

    func fieldValues() throws -> [String] {
        try nodes()
            .compactMap { node in
                guard case .text(let value)? = node.value
                else { return nil }
                return value
            }
    }

    /// The elements that a press reaches: the sheet's while one is up, since
    /// the screen under it may have a button of the same title, else the
    /// window's.
    private func reachableNodes() throws -> [AccessibilityTree.Node] {
        try AccessibilityTree.layerNodes(in: window.attachedSheet ?? window)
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
