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
@testable import baeWelcomeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("The welcome screen", .serialized)
struct WelcomeInteractionTests {
    static let library = BridgeLibrary.fake(name: "Home library")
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

    @Test("Add library offers creation and both ways of entering a code")
    func addLibraryShowsThreeActions() async throws {
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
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
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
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
        try await WelcomeWindow.with(libraries: [Self.syncedLibrary]) {
            welcome in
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
        try await WelcomeWindow.with { welcome in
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
        try await WelcomeWindow.with { welcome in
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
        try await WelcomeWindow.with { welcome in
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
    @Test("A code edit that names no field says that something went wrong")
    func codeEditWithNoFieldSaysSomethingWentWrong() async throws {
        try await WelcomeWindow.with { welcome in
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
        try await WelcomeWindow.with { welcome in
            try await welcome.withKeyFocus {
                try await welcome.openCodeSheet()
                let sheet = try #require(welcome.window.attachedSheet)
                try await welcome.count(.cancelWelcomeCodeEntry) {
                    try welcome.window.closeSheet {
                        try HostedInput.dispatch(.escape, in: sheet)
                    }
                } until: {
                    welcome.window.attachedSheet == nil
                        && !welcome.calls("listLibraries").isEmpty
                        && !welcome.calls("savedRestoreCodes").isEmpty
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
        try await WelcomeWindow.with(libraries: [Self.syncedLibrary]) {
            welcome in
            try await welcome.withKeyFocus {
                try await welcome.openLibraryMenu()
                try await welcome.count(.askToRemoveWelcomeLibrary) {
                    try OpenMenu.press("Remove…")
                }
                #expect(try welcome.shows("Remove Home library from this Mac?"))
                #expect(
                    try welcome.shows(
                        "The library will remain in the cloud and on your other\u{00a0}devices."
                    )
                )
            }
            #expect(
                welcome.calls("unsentBeforeRemoval") == [Self.syncedLibrary.id]
            )
            #expect(welcome.calls("removeLibrary").isEmpty)
        }
    }

    @Test("Leaving the welcome screen stops the read that Remove started")
    func leavingTheScreenStopsTheRemovalRead() async throws {
        try await WelcomeWindow.with(libraries: [Self.syncedLibrary]) {
            welcome in
            let line = welcome.host.line
            line.hold(call: "unsentBeforeRemoval")
            try await welcome.withKeyFocus {
                try await welcome.openLibraryMenu()
                try OpenMenu.press("Remove…")
                try await welcome.held("unsentBeforeRemoval")
                try welcome.press("Add library…", role: "AXPopUpButton")
                try await welcome.settle { !OpenMenu.titles().isEmpty }
                try await welcome.count(.stopWelcomeRemovalCount) {
                    try OpenMenu.press("Create new library…")
                } until: {
                    try welcome.control("Create") != nil
                }
            }
            #expect(!line.handOnHeld(call: "unsentBeforeRemoval"))
            #expect(welcome.window.attachedSheet == nil)
        }
    }

    @Test("Cancel leaves the library in the list")
    func cancelRemovalKeepsTheLibrary() async throws {
        try await WelcomeWindow.with(libraries: [Self.syncedLibrary]) {
            welcome in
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
        try await WelcomeWindow.with(libraries: [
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
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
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
                        "This library is not synced, so it will be deleted for good. Your audio files stay in their\u{00a0}folders."
                    )
                )
            }
            #expect(welcome.calls("unsentBeforeRemoval") == [Self.library.id])
            #expect(welcome.calls("removeLibrary").isEmpty)
        }
    }

    @Test("Confirming Delete removes the local library from the list")
    func confirmingDeleteTakesTheLibraryOutOfTheList() async throws {
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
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
        try await WelcomeWindow.with(libraries: [Self.unreadableLibrary]) {
            welcome in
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
                        "This library cannot be opened, so any changes on this Mac that were not sent are lost. Its copy on this Mac is deleted; if the library is kept in the cloud, it stays\u{00a0}there."
                    )
                )
            }
            #expect(welcome.calls("unsentBeforeRemoval").isEmpty)
            #expect(welcome.calls("removeUnopenableLibrary").isEmpty)
        }
    }

    @Test("Confirming Remove takes out the library that cannot open")
    func confirmingUnopenableRemovalTakesTheLibraryOutOfTheList() async throws {
        try await WelcomeWindow.with(libraries: [Self.unreadableLibrary]) {
            welcome in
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
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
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
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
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

    private static let signedOutOfDropbox = BridgeError.Diagnostic(
        category: .signedOut(provider: .dropbox),
        detail: "Dropbox refused the saved sign-in"
    )

    @Test("Sign in again on the reset screen signs in, then resets")
    func signingInAgainOnTheResetScreenResets() async throws {
        let damaged = BridgeOpenError.ResetFromCloud(
            error: .Diagnostic(category: .databaseDamaged, detail: "damaged")
        )
        try await WelcomeWindow.with(libraries: [Self.syncedLibrary]) {
            welcome in
            welcome.host.openError.change { $0 = damaged }
            welcome.host.bootstrapError.change { $0 = Self.signedOutOfDropbox }
            try await welcome.withKeyFocus {
                try welcome.clickLibrary(Self.syncedLibrary.title)
                try await welcome.settle {
                    try welcome.control("Reset from cloud…") != nil
                }
                try welcome.press("Reset from cloud…")
                try await welcome.settle {
                    try welcome.control("Cancel") != nil
                }
                #expect(try welcome.shows("Could not open"))
                #expect(
                    try welcome.shows(
                        "Something is wrong with this library’s data."
                    )
                )
                try welcome.press("Reset from cloud…")
                try await welcome.settle {
                    welcome.window.attachedSheet != nil
                }
                try welcome.press("Reset")
                try await welcome.settle {
                    try welcome.control("Sign in again…") != nil
                }
                #expect(try welcome.shows("Could not reset from cloud"))
                #expect(try welcome.shows("Signed out of Dropbox"))
                #expect(try welcome.control("Retry") == nil)
                welcome.host.succeedReset(of: Self.syncedLibrary.id)
                try await welcome.countPress(
                    .signInAgainOnResetScreen,
                    "Sign in again…"
                ) {
                    welcome.app.libraryIsOpen
                }
            }
            #expect(
                welcome.calls("confirmDeviceResetSignedIn") == [
                    Self.syncedLibrary.id
                ]
            )
            #expect(welcome.calls("confirmDeviceReset").isEmpty)
            #expect(welcome.window.attachedSheet == nil)
            #expect(try welcome.shows("No albums"))
        }
    }

    @Test("Sign in again on the welcome screen signs in, then resets")
    func signingInAgainOnTheWelcomeResets() async throws {
        try await WelcomeWindow.with(libraries: [Self.syncedLibrary]) {
            welcome in
            welcome.host.bootstrapError.change { $0 = Self.signedOutOfDropbox }
            try await welcome.withKeyFocus {
                try welcome.clickLibrary(Self.syncedLibrary.title)
                try await welcome.settle { welcome.app.libraryIsOpen }
                // Core decides the open copy is behind, which resets it at
                // once, and the failure lands on the welcome.
                try await welcome.held("copyReset")
                try #require(welcome.host.line.handOnHeld(call: "copyReset"))
                try await welcome.settle {
                    try welcome.control("Sign in again…") != nil
                }
                #expect(try welcome.shows("Your libraries"))
                #expect(try welcome.shows("Could not reset from cloud"))
                #expect(try welcome.shows("Signed out of Dropbox"))
                #expect(try welcome.control("Retry") == nil)
                welcome.host.succeedReset(of: Self.syncedLibrary.id)
                try await welcome.countPress(
                    .signInAgainOnWelcome,
                    "Sign in again…"
                ) {
                    welcome.app.libraryIsOpen
                }
            }
            #expect(
                welcome.calls("confirmDeviceResetSignedIn") == [
                    Self.syncedLibrary.id
                ]
            )
            #expect(welcome.calls("confirmDeviceReset").isEmpty)
            #expect(try welcome.shows("No albums"))
        }
    }

    /// Presses Sign in again…, whose sign-in call `call` the test holds, and
    /// waits for the resetting screen to say that it signs in.
    private static func pressSignInAgain(
        holding call: String,
        in welcome: WelcomeWindow
    ) async throws {
        welcome.host.line.hold(call: call)
        try welcome.press("Sign in again…")
        try await welcome.settleLoading {
            try welcome.words()
                .contains("Signing in to Dropbox in your browser…")
        }
    }

    /// Cancels the sign-in, counting `interaction`, and waits for the screen
    /// the reset started from, which shows the failure it showed before the
    /// press.
    private static func cancelSignIn(
        _ interaction: Interaction,
        in welcome: WelcomeWindow,
        afterPress: () async throws -> Void = {}
    ) async throws {
        try await welcome.count(interaction, whileLoading: true) {
            try welcome.press("Cancel")
            try await afterPress()
        } until: {
            try welcome.control("Sign in again…") != nil
        }
        #expect(try welcome.shows("Signed out of Dropbox"))
        #expect(welcome.app.libraryIsOpen == false)
    }

    /// Opens `syncedLibrary`, has core reset it at once as a copy that is
    /// behind, and waits for the reset's failure on the welcome.
    private static func failResetOntoTheWelcome(
        in welcome: WelcomeWindow
    ) async throws {
        welcome.host.bootstrapError.change { $0 = signedOutOfDropbox }
        try welcome.clickLibrary(syncedLibrary.title)
        try await welcome.settle { welcome.app.libraryIsOpen }
        try await welcome.held("copyReset")
        try #require(welcome.host.line.handOnHeld(call: "copyReset"))
        try await welcome.settle {
            try welcome.control("Sign in again…") != nil
        }
    }

    @Test("Cancel gives up a reset's sign-in and shows its failure again")
    func cancellingASignInOnTheResetScreen() async throws {
        let damaged = BridgeOpenError.ResetFromCloud(
            error: .Diagnostic(category: .databaseDamaged, detail: "damaged")
        )
        try await WelcomeWindow.with(libraries: [Self.syncedLibrary]) {
            welcome in
            welcome.host.openError.change { $0 = damaged }
            welcome.host.bootstrapError.change { $0 = Self.signedOutOfDropbox }
            try await welcome.withKeyFocus {
                try welcome.clickLibrary(Self.syncedLibrary.title)
                try await welcome.settle {
                    try welcome.control("Reset from cloud…") != nil
                }
                try welcome.press("Reset from cloud…")
                try await welcome.settle {
                    try welcome.control("Cancel") != nil
                }
                try welcome.press("Reset from cloud…")
                try await welcome.settle {
                    welcome.window.attachedSheet != nil
                }
                try welcome.press("Reset")
                try await welcome.settle {
                    try welcome.control("Sign in again…") != nil
                }
                try await Self.pressSignInAgain(
                    holding: "confirmDeviceResetSignedIn",
                    in: welcome
                )
                try await Self.cancelSignIn(
                    .cancelSignInOnResetScreen,
                    in: welcome
                )
            }
            #expect(try welcome.shows("Could not reset from cloud"))
        }
    }

    @Test("Cancel gives up a sign-in started from the welcome's notice")
    func cancellingASignInOnTheWelcome() async throws {
        try await WelcomeWindow.with(libraries: [Self.syncedLibrary]) {
            welcome in
            try await welcome.withKeyFocus {
                try await Self.failResetOntoTheWelcome(in: welcome)
                try await Self.pressSignInAgain(
                    holding: "confirmDeviceResetSignedIn",
                    in: welcome
                )
                let line = welcome.host.line
                line.hold(call: "listLibraries")
                try await Self.cancelSignIn(
                    .cancelSignInOnWelcome,
                    in: welcome
                ) {
                    try await welcome.held("listLibraries")
                    try await welcome.settle()
                    #expect(try welcome.shows("Your libraries"))
                    #expect(
                        try welcome.libraryRow(Self.syncedLibrary.title) != nil
                    )
                    #expect(try welcome.control("Sign in again…") != nil)
                    try #require(line.handOnHeld(call: "listLibraries"))
                }
            }
            #expect(try welcome.shows("Your libraries"))
            #expect(try welcome.shows("Could not reset from cloud"))
        }
    }

    @Test("Cancel gives up an unfinished reset's sign-in")
    func cancellingASignInOfAnUnfinishedReset() async throws {
        let unfinished = BridgeOpenError.ReplacementUnfinished(
            by: .reset,
            error: .Diagnostic(
                category: .replacementUnfinished(by: .reset),
                detail: "reset_device"
            )
        )
        try await WelcomeWindow.with(libraries: [Self.syncedLibrary]) {
            welcome in
            welcome.host.openError.change { $0 = unfinished }
            welcome.host.bootstrapError.change { $0 = Self.signedOutOfDropbox }
            try await welcome.withKeyFocus {
                try welcome.clickLibrary(Self.syncedLibrary.title)
                try await welcome.settle {
                    try welcome.control("Sign in again…") != nil
                }
                try await Self.pressSignInAgain(
                    holding: "finishResetSignedIn",
                    in: welcome
                )
                #expect(
                    welcome.calls("finishResetSignedIn") == [
                        Self.syncedLibrary.id
                    ]
                )
                try await Self.cancelSignIn(
                    .cancelSignInOnUnfinishedReset,
                    in: welcome
                )
            }
            #expect(try welcome.shows("Finish reset from cloud?"))
        }
    }

