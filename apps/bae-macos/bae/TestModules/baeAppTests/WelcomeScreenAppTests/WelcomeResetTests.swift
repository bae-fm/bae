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

/// Spec, §6.4: the reset of this Mac's copy of a library, and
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
                try await welcome.openResetScreen(of: Self.library)
                #expect(try welcome.shows("Could not open"))
                #expect(
                    try welcome.shows(
                        "Something is wrong with this library’s data."
                    )
                )
                #expect(try welcome.control("Retry") == nil)
                try await welcome.askToReset()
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
                try await welcome.openResetScreen(of: Self.library)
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
                try await welcome.openResetScreen(of: Self.library)
                try await welcome.askToReset()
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
        let stopped = Self.stopped(by: .reset(from: .cloud))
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
        let stopped = Self.stopped(by: .reset(from: .cloud))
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
        let unfinished = BridgeOpenError.ResetUnfinished(
            from: .cloud,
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
    private static func stopped(by: UnfinishedReplacement) -> BridgeLibrary {
        let state: BridgeLibraryState =
            switch by {
            case .reset(let from):
                .resetUnfinished(
                    from: from,
                    line: bridgeResetWords(from: from).unfinished
                )
            case .restore:
                .restoreUnfinished(
                    lineKey: "core.error.replacement_unfinished.restore"
                )
            }
        return .fake(
            name: "Home library",
            state: state,
            offersOpen: false
        )
    }
}

/// The resets of a library that a computer keeps.
extension WelcomeResetTests {
    @Test(
        "A reset of a library that a computer keeps names where it is kept",
        arguments: [
            (BridgeStoredAt.computer(name: "Studio Mac"), "Studio Mac"),
            (.thisComputer, "shared copy"),
        ]
    )
    func aResetOfAKeptLibraryNamesWhereItIsKept(
        from: BridgeStoredAt,
        place: String
    ) async throws {
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
            welcome.host.bootstrapError.change { $0 = Self.unreachable }
            try await welcome.withKeyFocus {
                try await welcome.openResetScreen(of: Self.library, from: from)
                #expect(try welcome.control("Reset from \(place)…") != nil)
                try await welcome.askToReset(from: from)
                #expect(try welcome.shows("Reset from \(place)?"))
                try welcome.press("Reset")
                try await welcome.settle {
                    try welcome.control("Retry") != nil
                }
            }
            #expect(try welcome.shows("Could not reset from \(place)"))
        }
    }

    @Test(
        "A stopped reset of a library that a computer keeps names where it is kept",
        arguments: [
            (BridgeStoredAt.computer(name: "Studio Mac"), "Studio Mac"),
            (.thisComputer, "shared copy"),
        ]
    )
    func aStoppedResetOfAKeptLibraryNamesWhereItIsKept(
        from: BridgeStoredAt,
        place: String
    ) async throws {
        let stopped = Self.stopped(by: .reset(from: from))
        try await WelcomeWindow.with(libraries: [stopped]) { welcome in
            welcome.host.bootstrapError.change { $0 = Self.unreachable }
            try await welcome.withKeyFocus {
                #expect(
                    try welcome.shows("Reset from \(place) did not finish.")
                )
                try await welcome.openLibraryMenu()
                try OpenMenu.press("Finish reset from \(place)")
                try await welcome.settle {
                    try welcome.control("Finish reset from \(place)") != nil
                }
            }
            #expect(try welcome.shows("Finish reset from \(place)?"))
            #expect(try welcome.shows("Reset from \(place) did not finish."))
        }
    }
}
