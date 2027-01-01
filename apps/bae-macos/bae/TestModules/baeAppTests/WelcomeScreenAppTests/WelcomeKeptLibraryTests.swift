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

    @Test("Try again joins under the name that the person already typed")
    func tryAgainJoinsUnderTheNameAlreadyTyped() async throws {
        try await WelcomeWindow.with(
            prepare: { host in
                host.codes.change { $0 = Codes.codes }
                host.bootstrapError.change { $0 = Self.computerNotReached }
            },
            { welcome in
                let join = "\(Codes.inviteCode), Ines"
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
                        try welcome.control("Try again") != nil
                    }
                    #expect(try welcome.shows(Self.notReached))
                    #expect(welcome.calls("joinWithInvite") == [join])

                    welcome.host.line.hold(call: "joinWithInvite")
                    try await welcome.countPress(
                        .welcomeCode(.tryUnreachedJoinAgain),
                        "Try again"
                    ) {
                        try welcome.control("Try again") == nil
                    }
                    try await welcome.held("joinWithInvite")
                    #expect(welcome.calls("joinWithInvite") == [join])

                    welcome.host.line.release(call: "joinWithInvite")
                    try await welcome.settle {
                        try welcome.control("Try again") != nil
                    }
                    #expect(try welcome.shows(Self.notReached))
                }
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
    func tryAgainGoesOnWithARestoreThatDidNotReachTheComputer() async throws {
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
