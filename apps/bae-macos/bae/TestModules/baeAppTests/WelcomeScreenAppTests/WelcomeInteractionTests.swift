import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("The welcome screen", .serialized)
struct WelcomeInteractionTests {
    private static let library = BridgeLibrary.fake(name: "Home library")
    private static let otherLibrary = BridgeLibrary.fake(
        id: "other-library",
        name: "Other library"
    )
    private static let unreadableLibrary = BridgeLibrary.fake(
        name: "Home library",
        state: .unreadable(
            error: .Diagnostic(
                category: .databaseDamaged,
                detail: "Unreadable settings"
            )
        ),
        offersOpen: false
    )
    private static let syncedLibrary = BridgeLibrary.fake(
        name: "Home library",
        state: .openable(
            storage: .s3(
                bucket: "household-music",
                region: "us-west-2",
                endpoint: nil,
                profile: nil
            )
        )
    )

    @Test("Create new library asks for the creator's name")
    func createNewLibraryAsksForAName() async throws {
        try await withWelcome { welcome in
            try await welcome.count(.startNewLibrary) {
                try HostedInput.keyDown(.return, in: welcome.window)
            }
            #expect(try welcome.shows("Start a new library"))
            #expect(try welcome.shows("Your name"))
            #expect(try welcome.control("Create")?.enabled == false)
        }
    }

    @Test("Typing a name turns on Create")
    func typingANameTurnsOnCreate() async throws {
        try await withWelcome { welcome in
            try welcome.press("Create new library…")
            try await welcome.settle()
            try await welcome.withKeyFocus {
                try await welcome.count(.typeCreatorName) {
                    try welcome.type("N")
                }
            }
            #expect(try welcome.fieldValues().contains("N"))
            #expect(try welcome.control("Create")?.enabled == true)
        }
    }

    @Test("Cancel returns from the name step to the welcome")
    func cancelCreationReturnsToWelcome() async throws {
        try await withWelcome { welcome in
            try welcome.press("Create new library…")
            try await welcome.settle()
            try await welcome.countPress(.cancelLibraryCreation, "Cancel")
            #expect(try welcome.control("Create new library…") != nil)
            #expect(try !welcome.shows("Start a new library"))
            welcome.expectChooserReads()
        }
    }

