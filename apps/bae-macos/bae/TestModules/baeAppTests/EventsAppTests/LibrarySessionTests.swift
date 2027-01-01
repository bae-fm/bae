import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWelcomeTestSupport
@testable import baeWorkBudgets

/// The test's welcome window, which shares its name with the app's.
private typealias Welcome = baeWelcomeTestSupport.WelcomeWindow

/// Spec, §9.1: what the primary window does as libraries are read, open, fail
/// to open and give way to one another.
@MainActor
@Suite("Opening libraries", .serialized)
struct LibrarySessionTests {
    private static let home = BridgeLibrary.fake(
        id: "home",
        name: "Home library",
        isActive: true
    )
    private static let other = BridgeLibrary.fake(
        id: "other",
        name: "Other library"
    )
    private static let third = BridgeLibrary.fake(
        id: "third",
        name: "Third library"
    )
    private static let refusal = "The fixture refused the request"
    private static let refused = BridgeError.Diagnostic(
        category: .network,
        detail: refusal
    )
    private static let closeRefusal = "The fixture could not close"
    private static let closeFailure = BridgeError.Diagnostic(
        category: .internal,
        detail: closeRefusal
    )
    private static let locked = BridgeOpenError.KeychainLocked(
        error: .Diagnostic(
            category: .keyringLocked,
            detail: "The fixture is locked"
        )
    )

    // MARK: A failed read of the libraries

    @Test("Details shows why bae could not read the libraries")
    func librarySessionOpensDiscoveryDetails() async throws {
        try await Self.withFailedDiscovery { welcome in
            try await welcome.withKeyFocus {
                try await Self.openDiscoveryDetails(welcome)
            }
            let words = try welcome.words()
            #expect(words.contains { $0.contains(Self.refusal) })
        }
    }

    @Test("Copy details copies why bae could not read the libraries")
    func librarySessionCopiesDiscoveryDetails() async throws {
        try await Self.withFailedDiscovery { welcome in
            try await welcome.withKeyFocus {
                try await Self.openDiscoveryDetails(welcome)
                NSPasteboard.general.clearContents()
                try await welcome.countPress(
                    .notice(.copyAlertDetails),
                    "Copy details"
                )
            }
            #expect(welcome.window.attachedSheet != nil)
            // The notice's title stands in place of the error's line, which
            // leads what is copied.
            let line = try #require(DisplayError(Self.refused)).line
            #expect(
                NSPasteboard.general.string(forType: .string)
                    == "\(line)\n\(Self.refusal)"
            )
        }
    }

    @Test("OK closes the details and leaves Details and Retry")
    func librarySessionDismissesDiscoveryDetails() async throws {
        try await Self.withFailedDiscovery { welcome in
            try await welcome.withKeyFocus {
                try await Self.openDiscoveryDetails(welcome)
                try await welcome.countPress(.notice(.closeDetails), "OK") {
                    welcome.window.attachedSheet == nil
                }
            }
            try Self.expectOneFailedReadNotice(welcome)
        }
    }

    @Test("Retry reads the libraries again, and says why once")
    func librarySessionRetriesDiscovery() async throws {
        try await Self.withFailedDiscovery { welcome in
            try Self.expectOneFailedReadNotice(welcome)
            try await welcome.countPress(.libraryOpening(.retryList), "Retry") {
                try welcome.control("Retry") != nil
            }
            // The launch's read, then the welcome's own as it shows again.
            #expect(welcome.calls("listLibraries").count == 2)
            try Self.expectOneFailedReadNotice(welcome)

            welcome.host.listLibrariesFailure.change { $0 = nil }
            welcome.host.line.hold(call: "listLibraries")
            try welcome.press("Retry")
            try await welcome.settleLoading {
                try welcome.shows("Finding your libraries…")
            }
            // The launch's read, then the welcome's own as it shows again.
            try #require(
                welcome.host.line.handOnHeld(call: "listLibraries")
            )
            try await welcome.settle {
                try welcome.control("Create new library…") != nil
            }
            try #require(
                welcome.host.line.handOnHeld(call: "listLibraries")
            )
            try await welcome.settle {
                try welcome.control("Create new library…") != nil
            }
            #expect(try welcome.control("Retry") == nil)
            #expect(try welcome.control("Details") == nil)
        }
    }
}

