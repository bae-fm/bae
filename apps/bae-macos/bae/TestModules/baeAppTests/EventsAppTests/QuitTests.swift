import AppKit
import BaeKit
import FakeCore
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeWelcomeTestSupport
@testable import baeWorkBudgets

/// Spec, §9.1: Quit waits for the open library's close, which saves the
/// playback state. A quit in a test would end the test's own app, so each
/// test asks the delegate what AppKit asks it on *Quit bae*.
@MainActor
@Suite("Quit", .serialized)
struct QuitTests {
    @Test("A quit closes the library once and lets the app end")
    func quitBaeSavesPlaybackOnceAndClosesSettings() async throws {
        try await OpenApp.with { open in
            _ = try await open.openSettings()
            let application = FakeApplicationTermination()

            try await open.count(.appLifecycle(.quit)) {
                #expect(
                    open.delegate.answerQuit(of: application)
                        == .terminateLater
                )
            } until: {
                application.replies == [true]
            }

            // The close saves the playback state.
            #expect(open.calls("closeLibrary") == [""])
        }
    }

    @Test("A quit whose close fails keeps bae open until the next one")
    func aQuitWhoseCloseFailsKeepsBaeOpenUntilTheNextOne() async throws {
        try await OpenApp.with { handle in
            handle.closeError.change {
                $0 = .Diagnostic(
                    category: .internal,
                    detail: "The fixture could not close"
                )
            }
        } _: { open in
            let settings = try await open.openSettings()
            let application = FakeApplicationTermination()

            try await settings.withKeyFocus {
                try await open.count(.appLifecycle(.quitWithFailingClose)) {
                    #expect(
                        open.delegate.answerQuit(of: application)
                            == .terminateLater
                    )
                } until: {
                    application.replies == [false]
                        && settings.window.attachedSheet != nil
                }

                #expect(open.main.isVisible)
                #expect(settings.window.isVisible)
                try await settings.closeAlert(
                    saying: "The fixture could not close"
                )
            }

            #expect(
                open.delegate.answerQuit(of: application) == .terminateNow
            )
            #expect(open.calls("closeLibrary") == [""])
        }
    }

    @Test("A quit while bae starts leaves the restore that core finishes")
    func aQuitWhileBaeStartsLeavesTheRestoreItFinishes() async throws {
        try await Self.withARestoreToFinish(beside: []) { welcome in
            welcome.app.delegate.screen = .loading(.findingLibraries)
            welcome.app.delegate.loadInitialState()
            try await welcome.settle {
                welcome.calls("finishRestore").count == 1
            }
            let application = FakeApplicationTermination()
            #expect(
                welcome.app.delegate.answerQuit(of: application)
                    == .terminateNow
            )
            let finishing = welcome.host.finishingCancellation.value
            #expect(finishing?.wasCancelled == false)
        }
    }

    @Test(
        "A quit as bae finds the libraries leaves the restore that core then finishes"
    )
    func aQuitAsBaeFindsTheLibrariesLeavesTheRestoreThatFollows() async throws {
        try await Self.withARestoreToFinish(beside: []) { welcome in
            welcome.host.line.hold(call: "startApp")
            welcome.app.delegate.screen = .loading(.findingLibraries)
            welcome.app.delegate.loadInitialState()
            try await welcome.settleLoading {
                welcome.calls("startApp").count == 1
            }
            let application = FakeApplicationTermination()
            #expect(
                welcome.app.delegate.answerQuit(of: application)
                    == .terminateNow
            )
            #expect(welcome.calls("finishRestore").isEmpty)
            welcome.host.line.release(call: "startApp")
            try await welcome.settle {
                welcome.calls("finishRestore").count == 1
            }
            let finishing = welcome.host.finishingCancellation.value
            #expect(finishing?.wasCancelled == false)
        }
    }

    @Test(
        "A quit as a library opens leaves the restore that core then finishes"
    )
    func aQuitAsALibraryOpensLeavesTheRestoreThatFollows() async throws {
        try await Self.withARestoreToFinish(beside: []) { welcome in
            welcome.host.line.hold(call: "openLibrary")
            welcome.app.delegate.screen = .loading(.findingLibraries)
            welcome.app.delegate.loadInitialState()
            try await welcome.settleLoading {
                welcome.calls("openLibrary").count == 1
            }
            let application = FakeApplicationTermination()
            #expect(
                welcome.app.delegate.answerQuit(of: application)
                    == .terminateNow
            )
            welcome.host.line.release(call: "openLibrary")
            try await welcome.settle {
                welcome.calls("finishRestore").count == 1
            }
            let finishing = welcome.host.finishingCancellation.value
            #expect(finishing?.wasCancelled == false)
        }
    }

    @Test("A quit during a switch leaves the restore that core finishes")
    func aQuitDuringASwitchLeavesTheRestoreItFinishes() async throws {
        try await Self.withARestoreToFinish(beside: [Self.home]) { welcome in
            try await Self.switchToTheRestore(welcome)
            let application = FakeApplicationTermination()
            #expect(
                welcome.app.delegate.answerQuit(of: application)
                    == .terminateLater
            )
            try await welcome.settle { application.replies == [true] }
            let finishing = welcome.host.finishingCancellation.value
            #expect(finishing?.wasCancelled == false)
        }
    }

    @Test("A quit whose close fails gives up the restore that it left")
    func aQuitWhoseCloseFailsGivesUpTheRestoreItLeft() async throws {
        try await Self.withARestoreToFinish(beside: [Self.home]) { welcome in
            try await Self.switchToTheRestore(welcome) { open in
                open.closeError.change {
                    $0 = .Diagnostic(
                        category: .internal,
                        detail: "The fixture could not close"
                    )
                }
            }
            let application = FakeApplicationTermination()
            try await welcome.withKeyFocus {
                #expect(
                    welcome.app.delegate.answerQuit(of: application)
                        == .terminateLater
                )
                try await welcome.settle {
                    try application.replies == [false]
                        && welcome.control("OK") != nil
                }
                try welcome.press("OK")
                try await welcome.settle {
                    welcome.window.attachedSheet == nil
                }
            }
            let finishing = welcome.host.finishingCancellation.value
            #expect(finishing?.wasCancelled == true)
        }
    }

    @Test("A quit does not wait for the sign-in of a reset")
    func aQuitDoesNotWaitForTheSignInOfAReset() async throws {
        let resetting = BridgeLibrary.fake(
            id: "library-2",
            name: "Vinyl",
            state: .resetUnfinished(
                from: .cloud,
                line: bridgeResetWords(from: .cloud).unfinished
            )
        )
        func holdTheFinishing(_ host: WelcomeHost) {
            host.line.hold(call: "finishResetSignedIn")
        }
        try await baeWelcomeTestSupport.WelcomeWindow.with(
            libraries: [Self.home, resetting],
            prepare: holdTheFinishing
        ) { welcome in
            welcome.app.delegate.openLocalLibrary(id: Self.home.id)
            try await welcome.settle { welcome.app.libraryIsOpen }
            welcome.app.delegate.signInAndFinishReset(
                libraryId: resetting.id,
                from: .cloud
            )
            try await welcome.settleLoading {
                welcome.calls("finishResetSignedIn").count == 1
            }
            let application = FakeApplicationTermination()
            #expect(
                welcome.app.delegate.answerQuit(of: application)
                    == .terminateLater
            )
            try await welcome.settleLoading {
                application.replies == [true]
            }
            #expect(welcome.calls("closeLibrary") == [""])
        }
    }

    private static let home = BridgeLibrary.fake(
        id: "library-1",
        name: "Home library"
    )

    /// Opens the home library, which `prepare` readies, then library-2, until
    /// core finishes its restore.
    private static func switchToTheRestore(
        _ welcome: baeWelcomeTestSupport.WelcomeWindow,
        prepare: (FakeAppHandle) -> Void = { _ in }
    ) async throws {
        welcome.app.delegate.openLocalLibrary(id: home.id)
        try await welcome.settle { welcome.app.libraryIsOpen }
        prepare(try #require(welcome.host.openedHandle.value))
        welcome.app.delegate.openLocalLibrary(id: "library-2")
        try await welcome.settle {
            welcome.calls("finishRestore").count == 1
        }
    }

    /// The welcome of a Mac with `others` and library-2, whose restore core
    /// finishes once bae opens it, which runs until the test ends. No test
    /// here has a work budget: the finishing shows with no input.
    private static func withARestoreToFinish(
        beside others: [BridgeLibrary],
        _ body: (baeWelcomeTestSupport.WelcomeWindow) async throws -> Void
    ) async throws {
        let restoring = BridgeLibrary.fake(
            id: "library-2",
            name: "Vinyl",
            state: .restoreUnfinished(
                lineKey: "core.error.replacement_unfinished.restore"
            )
        )
        try await baeWelcomeTestSupport.WelcomeWindow.with(
            libraries: others + [restoring],
            prepare: { $0.line.hold(call: "finishRestore") },
            body
        )
    }
}

@MainActor
private final class FakeApplicationTermination: ApplicationTermination {
    private(set) var replies: [Bool] = []

    func reply(toApplicationShouldTerminate shouldTerminate: Bool) {
        replies.append(shouldTerminate)
    }
}