    @Test("Create sends the name to core and opens the new library")
    func createOpensTheNewLibrary() async throws {
        try await withWelcome { welcome in
            try welcome.press("Create new library…")
            try await welcome.settle()
            try await welcome.withKeyFocus {
                try welcome.type("Nora")
                try await welcome.settle()
            }
            try await welcome.countPress(.createWelcomeLibrary, "Create") {
                welcome.app.libraryIsOpen
            }
            #expect(
                welcome.calls("createLibrary") == ["nil, Nora, Test Mac, setup"]
            )
            #expect(welcome.calls("openCreatedLibrary") == ["true"])
            #expect(try welcome.shows("No albums"))
        }
    }

    @Test("Add library offers creation and both ways of entering a code")
    func addLibraryShowsThreeActions() async throws {
        try await withWelcome(libraries: [Self.library]) { welcome in
            let titles = try await welcome.withKeyFocus {
                try await welcome.countPress(
                    .showAddLibraryMenu,
                    "Add library…",
                    role: "AXPopUpButton"
                )
                let titles = OpenMenu.titles()
                try HostedMenus.close()
                return titles
            }
            #expect(
                titles == ["Create new library…", "Scan code…", "Enter code…"]
            )
        }
    }

    @Test("Clicking a listed library opens its grid")
    func clickingALibraryOpensItsGrid() async throws {
        try await withWelcome(libraries: [Self.library]) { welcome in
            let row = try #require(try welcome.libraryRow(Self.library.title))
            try await welcome.withKeyFocus {
                try await welcome.count(.openWelcomeLibrary) {
                    try welcome.click(row)
                } until: {
                    welcome.app.libraryIsOpen
                }
            }
            #expect(
                welcome.calls("openLibrary") == [
                    "\(Self.library.id), true, progress"
                ]
            )
            #expect(try welcome.shows("No albums"))
        }
    }

    @Test("Details shows the library's last known sync status and storage")
    func detailsShowsStandingAndStorage() async throws {
        try await withWelcome(libraries: [Self.syncedLibrary]) { welcome in
            let words = try await welcome.withKeyFocus {
                try await welcome.openLibraryMenu()
                try await welcome.count(.showWelcomeLibraryDetails) {
                    try OpenMenu.press("Details…")
                } until: {
                    welcome.popover != nil
                }
                let panel = try #require(welcome.popover)
                let words = try welcome.words(in: panel)
                // The popover's panel would stay key after the scope.
                try HostedInput.dispatch(.escape, in: panel)
                try await welcome.settle { welcome.popover == nil }
                return words
            }
            #expect(
                words.contains { $0.contains("Unsent changes") },
                "\(words)"
            )
            #expect(
                words.contains { $0.contains("household-music") },
                "\(words)"
            )
            #expect(welcome.calls("libraryStanding") == [Self.syncedLibrary.id])
            #expect(welcome.calls("openLibrary").isEmpty)
        }
    }

    @Test("Enter code shows a field and disables Continue")
    func enterCodeShowsTheEmptySheet() async throws {
        try await withWelcome { welcome in
            try await welcome.withKeyFocus {
                try await welcome.countPress(
                    .openWelcomeCodeEntry,
                    "Enter code"
                ) {
                    welcome.window.attachedSheet != nil
                }
                #expect(
                    try welcome.shows(
                        "Enter your restore code, or an invite to a library."
                    )
                )
                #expect(try welcome.control("Continue")?.enabled == false)
            }
            welcome.expectChooserReads()
        }
    }

    @Test("Typing a code groups its characters and turns on Continue")
    func typingCodeGroupsItAndTurnsOnContinue() async throws {
        try await withWelcome { welcome in
            try await welcome.withKeyFocus {
                try await welcome.openCodeSheet()
                try await welcome.count(.typeWelcomeCode) {
                    try welcome.type("abcde")
                }
                let values = try welcome.fieldValues()
                #expect(values.contains("abcd e"), "\(values)")
                #expect(try welcome.control("Continue")?.enabled == true)
            }
        }
    }

    /// Grouping moves the characters after an edit, and the caret stays
    /// after the character typed.
    @Test("Typing inside a code keeps the caret after the typed character")
    func typingInsideCodeKeepsTheCaret() async throws {
        try await withWelcome { welcome in
            try await welcome.withKeyFocus {
                try await welcome.openCodeSheet()
                try welcome.type("abcdefgh")
                try await welcome.settle()
                let editor = try #require(welcome.codeEditor())
                editor.setSelectedRange(NSRange(location: 2, length: 0))
                try await welcome.count(.typeWelcomeCode) {
                    try welcome.type("x")
                }
                let values = try welcome.fieldValues()
                #expect(values.contains("abxc defg h"), "\(values)")
                #expect(
                    welcome.codeEditor()?.selectedRange
                        == NSRange(location: 3, length: 0)
                )
            }
        }
    }

    /// An edit that names no field is a bug, which the sheet shows under
    /// the field.
    @Test("A code edit with no editor says that something went wrong")
    func codeEditWithNoEditorSaysSomethingWentWrong() async throws {
        try await withWelcome { welcome in
            try await welcome.withKeyFocus {
                try await welcome.openCodeSheet()
                let field = try #require(
                    welcome.codeEditor()?.delegate as? NSTextField
                )
                field.delegate?.controlTextDidChange?(
                    Notification(
                        name: NSControl.textDidChangeNotification,
                        object: nil
                    )
                )
                try await welcome.settle()
                #expect(try welcome.shows("Something went wrong."))
            }
        }
    }

    @Test("Cancel closes the Enter code sheet")
    func cancelClosesCodeEntry() async throws {
        try await withWelcome { welcome in
            try await welcome.withKeyFocus {
                try await welcome.openCodeSheet()
                let sheet = try #require(welcome.window.attachedSheet)
                try await welcome.count(.cancelWelcomeCodeEntry) {
                    try HostedInput.dispatch(.escape, in: sheet)
                } until: {
                    welcome.window.attachedSheet == nil
                }
            }
            #expect(try welcome.control("Enter code") != nil)
            welcome.expectChooserReads()
        }
    }

}