// MARK: Switching libraries

extension LibrarySessionTests {

    @Test("a failed or locked switch leaves the open library open")
    func librarySessionKeepsTheOpenLibraryThroughAFailedSwitch() async throws {
        let libraries = [Self.home, Self.other, Self.third]
        try await Welcome.with(libraries: libraries) { welcome in
            let delegate = welcome.app.delegate
            try await welcome.launch { welcome.app.libraryIsOpen }
            let open = try #require(delegate.appService)

            welcome.host.openError.change { $0 = Self.locked }
            try await welcome.count(.libraryOpening(.lockedSwitch)) {
                try welcome.app.delegate.chooseFromOpenLibrary(Self.other.title)
            } until: {
                try welcome.shows("Library locked")
            }
            #expect(delegate.loadError == nil)
            #expect(delegate.appService === open)

            welcome.host.openError.change { $0 = nil }
            try await welcome.count(.libraryOpening(.pickOpenLibrary)) {
                try welcome.app.delegate.chooseFromOpenLibrary(Self.home.title)
            } until: {
                try welcome.shows("No albums")
            }
            #expect(try !welcome.shows("Library locked"))
            #expect(delegate.appService === open)

            welcome.host.openError.change {
                $0 = .Failed(error: Self.refused)
            }
            try await welcome.count(.libraryOpening(.failedSwitch)) {
                try welcome.app.delegate.chooseFromOpenLibrary(Self.third.title)
            } until: {
                delegate.loadError != nil
            }
            #expect(delegate.appService === open)
            #expect(try welcome.shows("No albums"))
            try await welcome.withKeyFocus {
                try await welcome.countPress(
                    .mainWindow(.openActivityPanel),
                    "Activity"
                ) {
                    welcome.popover != nil
                }
                let panel = try await welcome.openPopover()
                #expect(
                    try welcome.words(in: panel).contains("Could not open")
                )
            }

            #expect(welcome.calls("openLibrary").isEmpty)
            #expect(
                welcome.sessionCalls == [
                    "openLibrary \(Self.home.id), true, progress",
                    "openLibrary \(Self.other.id), true, progress",
                    "openLibrary \(Self.third.id), true, progress",
                ]
            )
        }
    }

    @Test("picking the open library gives up an open still under way")
    func librarySessionGivesUpAnOpenForTheOpenLibrary() async throws {
        try await Welcome.with(libraries: [Self.home, Self.other]) { welcome in
            let delegate = welcome.app.delegate
            try await welcome.launch { welcome.app.libraryIsOpen }
            let open = try #require(delegate.appService)
            let gate = DispatchSemaphore(value: 0)
            welcome.host.openGate.change { $0 = gate }
            welcome.host.openError.change { $0 = Self.locked }
            try welcome.app.delegate.chooseFromOpenLibrary(Self.other.title)
            try await welcome.held(
                "openLibrary",
                arguments: "\(Self.other.id), true, progress"
            )

            try await welcome.count(
                .libraryOpening(.pickOpenLibrary),
                whileLoading: true
            ) {
                try welcome.app.delegate.chooseFromOpenLibrary(Self.home.title)
                gate.signal()
                // The open given up ends off the main thread, with the
                // library's screen already back, so no settle waits for it.
                try await Wait.until("the open given up to end") {
                    delegate.openProgress == nil
                }
            }
            #expect(try welcome.shows("No albums"))
            #expect(try !welcome.shows("Library locked"))
            #expect(delegate.appService === open)
        }
    }

    @Test("a created library opens before the open one closes")
    func librarySessionOpensACreatedLibraryBeforeClosingTheOpenOne()
        async throws
    {
        try await Welcome.with(libraries: [Self.home]) { welcome in
            try await welcome.launch { welcome.app.libraryIsOpen }
            try await welcome.withKeyFocus {
                try await welcome.app.chooseInFileMenu("New Library…")
                try await welcome.settle {
                    welcome.window.attachedSheet?.isKeyWindow == true
                }
                try welcome.press("Add library…", role: "AXPopUpButton")
                try await welcome.settle { !OpenMenu.titles().isEmpty }
                try OpenMenu.press("Create new library…")
                try await welcome.settle()
                try welcome.type("Nora")
                try await welcome.settle()
                try await welcome.countPress(
                    .libraryOpening(.createOverOpenOne),
                    "Create"
                ) {
                    welcome.window.attachedSheet == nil
                }
            }
            #expect(
                welcome.app.delegate.appService?.libraryId == "new-library"
            )
            #expect(
                welcome.sessionCalls == [
                    "openLibrary \(Self.home.id), true, progress",
                    "openOpenedLibrary true",
                    "closeLibrary ",
                ]
            )
        }
    }

    @Test("a folder opened after a failed quit goes into the open library")
    func librarySessionOpensALaunchsFolderAfterACancelledQuit() async throws {
        try await TemporaryFolders.with(["Album"]) { folders in
            try await Welcome.with(libraries: [Self.home]) { welcome in
                let delegate = welcome.app.delegate
                try await welcome.launch { welcome.app.libraryIsOpen }
                let handle = try #require(welcome.host.openedHandle.value)
                handle.closeError.change { $0 = Self.closeFailure }

                try await welcome.withKeyFocus {
                    #expect(
                        delegate.applicationShouldTerminate(NSApp)
                            == .terminateLater
                    )
                    try await welcome.settle {
                        welcome.window.attachedSheet != nil
                    }
                    try welcome.press("OK")
                    try await welcome.settle {
                        welcome.window.attachedSheet == nil
                    }
                    try welcome.clickLibrary(Self.home.title)
                    try await welcome.settle { welcome.app.libraryIsOpen }
                }
                // No work budget: the folder arrives from another process,
                // and no input draws.
                delegate.application(NSApp, open: folders)
                try await welcome.settle {
                    !welcome.calls("import.addWatchedFolder").isEmpty
                }
                #expect(
                    welcome.calls("import.addWatchedFolder") == [
                        folders[0].pathBytes.base64EncodedString()
                    ]
                )
            }
        }
    }

    @Test("each library that opens checks its Discogs key without an alert")
    func librarySessionRechecksTheDiscogsKeyOfEachLibraryItOpens()
        async throws
    {
        try await Welcome.with(libraries: [Self.home, Self.other]) { welcome in
            let delegate = welcome.app.delegate
            try await welcome.launch { welcome.app.libraryIsOpen }
            #expect(welcome.calls("revalidateDiscogsToken").count == 1)

            welcome.host.line.hold(call: "revalidateDiscogsToken")
            try await welcome.count(.mainWindow(.switchToListedLibrary)) {
                try welcome.app.delegate.chooseFromOpenLibrary(Self.other.title)
            } until: {
                delegate.appService?.libraryId == Self.other.id
            }
            #expect(welcome.calls("revalidateDiscogsToken").count == 1)
            let handle = try #require(welcome.host.openedHandle.value)
            handle.fakeSettings.discogsRecheckError.change {
                $0 = Self.refused
            }
            try #require(
                welcome.host.line.handOnHeld(call: "revalidateDiscogsToken")
            )
            try await welcome.settle()
            #expect(welcome.window.attachedSheet == nil)
            let service = try #require(delegate.appService)
            #expect(!service.hasDisplayedErrorForTesting)
        }
    }

}

