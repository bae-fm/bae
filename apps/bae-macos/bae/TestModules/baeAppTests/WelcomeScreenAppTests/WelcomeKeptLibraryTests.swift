import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWelcomeTestSupport

/// Spec, §6.5: the welcome window over a library that another computer keeps,
/// while that computer does not answer.
@MainActor
@Suite("The welcome screen and a library that a computer keeps", .serialized)
struct WelcomeKeptLibraryTests {
    private typealias Codes = WelcomeFlowFixture

    private static let notReached =
        "The computer that keeps this library does not answer"
    private static let localNetworkOff = "bae cannot use your local network"
    private static let computer = "Ana’s Mac"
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
                host.line.hold(call: "joinWithPairing")
            }
        ) { welcome in
            try await welcome.withKeyFocus {
                try await Self.enter(Codes.pairingCode, into: welcome)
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
                host.bootstrapError.change {
                    $0 = .Diagnostic(
                        category: .storage(failure: .computerNotReached),
                        detail: "no address answered"
                    )
                }
            }
        ) { welcome in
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
                try welcome.window.closeSheet {
                    try welcome.press("Try again")
                }
                try await welcome.held("restoreFromCode")
                try await welcome.settle()
            }
            #expect(
                welcome.calls("restoreFromCode")
                    == Array(
                        repeating: "\(Codes.restoreCode), no key",
                        count: 2
                    )
            )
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
            }
        ) { welcome in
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