extension WelcomeInteractionTests {
    @Test("Remove asks to remove the named library from this Mac")
    func removeAsksBeforeRemoving() async throws {
        try await withWelcome(libraries: [Self.syncedLibrary]) { welcome in
            try await welcome.withKeyFocus {
                try await welcome.openLibraryMenu()
                try await welcome.count(.askToRemoveWelcomeLibrary) {
                    try OpenMenu.press("Remove…")
                }
                #expect(try welcome.shows("Remove Home library from this Mac?"))
                #expect(
                    try welcome.shows(
                        "The library will remain in the cloud and on your other devices."
                    )
                )
            }
            #expect(
                welcome.calls("unsentBeforeRemoval") == [Self.syncedLibrary.id]
            )
            #expect(welcome.calls("removeLibrary").isEmpty)
        }
    }

    @Test("Cancel leaves the library in the list")
    func cancelRemovalKeepsTheLibrary() async throws {
        try await withWelcome(libraries: [Self.syncedLibrary]) { welcome in
            try await welcome.withKeyFocus {
                try await welcome.askToRemove()
                try await welcome.countPress(.cancelWelcomeRemoval, "Cancel") {
                    welcome.window.attachedSheet == nil
                }
            }
            #expect(try welcome.libraryRow(Self.syncedLibrary.title) != nil)
            #expect(welcome.calls("removeLibrary").isEmpty)
        }
    }

    @Test(
        "Remove shows progress, disables other library actions and removes the library"
    )
    func confirmingRemovalShowsProgressAndRemovesTheLibrary() async throws {
        try await withWelcome(libraries: [
            Self.syncedLibrary, Self.otherLibrary,
        ]) { welcome in
            let call = "removeLibrary"
            let line = welcome.host.line
            try await welcome.withKeyFocus {
                try await welcome.askToRemove()
                line.hold(call: call)
                line.hold(call: "listLibraries")
                try await welcome.count(.removeWelcomeLibrary) {
                    try welcome.press("Remove")
                    try await welcome.held(call)
                    try await welcome.settle()
                    try welcome.host.showRemovalStep(
                        .deletingFiles,
                        key: "core.library.closing_step.deleting_files"
                    )
                    try await welcome.settle {
                        try welcome.shows("Deleting this device’s files…")
                    }
                    #expect(
                        try welcome.libraryRow(Self.syncedLibrary.title) != nil
                    )
                    #expect(
                        try welcome.libraryRow(Self.otherLibrary.title)?.enabled
                            == false
                    )
                    #expect(
                        try welcome.control(
                            "Add library…",
                            role: "AXPopUpButton"
                        )?
                        .enabled == false
                    )
                    #expect(
                        try welcome.controls("More", role: "AXPopUpButton")
                            .count
                            == 1
                    )
                    try #require(line.handOnHeld(call: call))
                    try await welcome.held("listLibraries")
                    try await welcome.settle()
                    try #require(line.handOnHeld(call: "listLibraries"))
                } until: {
                    try welcome.libraryRow(Self.syncedLibrary.title) == nil
                }
            }
            #expect(
                try welcome.libraryRow(Self.otherLibrary.title)?.enabled == true
            )
            #expect(welcome.calls(call) == [Self.syncedLibrary.id])
            #expect(welcome.calls("savedRestoreCodes") == [""])
            #expect(
                welcome.calls("openForRemoval") == [
                    "\(Self.syncedLibrary.id), false, progress"
                ]
            )
        }
    }

    @Test("Delete warns that the local library will be deleted for good")
    func deleteAsksBeforeDeleting() async throws {
        try await withWelcome(libraries: [Self.library]) { welcome in
            try await welcome.withKeyFocus {
                try await welcome.openLibraryMenu()
                try await welcome.count(.askToDeleteWelcomeLibrary) {
                    try OpenMenu.press("Delete…")
                } until: {
                    welcome.window.attachedSheet != nil
                }
                #expect(try welcome.shows("Delete Home library?"))
                #expect(
                    try welcome.shows(
                        "This library is not synced, so it will be deleted for good. Your audio files stay in their folders."
                    )
                )
            }
            #expect(welcome.calls("unsentBeforeRemoval") == [Self.library.id])
            #expect(welcome.calls("removeLibrary").isEmpty)
        }
    }

    @Test("Confirming Delete removes the local library from the list")
    func confirmingDeleteTakesTheLibraryOutOfTheList() async throws {
        try await withWelcome(libraries: [Self.library]) { welcome in
            try await welcome.withKeyFocus {
                try await welcome.askToRemove("Delete…")
                try await welcome.countPress(.deleteWelcomeLibrary, "Delete") {
                    try welcome.control("Create new library…") != nil
                }
            }
            #expect(try welcome.libraryRow(Self.library.title) == nil)
            #expect(welcome.calls("removeLibrary") == [Self.library.id])
            #expect(welcome.calls("savedRestoreCodes") == [""])
            #expect(
                welcome.calls("openForRemoval") == [
                    "\(Self.library.id), false, progress"
                ]
            )
        }
    }

    @Test("Remove warns about unsent changes when the library cannot open")
    func removeUnopenableLibraryWarnsOfUncountedLoss() async throws {
        try await withWelcome(libraries: [Self.unreadableLibrary]) { welcome in
            try await welcome.withKeyFocus {
                try await welcome.openLibraryMenu()
                try await welcome.count(.askToRemoveUnopenableWelcomeLibrary) {
                    try OpenMenu.press("Remove…")
                } until: {
                    welcome.window.attachedSheet != nil
                }
                #expect(try welcome.shows("Remove Home library from this Mac?"))
                #expect(
                    try welcome.shows(
                        "This library cannot be opened, so any changes on this Mac that were not sent are lost. Its copy on this Mac is deleted; if the library is kept in the cloud, it stays there."
                    )
                )
            }
            #expect(welcome.calls("unsentBeforeRemoval").isEmpty)
            #expect(welcome.calls("removeUnopenableLibrary").isEmpty)
        }
    }

    @Test("Confirming Remove takes out the library that cannot open")
    func confirmingUnopenableRemovalTakesTheLibraryOutOfTheList() async throws {
        try await withWelcome(libraries: [Self.unreadableLibrary]) { welcome in
            try await welcome.withKeyFocus {
                try await welcome.askToRemove()
                let call = "removeUnopenableLibrary"
                let line = welcome.host.line
                line.hold(call: call)
                try await welcome.count(.removeUnopenableWelcomeLibrary) {
                    try welcome.press("Remove")
                    try await welcome.held(call)
                    try await welcome.settle()
                    try welcome.host.showRemovalStep(
                        .leavingLibrary,
                        key: "core.library.closing_step.leaving_library",
                        unopenable: true
                    )
                    try await welcome.settle {
                        try welcome.shows("Leaving the library…")
                    }
                    #expect(
                        try welcome.controls("More", role: "AXPopUpButton")
                            .isEmpty
                    )
                    try welcome.host.showRemovalStep(
                        .deletingFiles,
                        key: "core.library.closing_step.deleting_files",
                        unopenable: true
                    )
                    try await welcome.settle {
                        try welcome.shows("Deleting this device’s files…")
                    }
                    try #require(line.handOnHeld(call: call))
                } until: {
                    try welcome.control("Create new library…") != nil
                }
            }
            #expect(try welcome.libraryRow(Self.unreadableLibrary.title) == nil)
            #expect(welcome.calls("removeLibrary").isEmpty)
            #expect(welcome.calls("openForRemoval").isEmpty)
            #expect(welcome.calls("savedRestoreCodes") == [""])
            #expect(
                welcome.calls("removeUnopenableLibrary") == [
                    Self.unreadableLibrary.id
                ]
            )
        }
    }
}