// MARK: A locked keychain

extension LibrarySessionTests {

    @Test("Try again with the keychain still locked opens the same library")
    func librarySessionRetriesALockedOpenById() async throws {
        try await Welcome.with(libraries: [Self.home]) { welcome in
            welcome.host.openError.change { $0 = Self.locked }
            try await welcome.withKeyFocus {
                try welcome.clickLibrary(Self.home.title)
                try await welcome.settle { try welcome.shows("Library locked") }
            }
            try await welcome.countPress(
                .libraryOpening(.retryStillLocked),
                "Try again"
            ) {
                try welcome.shows("Library locked")
            }
            #expect(try welcome.control("Try again") != nil)
            #expect(try welcome.control("Details") == nil)
            let open = "openLibrary \(Self.home.id), true, progress"
            #expect(welcome.sessionCalls == [open, open])
        }
    }

    @Test("unlocking the Mac opens the library that waits, once")
    func unlockRetriesPendingLibraryOnce() async throws {
        try await Welcome.with(libraries: [Self.home, Self.other]) { welcome in
            let delegate = welcome.app.delegate
            delegate.startWatchingForKeychainUnlock()
            welcome.host.openError.change { $0 = Self.locked }
            try await welcome.launch { try welcome.shows("Library locked") }

            try await welcome.count(.libraryOpening(.retryStillLocked)) {
                Self.unlockTheMac()
            } until: {
                try welcome.shows("Library locked")
            }
            #expect(
                welcome.calls("openLibrary") == [
                    "\(Self.home.id), true, progress"
                ]
            )

            welcome.host.openError.change { $0 = nil }
            try welcome.app.delegate.chooseFromOpenLibrary(Self.other.title)
            try await welcome.settle {
                delegate.appService?.libraryId == Self.other.id
            }
            let calls = welcome.host.line.calls.all.count
            welcome.app.counter.startInteraction()
            Self.unlockTheMac()
            try await welcome.settle()
            #expect(welcome.host.line.calls.all.count == calls)
            #expect(welcome.app.counter.bodyRuns == [:])
        }
    }

}

