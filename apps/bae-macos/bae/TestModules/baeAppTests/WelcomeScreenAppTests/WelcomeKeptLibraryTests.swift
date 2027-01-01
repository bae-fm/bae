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

/// Spec, §6.5: the welcome window over a library that another computer keeps,
/// while that computer does not answer.
@MainActor
@Suite("The welcome screen and a library that a computer keeps", .serialized)
struct WelcomeKeptLibraryTests {
    private typealias Codes = WelcomeFlowFixture

    private static let notReached =
        "The computer that keeps this library does not answer"
    private static let localNetworkOff = "bae cannot use your local network"
    private static let computerNotReached = BridgeError.Diagnostic(
        category: .storage(failure: .computerNotReached),
        detail: "no address answered"
    )
    private nonisolated static let computer = "Ana’s Mac"
    private static let library = BridgeLibrary.fake(
        name: "Home library",
        state: .openable(storage: .ownComputer(computer: computer))
    )

    @Test("The number stays while the computer does not answer")
    func theNumberStaysWhileTheComputerDoesNotAnswer() async throws {
        try await WelcomeWindow.with(
            prepare: { host in
                host.codes.change { $0 = Codes.codes }
                host.bootstrapStates.change { $0 = [Codes.waiting] }
                host.line.hold(call: "joinWithInvite")
            },
            { welcome in
                try await welcome.withKeyFocus {
                    try await Self.enter(Codes.inviteCode, into: welcome)
                    try await welcome.settle {
                        try welcome.control("Join") != nil
                    }
                    try await welcome.fill("Your name", "Ines")
                    try await welcome.settle {
                        try welcome.control("Join")?.enabled == true
                    }
                    try welcome.press("Join")
                    try await welcome.settle {
                        try welcome.words().contains(Codes.confirmation)
                    }
                }
                #expect(try !welcome.shows(Self.notReached))

                var unanswered = Codes.waiting
                unanswered.unanswered = true
                welcome.host.moveBootstrap(to: unanswered)
                try await welcome.settle { try welcome.shows(Self.notReached) }
                let words = try welcome.words()
                #expect(words.contains(Codes.confirmation), "\(words)")
                #expect(
                    words.contains { $0.contains("bae keeps trying.") },
                    "\(words)"
                )

                welcome.host.moveBootstrap(to: Codes.waiting)
                try await welcome.settle { try !welcome.shows(Self.notReached) }
                #expect(try welcome.words().contains(Codes.confirmation))
            }
        )
    }

    @Test(
        "Try again runs a restore that did not reach the computer once more",
        arguments: [false, true]
    )
    func tryAgainRunsTheRestoreAgain(localNetworkRefused: Bool) async throws {
        try await WelcomeWindow.with(
            prepare: { host in
                host.codes.change { $0 = Codes.codes }
                host.localNetworkRefused.change { $0 = localNetworkRefused }
                host.bootstrapError.change { $0 = Self.computerNotReached }
            },
            { welcome in
                try await welcome.withKeyFocus {
                    try await Self.enter(Codes.restoreCode, into: welcome)
                    try await welcome.settle {
                        try welcome.control("Try again") != nil
                    }
                }
                #expect(
                    try welcome.shows(
                        localNetworkRefused
                            ? Self.localNetworkOff : Self.notReached
                    )
                )
                #expect(
                    try (welcome.control("Open System Settings…") != nil)
                        == localNetworkRefused
                )
                #expect(try welcome.control("Continue") == nil)

                welcome.host.line.hold(call: "restoreFromCode")
                try await welcome.withKeyFocus {
                    try await welcome.countPress(
                        .welcomeCode(.tryUnreachedCodeAgain),
                        "Try again",
                        closesSheet: true
                    ) {
                        try welcome.control("Try again") == nil
                    }
                    try await welcome.held("restoreFromCode")
                }
                #expect(
                    welcome.calls("restoreFromCode")
                        == ["\(Codes.restoreCode), no key"]
                )
            }
        )
    }

    @Test(
        "Open System Settings… opens the local network's page, or says that it did not open",
        arguments: [true, false]
    )
    func openSystemSettingsOpensTheLocalNetworksPage(opens: Bool) async throws {
        let links = OpenedLinks(opens: opens)
        try await WelcomeWindow.with(
            links: links,
            prepare: { host in
                host.codes.change { $0 = Codes.codes }
                host.localNetworkRefused.change { $0 = true }
                host.bootstrapError.change { $0 = Self.computerNotReached }
            },
            { welcome in
                try await welcome.withKeyFocus {
                    try await Self.enter(Codes.restoreCode, into: welcome)
                    try await welcome.settle {
                        try welcome.control("Open System Settings…") != nil
                    }
                    try welcome.press("Open System Settings…")
                    try await welcome.settle {
                        try !links.addresses.isEmpty
                            && welcome.shows("System Settings did not open.")
                                != opens
                    }
                }
                #expect(
                    links.addresses.map(\.absoluteString) == [
                        "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_LocalNetwork"
                    ]
                )
            }
        )
    }

    @Test(
        "Try again goes on with a stopped restore that did not reach the computer"
    )
    func tryAgainGoesOnWithAStoppedRestore() async throws {
        let stopped = BridgeLibrary.fake(
            name: "Home library",
            state: .replacementUnfinished(
                by: .restore,
                lineKey: "core.error.replacement_unfinished.restore"
            ),
            offersOpen: false
        )
        try await WelcomeWindow.with(
            libraries: [stopped],
            prepare: { host in
                host.bootstrapError.change { $0 = Self.computerNotReached }
            },
            { welcome in
                try await welcome.withKeyFocus {
                    try await welcome.openLibraryMenu()
                    try OpenMenu.press("Finish restoring")
                    try await welcome.settle {
                        try welcome.control("Try again") != nil
                    }
                    #expect(try welcome.shows(Self.notReached))
                    #expect(try welcome.control("Finish restoring") == nil)
                    #expect(welcome.calls("resumeReplacement") == [stopped.id])

                    try welcome.press("Try again")
                    try await welcome.settle {
                        welcome.calls("resumeReplacement")
                            == [stopped.id, stopped.id]
                    }
                }
            }
        )
    }

    @Test(
        "Delete on the Mac that keeps the library says that sync ends, and deletes it",
        arguments: [
            (
                .openable(storage: .ownComputer(computer: nil)),
                "removeLibrary"
            ),
            (
                .unreadable(
                    error: .Diagnostic(
                        category: .databaseDamaged,
                        detail: "damaged"
                    )
                ),
                "removeUnopenableLibrary"
            ),
        ] as [(BridgeLibraryState, String)]
    )
    func deletingTheKeptLibraryEndsSync(
        state: BridgeLibraryState,
        call: String
    ) async throws {
        var library = BridgeLibrary.fake(
            name: "Home library",
            state: state,
            offersOpen: call == "removeLibrary"
        )
        library.keptHere = true
        try await WelcomeWindow.with(libraries: [library]) { welcome in
            try await welcome.withKeyFocus {
                try await welcome.askToRemove("Delete…")
                let words = try welcome.words()
                #expect(
                    words.contains {
                        $0.hasPrefix("Sync will end for your other devices")
                    },
                    "\(words)"
                )
                #expect(welcome.calls(call).isEmpty)
                try welcome.press("Delete")
                try await welcome.settle {
                    try welcome.control("Create new library…") != nil
                }
            }
            #expect(welcome.calls(call) == [library.id])
        }
    }

    @Test(
        "Remove says that the computer does not answer, and beside it what would be lost",
        arguments: [false, true]
    )
    func removeSaysThatTheComputerDoesNotAnswer(holdsUnsent: Bool)
        async throws
    {
        try await WelcomeWindow.with(
            libraries: [Self.library],
            prepare: { host in
                host.removals.before.change {
                    $0 = BridgeBeforeRemoval(
                        holdsUnsent: holdsUnsent,
                        computerAway: Self.computer
                    )
                }
            },
            { welcome in
                try await welcome.withKeyFocus {
                    try await welcome.askToRemove()
                    let words = try welcome.words()
                    #expect(
                        words.contains {
                            $0.contains("\(Self.computer) does not answer.")
                        },
                        "\(words)"
                    )
                    #expect(
                        words.contains { $0.contains("will be lost") }
                            == holdsUnsent,
                        "\(words)"
                    )
                    #expect(try welcome.control("Remove")?.enabled == true)
                }
                #expect(welcome.calls("removeLibrary").isEmpty)
            }
        )
    }

    @Test(
        "Deleting a saved code says that nothing goes from the computer that keeps the library",
        arguments: [
            (.ownComputer(computer: computer), computer),
            // A code from before the computer first served the library.
            (nil, "Kept on a computer"),
        ] as [(BridgeStorageLocation?, String)]
    )
    func deletingASavedCodeNamesTheComputer(
        location: BridgeStorageLocation?,
        place: String
    ) async throws {
        let code = BridgeSavedRestoreCodeInfo(
            name: "Studio",
            libraryId: "library-9",
            location: location,
            oauthAccess: nil,
            s3Key: .unused
        )
        try await WelcomeWindow.with(
            prepare: { host in
                host.savedCodes.change {
                    $0 = [.readable(code: PreviewSavedRestoreCode(code))]
                }
            },
            { welcome in
                #expect(try welcome.shows(place))
                try await welcome.withKeyFocus {
                    try await welcome.askToRemove("Delete…")
                    let words = try welcome.words()
                    #expect(
                        words.contains {
                            $0.hasSuffix(
                                "or anything on this Mac or on the computer that keeps the library."
                            )
                        },
                        "\(words)"
                    )
                }
            }
        )
    }

    /// Types `code` in the Enter code sheet and continues.
    private static func enter(_ code: String, into welcome: WelcomeWindow)
        async throws
    {
        try await welcome.openCodeSheet()
        try welcome.type(code)
        try await welcome.settle {
            try welcome.control("Continue")?.enabled == true
        }
        try welcome.press("Continue")
    }
}