    @Test("A reset under way offers no Cancel")
    func aResetUnderWayOffersNoCancel() async throws {
        try await WelcomeWindow.with(libraries: [Self.syncedLibrary]) {
            welcome in
            try await welcome.withKeyFocus {
                try await Self.failResetOntoTheWelcome(in: welcome)
                try await Self.pressSignInAgain(
                    holding: "confirmDeviceResetSignedIn",
                    in: welcome
                )
                #expect(try welcome.control("Cancel") != nil)
                welcome.host.moveBootstrap(
                    to: BridgeBootstrapState(
                        status: .committing,
                        cancellable: false
                    )
                )
                try await welcome.settleLoading {
                    try welcome.words().contains("Finishing…")
                }
                #expect(try welcome.control("Cancel") == nil)
                welcome.host.succeedReset(of: Self.syncedLibrary.id)
                try #require(
                    welcome.host.line.handOnHeld(
                        call: "confirmDeviceResetSignedIn"
                    )
                )
                try await welcome.settle { welcome.app.libraryIsOpen }
            }
        }
    }

    @Test("Details names the damaged object when the library cannot open")
    func failedOpenDetailsNamesTheDamagedObject() async throws {
        let detail = "Wrong schema for album_title_index"
        let damaged = BridgeOpenError.ResetFromCloud(
            error: .Diagnostic(category: .databaseDamaged, detail: detail)
        )
        try await WelcomeWindow.with(libraries: [Self.syncedLibrary]) {
            welcome in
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
}

/// Removals that failed or stopped partway, a removal's question that a join
/// takes the place of, and libraries that can't be read.
extension WelcomeInteractionTests {
    @Test("Retry after a removal that failed removes the library")
    func aFailedRemovalRetries() async throws {
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
            welcome.host.removalError.change {
                $0 = .Diagnostic(
                    category: .network,
                    detail: "The storage did not answer"
                )
            }
            try await welcome.withKeyFocus {
                try await welcome.askToRemove("Delete…")
                try welcome.press("Delete")
                try await welcome.settle {
                    try welcome.control("Retry") != nil
                }
                #expect(try welcome.shows("Could not remove Home library"))
                welcome.host.removalError.change { $0 = nil }
                try await welcome.countPress(
                    .welcomeRecovery(.retryRemoval),
                    "Retry"
                ) {
                    try welcome.control("Create new library…") != nil
                }
            }
            #expect(welcome.calls("removeLibrary") == [Self.library.id])
            #expect(try welcome.libraryRow(Self.library.title) == nil)
        }
    }

    @Test(
        "A join that resumes while the question about a removal is open closes the question"
    )
    func aJoinThatResumesClosesTheRemovalsQuestion() async throws {
        try await WelcomeWindow.with(
            libraries: [Self.syncedLibrary],
            prepare: Self.aJoinAboutToResume
        ) { welcome in
            try await welcome.withKeyFocus {
                try await welcome.askToRemove()
                try await welcome.held("unfinishedJoins")
                try #require(
                    welcome.host.line.handOnHeld(call: "unfinishedJoins")
                )
                try await welcome.settle {
                    try welcome.window.attachedSheet == nil
                        && welcome.words()
                            .contains(WelcomeFlowFixture.confirmation)
                }
            }
            #expect(
                welcome.calls("resumeJoin") == [WelcomeFlowFixture.libraryName]
            )
            #expect(welcome.calls("removeLibrary").isEmpty)
        }
    }

    /// A join under way that the listing has yet to answer, and whose call
    /// is held once it goes on.
    private static func aJoinAboutToResume(_ host: WelcomeHost) {
        host.unfinished.joins.change { $0 = [FakeUnfinishedJoin()] }
        host.bootstrapStates.change { $0 = [WelcomeFlowFixture.waiting] }
        host.line.hold(call: "unfinishedJoins")
        host.line.hold(call: "resumeJoin")
    }

    @Test("A removal that stopped partway shows its line and offers to finish")
    func anInterruptedRemovalOffersToFinish() async throws {
        let stopped = BridgeLibrary.fake(
            name: "Home library",
            state: .deletionUnfinished(
                lineKey: "core.error.deletion_unfinished"
            ),
            offersOpen: false
        )
        try await WelcomeWindow.with(libraries: [stopped]) { welcome in
            #expect(
                try welcome.shows(
                    "Removing this library from this device did not finish."
                )
            )
            try await welcome.withKeyFocus {
                try await welcome.openLibraryMenu()
                try await welcome.count(.welcomeRecovery(.finishRemoval)) {
                    try OpenMenu.press("Finish removing")
                } until: {
                    try welcome.control("Create new library…") != nil
                }
            }
            #expect(welcome.calls("finishDeletion") == [stopped.id])
            #expect(try welcome.libraryRow(stopped.title) == nil)
        }
    }

    @Test(
        "A library whose name or state can't be read shows why under its name"
    )
    func unreadableNameAndStateShowUnderTheName() async throws {
        let broken = BridgeLibrary.fake(
            id: "broken-library",
            name: "Broken library",
            state: .unreadable(
                error: .Diagnostic(
                    category: .internal,
                    detail: "The fixture cannot read it"
                )
            ),
            offersOpen: false
        )
        let unnamed = BridgeLibrary(
            id: "unnamed-library",
            name: nil,
            path: "/libraries/unnamed-library",
            state: .nameUnreadable,
            isActive: false,
            offersOpen: false
        )
        try await WelcomeWindow.with(libraries: [broken, unnamed]) { welcome in
            let words = try welcome.words()
            for shown in [
                broken.title, "Something went wrong.",
                "Library that cannot be read", unnamed.id,
            ] {
                #expect(words.contains(shown), "\(words)")
            }
            // A row that opens its library is a button of its name.
            let opening = [
                try welcome.control(broken.title),
                try welcome.control(unnamed.title),
            ]
            #expect(opening.allSatisfy { $0 == nil })
            let remove = try welcome.control("Remove…")
            #expect(remove != nil)
            #expect(welcome.calls("libraryStanding").isEmpty)
        }
    }
}