// MARK: An open that ends early

extension LibrarySessionTests {

    @Test("an open that ends early shows why its close failed")
    func librarySessionShowsAFailedCloseAfterACancelledSeed() async throws {
        try await Welcome.with(libraries: [Self.home]) { welcome in
            let delegate = welcome.app.delegate
            welcome.host.line.hold(call: "getUploadsPaused")
            delegate.screen = .loading(.findingLibraries)
            delegate.loadInitialState()
            try await welcome.settleLoading {
                !welcome.calls("getUploadsPaused").isEmpty
            }
            let handle = try #require(welcome.host.openedHandle.value)
            handle.fakeSync.uploadsPausedError.change { $0 = .Cancelled }
            handle.closeError.change { $0 = Self.closeFailure }
            // No work budget: the launch opens the library with no input.
            try await welcome.withKeyFocus {
                try #require(
                    welcome.host.line.handOnHeld(call: "getUploadsPaused")
                )
                try await welcome.settle {
                    welcome.window.attachedSheet != nil
                }
                let words = try welcome.words()
                #expect(words.contains("Could not close the library"))
                #expect(words.contains { $0.contains(Self.closeRefusal) })
            }
            #expect(!welcome.app.libraryIsOpen)
            #expect(try welcome.libraryRow(Self.home.title) != nil)
        }
    }

}

// MARK: Fixtures

extension LibrarySessionTests {

    /// Runs `body` over the welcome window of a launch that could not read the
    /// libraries.
    private static func withFailedDiscovery(
        _ body: (Welcome) async throws -> Void
    ) async throws {
        try await Welcome.with(prepare: refuseListing) { welcome in
            try await welcome.launch { try welcome.control("Details") != nil }
            try await body(welcome)
        }
    }

    private static func refuseListing(_ host: WelcomeHost) {
        host.listLibrariesFailure.change { $0 = refused }
    }

    private static func openDiscoveryDetails(_ welcome: Welcome) async throws {
        try await welcome.countPress(
            .libraryOpening(.showListFailureDetails),
            "Details"
        ) {
            welcome.window.attachedSheet != nil
        }
    }

    private static func expectOneFailedReadNotice(_ welcome: Welcome) throws {
        #expect(try welcome.controls("Details", role: "AXButton").count == 1)
        #expect(try welcome.controls("Retry", role: "AXButton").count == 1)
    }

    /// The signals macOS sends as the person unlocks the Mac.
    private static func unlockTheMac() {
        let workspace = NSWorkspace.shared
        for name in [
            NSWorkspace.screensDidWakeNotification,
            NSWorkspace.sessionDidBecomeActiveNotification,
        ] {
            workspace.notificationCenter.post(name: name, object: workspace)
        }
    }
}

extension Welcome {
    /// Finds this Mac's libraries and opens the first, as a launch does, and
    /// waits until `condition` holds.
    fileprivate func launch(
        until condition: @MainActor () throws -> Bool
    ) async throws {
        app.delegate.screen = .loading(.findingLibraries)
        app.delegate.loadInitialState()
        try await settle(condition)
    }

    /// The calls that opened and closed libraries, in order.
    fileprivate var sessionCalls: [String] {
        let names = ["openLibrary", "openOpenedLibrary", "closeLibrary"]
        return host.line.calls.all
            .filter { names.contains($0.name) }
            .map { "\($0.name) \($0.arguments)" }
    }
}
