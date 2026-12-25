import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWelcomeTestSupport
@testable import baeWorkBudgets

/// Spec, §5.6: the reset of this Mac's copy of a library from the cloud, and
/// the reset or restore that stopped partway.
@MainActor
@Suite("The welcome screen's resets", .serialized)
struct WelcomeResetTests {
    private static let library = BridgeLibrary.fake(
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

    private static let damaged = BridgeOpenError.ResetFromCloud(
        error: .Diagnostic(category: .databaseDamaged, detail: "damaged")
    )

    private static let unreachable = BridgeError.Diagnostic(
        category: .network,
        detail: "The storage did not answer"
    )

    private static let signedOut = BridgeError.Diagnostic(
        category: .signedOut(provider: .dropbox),
        detail: "Dropbox refused the saved sign-in"
    )

    @Test(
        "A library whose data is damaged offers a reset from the cloud, which warns before it resets"
    )
    func aFailedOpenOffersResetFromCloud() async throws {
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
            try await welcome.withKeyFocus {
                try await Self.openResetScreen(welcome)
                #expect(try welcome.shows("Could not open"))
                #expect(
                    try welcome.shows(
                        "Something is wrong with this library’s data."
                    )
                )
                #expect(try welcome.control("Retry") == nil)
                try await Self.askToReset(welcome)
                #expect(
                    try welcome.shows(
                        "Resetting will discard edits on this device that have not\u{00a0}synced."
                    )
                )
                #expect(welcome.calls("confirmDeviceReset").isEmpty)
                welcome.host.succeedReset(of: Self.library.id)
                try await welcome.countPress(.welcomeRecovery(.reset), "Reset")
                {
                    welcome.app.libraryIsOpen
                }
            }
            #expect(welcome.calls("confirmDeviceReset") == [Self.library.id])
            #expect(welcome.window.attachedSheet == nil)
            #expect(try welcome.shows("No albums"))
        }
    }

    @Test("Cancel on the reset screen returns to the list and resets nothing")
    func cancelLeavesTheResetScreen() async throws {
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
            try await welcome.withKeyFocus {
                try await Self.openResetScreen(welcome)
                try await welcome.countPress(
                    .welcomeRecovery(.cancelReset),
                    "Cancel"
                ) {
                    try welcome.shows("Your libraries")
                }
            }
            #expect(try welcome.libraryRow(Self.library.title) != nil)
            #expect(
                welcome.host.line.calls.all.allSatisfy {
                    $0.name != "prepareDeviceReset"
                }
            )
        }
    }

    @Test("Retry after a failed reset resets again with no second warning")
    func aFailedResetRetriesWithoutTheWarning() async throws {
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
            welcome.host.bootstrapError.change { $0 = Self.unreachable }
            try await welcome.withKeyFocus {
                try await Self.openResetScreen(welcome)
                try await Self.askToReset(welcome)
                try welcome.press("Reset")
                try await welcome.settle {
                    try welcome.control("Retry") != nil
                }
                #expect(try welcome.shows("Could not reset from cloud"))
                welcome.host.succeedReset(of: Self.library.id)
                try await welcome.countPress(
                    .welcomeRecovery(.retryReset),
                    "Retry"
                ) {
                    welcome.app.libraryIsOpen
                }
            }
            #expect(welcome.calls("confirmDeviceReset") == [Self.library.id])
            #expect(welcome.window.attachedSheet == nil)
        }
    }

    @Test(
        "A finish of a reset that the provider refuses offers Sign in again, which finishes it"
    )
    func aRefusedSignInOffersToSignInAgain() async throws {
        let stopped = Self.stopped(by: .reset)
        try await WelcomeWindow.with(libraries: [stopped]) { welcome in
            welcome.host.bootstrapError.change { $0 = Self.signedOut }
            try await welcome.withKeyFocus {
                try await welcome.openLibraryMenu()
                try OpenMenu.press("Finish reset from cloud")
                try await welcome.settle {
                    try welcome.control("Sign in again…") != nil
                }
                welcome.host.succeedReset(of: stopped.id)
                try await welcome.countPress(
                    .welcomeRecovery(.signInAgain),
                    "Sign in again…"
                ) {
                    welcome.app.libraryIsOpen
                }
            }
            #expect(welcome.calls("finishResetSignedIn") == [stopped.id])
        }
    }

    @Test(
        "Finish reset from cloud in a library's menu finishes a reset that stopped partway"
    )
    func aStoppedResetFinishesFromTheMenu() async throws {
        let stopped = Self.stopped(by: .reset)
        try await WelcomeWindow.with(libraries: [stopped]) { welcome in
            welcome.host.bootstrapError.change { $0 = Self.unreachable }
            try await welcome.withKeyFocus {
                try await welcome.openLibraryMenu()
                try OpenMenu.press("Finish reset from cloud")
                try await welcome.settle {
                    try welcome.control("Finish reset from cloud") != nil
                }
                #expect(try welcome.shows("Finish reset from cloud?"))
                #expect(welcome.calls("resumeReplacement") == [stopped.id])
                welcome.host.succeedReset(of: stopped.id)
                try await welcome.countPress(
                    .welcomeRecovery(.finishReset),
                    "Finish reset from cloud"
                ) {
                    welcome.app.libraryIsOpen
                }
            }
            #expect(welcome.calls("resumeReplacement") == [stopped.id])
        }
    }

    @Test(
        "Finish restoring in a library's menu finishes a restore that stopped partway, and Back returns to the list"
    )
    func aStoppedRestoreFinishesFromTheMenu() async throws {
        let stopped = Self.stopped(by: .restore)
        try await WelcomeWindow.with(libraries: [stopped]) { welcome in
            welcome.host.bootstrapError.change { $0 = Self.unreachable }
            try await welcome.withKeyFocus {
                try await welcome.openLibraryMenu()
                try await welcome.count(.welcomeRecovery(.finishRestore)) {
                    try OpenMenu.press("Finish restoring")
                } until: {
                    try welcome.control("Back") != nil
                        && !welcome.calls("resumeReplacement").isEmpty
                }
                #expect(welcome.calls("resumeReplacement") == [stopped.id])
                #expect(try welcome.shows("Finish restoring this library"))
                #expect(try welcome.control("Scan") != nil)
                try await welcome.countPress(
                    .welcomeRecovery(.leaveRestore),
                    "Back"
                ) {
                    try welcome.shows("Your libraries")
                }
            }
            #expect(try welcome.libraryRow(stopped.title) != nil)
            #expect(try welcome.control("More", role: "AXPopUpButton") != nil)
            #expect(!welcome.app.libraryIsOpen)
        }
    }

    @Test(
        "An open of a library whose reset stopped partway finishes it, and Close returns to the list"
    )
    func anOpenOfAStoppedResetFinishesIt() async throws {
        let unfinished = BridgeOpenError.ReplacementUnfinished(
            by: .reset,
            error: .Diagnostic(
                category: .replacementUnfinished(by: .reset),
                detail: "reset_device"
            )
        )
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
            welcome.host.openError.change { $0 = unfinished }
            welcome.host.bootstrapError.change { $0 = Self.unreachable }
            try await welcome.withKeyFocus {
                try await welcome.count(.welcomeRecovery(.openStoppedReset)) {
                    try welcome.clickLibrary(Self.library.title)
                } until: {
                    try welcome.control("Close") != nil
                }
                #expect(try welcome.shows("Finish reset from cloud?"))
                #expect(
                    welcome.calls("resumeReplacement") == [Self.library.id]
                )
                try await welcome.countPress(
                    .welcomeRecovery(.closeStoppedReset),
                    "Close"
                ) {
                    try welcome.shows("Your libraries")
                }
            }
            #expect(try welcome.libraryRow(Self.library.title) != nil)
            #expect(!welcome.app.libraryIsOpen)
        }
    }

    /// The library as the list shows it once a reset or restore of its copy
    /// stopped partway.
    private static func stopped(by: BridgeReplacedBy) -> BridgeLibrary {
        let lineKey =
            switch by {
            case .reset: "core.error.replacement_unfinished.reset"
            case .restore: "core.error.replacement_unfinished.restore"
            }
        return .fake(
            name: "Home library",
            state: .replacementUnfinished(by: by, lineKey: lineKey),
            offersOpen: false
        )
    }

    /// Clicks the library, whose open fails as damaged, and goes on from its
    /// notice to the reset screen.
    private static func openResetScreen(_ welcome: WelcomeWindow) async throws {
        welcome.host.openError.change { $0 = damaged }
        try welcome.clickLibrary(library.title)
        try await welcome.settle {
            try welcome.control("Reset from cloud…") != nil
        }
        try welcome.press("Reset from cloud…")
        try await welcome.settle { try welcome.control("Cancel") != nil }
    }

    /// Presses Reset from cloud… on the reset screen, which shows its warning.
    private static func askToReset(_ welcome: WelcomeWindow) async throws {
        try welcome.press("Reset from cloud…")
        try await welcome.settle { welcome.window.attachedSheet != nil }
    }
}