extension WelcomeInteractionTests {
    @Test("Try again opens the library after the keychain unlocks")
    func tryingAgainOpensTheLockedLibrary() async throws {
        let locked = BridgeOpenError.KeychainLocked(
            error: .Diagnostic(category: .keyringLocked, detail: "locked")
        )
        try await withWelcome(libraries: [Self.library]) { welcome in
            welcome.host.openError.change { $0 = locked }
            try await welcome.withKeyFocus {
                try welcome.clickLibrary(Self.library.title)
                try await welcome.settle { try welcome.shows("Library locked") }
            }
            welcome.host.openError.change { $0 = nil }
            try await welcome.countPress(
                .retryLockedWelcomeLibrary,
                "Try again"
            ) {
                welcome.app.libraryIsOpen
            }
            #expect(
                welcome.calls("openLibrary") == [
                    "\(Self.library.id), true, progress"
                ]
            )
            #expect(try welcome.shows("No albums"))
        }
    }

    @Test("Retry opens the library once its database is available")
    func retryingOpensTheBusyLibrary() async throws {
        let busy = BridgeOpenError.Failed(
            error: .Diagnostic(category: .databaseBusy, detail: "database busy")
        )
        try await withWelcome(libraries: [Self.library]) { welcome in
            welcome.host.openError.change { $0 = busy }
            try await welcome.withKeyFocus {
                try welcome.clickLibrary(Self.library.title)
                try await welcome.settle { try welcome.control("Retry") != nil }
            }
            #expect(try welcome.shows("Could not open"))
            #expect(try welcome.control("Reset from cloud…") == nil)
            welcome.host.openError.change { $0 = nil }
            try await welcome.countPress(.retryBusyWelcomeLibrary, "Retry") {
                welcome.app.libraryIsOpen
            }
            #expect(
                welcome.calls("openLibrary") == [
                    "\(Self.library.id), true, progress"
                ]
            )
            #expect(try welcome.shows("No albums"))
        }
    }

    @Test("Details names the damaged object when the library cannot open")
    func failedOpenDetailsNamesTheDamagedObject() async throws {
        let detail = "Wrong schema for album_title_index"
        let damaged = BridgeOpenError.ResetFromCloud(
            error: .Diagnostic(category: .databaseDamaged, detail: detail)
        )
        try await withWelcome(libraries: [Self.syncedLibrary]) { welcome in
            welcome.host.openError.change { $0 = damaged }
            try await welcome.withKeyFocus {
                try welcome.clickLibrary(Self.syncedLibrary.title)
                try await welcome.settle {
                    try welcome.control("Details") != nil
                }
            }
            #expect(try welcome.shows("Could not open"))
            #expect(try welcome.control("Reset from cloud…") != nil)
            #expect(try welcome.control("Retry") == nil)
            try await welcome.withKeyFocus {
                try await welcome.countPress(
                    .showWelcomeOpenFailureDetails,
                    "Details"
                ) {
                    welcome.window.attachedSheet != nil
                }
                let words = try welcome.words()
                #expect(words.contains { $0.contains(detail) })
                #expect(try welcome.control("OK") != nil)
            }
            #expect(welcome.calls("openLibrary").isEmpty)
        }
    }

    private func withWelcome(
        libraries: [BridgeLibrary] = [],
        _ body: (WelcomeWindow) async throws -> Void
    ) async throws {
        let host = WelcomeHost(libraries: libraries)
        let openHandle = host.wiring().openHandle
        let openLocal: FakeWelcomeApp.OpenHandle = { id, restore, opening in
            host.line.record(
                "openLibrary",
                "\(id), \(restore), \(host.progressArgument(opening))"
            )
            if let error = host.openError.value { throw error }
            return try openHandle(id, restore, opening)
        }
        try await FakeWelcomeApp.with(
            host: host,
            wiring: host.welcomeWiring(),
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
}

private final class WelcomeHost: FakeBridgeHost, @unchecked Sendable {
    let openError = Recorded<BridgeOpenError?>(nil)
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

private final class CreatedLibrary: OpenedLibrary, @unchecked Sendable {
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
private final class WelcomeWindow {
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

    func countPress(
        _ interaction: Interaction,
        _ title: String,
        role: String = "AXButton",
        until condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        let node = try button(title, role: role)
        try await settle()
        try await count(interaction) {
            try press(node)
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
            try control(title, role: role),
            "the window has no \(title) control"
        )
        try #require(node.enabled)
        return node
    }

    private func press(_ node: AccessibilityTree.Node) throws {
        try HostedInput.press(node, in: window.attachedSheet ?? window)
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
