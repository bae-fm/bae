import BaeKit
import FakeCore
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWelcomeTestSupport

/// Spec, §9.1: what the Mac shows for each thing core finds as the app starts.
@MainActor
@Suite("Starting the app", .serialized)
struct AppStartTests {
    private typealias Welcome = baeWelcomeTestSupport.WelcomeWindow

    /// What core finds on this Mac, and what the window shows for it.
    struct Start: Sendable, CustomTestStringConvertible {
        let testDescription: String
        var state: BridgeLibraryState?
        var prepare: @Sendable (WelcomeHost) -> Void = { _ in }
        /// Words of the screen; nil when the library opens.
        var shows: String?
    }

    nonisolated private static let library = "library-1"
    nonisolated private static let refused = BridgeError.Diagnostic(
        category: .network,
        detail: "The storage did not answer"
    )
    nonisolated private static let signedOut = BridgeError.Diagnostic(
        category: .signedOut(provider: .dropbox),
        detail: "Dropbox refused the saved sign-in"
    )
    nonisolated private static let openable = BridgeLibraryState.openable(
        storage: nil
    )
    nonisolated private static let stoppedReset =
        BridgeLibraryState.resetUnfinished(
            from: .cloud,
            line: bridgeResetWords(from: .cloud).unfinished
        )
    nonisolated private static let stoppedRestore =
        BridgeLibraryState.restoreUnfinished(
            lineKey: "core.error.replacement_unfinished.restore"
        )

    nonisolated private static func removal(filesRemain: Bool)
        -> BridgeUnfinishedRemoval
    {
        BridgeUnfinishedRemoval(
            error: refused,
            filesRemain: filesRemain,
            canRetry: filesRemain
        )
    }

    /// Leaves on `host` a removal that stopped before its library was deleted.
    nonisolated private static func leaveStoppedRemoval(_ host: WelcomeHost) {
        host.removals.left.change { $0 = removal(filesRemain: false) }
    }

    nonisolated private static let starts = [
        Start(testDescription: "a library that opens", state: openable),
        Start(
            testDescription: "a reset to finish",
            state: stoppedReset,
            prepare: { $0.succeedReset(of: library) }
        ),
        Start(
            testDescription: "a restore to finish",
            state: stoppedRestore,
            prepare: { $0.succeedReset(of: library) }
        ),
        Start(
            testDescription: "no library",
            shows: "Create new library…"
        ),
        Start(
            testDescription: "libraries that can't be read",
            prepare: { $0.listLibrariesFailure.change { $0 = refused } },
            shows: "Retry"
        ),
        Start(
            testDescription: "a library that can't be read",
            state: .unreadable(error: refused),
            shows: "Your libraries"
        ),
        Start(
            testDescription: "a removal with files left",
            state: openable,
            prepare: {
                $0.removals.left.change { $0 = removal(filesRemain: true) }
            },
            shows: "Could not remove the library"
        ),
        Start(
            testDescription: "a removal that stopped first, with no library",
            prepare: leaveStoppedRemoval,
            shows: "Could not remove the library"
        ),
        Start(
            testDescription: "a locked keychain",
            state: openable,
            prepare: {
                $0.openError.change {
                    $0 = .KeychainLocked(
                        error: .Diagnostic(
                            category: .keyringLocked,
                            detail: "locked"
                        )
                    )
                }
            },
            shows: "Library locked"
        ),
        Start(
            testDescription: "a reset whose sign-in was refused",
            state: stoppedReset,
            prepare: { $0.bootstrapError.change { $0 = signedOut } },
            shows: "Sign in again…"
        ),
        Start(
            testDescription: "a reset whose finishing failed",
            state: stoppedReset,
            prepare: { $0.bootstrapError.change { $0 = refused } },
            shows: "Finish reset from cloud?"
        ),
        Start(
            testDescription: "a restore whose finishing failed",
            state: stoppedRestore,
            prepare: { $0.bootstrapError.change { $0 = refused } },
            shows: "Finish restoring this library"
        ),
        Start(
            testDescription: "a restore whose finishing was cancelled",
            state: stoppedRestore,
            prepare: { $0.bootstrapError.change { $0 = .Cancelled } },
            shows: "Finish restoring this library"
        ),
        Start(
            testDescription: "a damaged copy",
            state: openable,
            prepare: {
                $0.openError.change {
                    $0 = .ResetOffered(
                        from: .cloud,
                        error: .Diagnostic(
                            category: .databaseDamaged,
                            detail: "damaged"
                        )
                    )
                }
            },
            shows: "Reset from cloud…"
        ),
        Start(
            testDescription: "an open that failed",
            state: openable,
            prepare: {
                $0.openError.change { $0 = .Failed(error: refused) }
            },
            shows: "Could not open"
        ),
    ]

    @Test("the window shows what core found", arguments: starts)
    func showsWhatCoreFound(start: Start) async throws {
        try await Welcome.with(
            libraries: start.state.map {
                [.fake(id: Self.library, name: "Home library", state: $0)]
            } ?? [],
            prepare: start.prepare
        ) { welcome in
            // No work budget: the app starts with no input.
            welcome.app.delegate.screen = .loading(.findingLibraries)
            welcome.app.delegate.loadInitialState()
            try await welcome.settle {
                guard let shows = start.shows else {
                    return welcome.app.libraryIsOpen
                }
                return try welcome.words().contains(shows)
            }
            #expect(welcome.app.libraryIsOpen == (start.shows == nil))
        }
    }

    @Test("a removal that stopped first is told of over the library that opens")
    func tellsOfTheStoppedRemovalOverTheLibrary() async throws {
        try await Welcome.with(
            libraries: [.fake(id: Self.library, name: "Home library")],
            prepare: Self.leaveStoppedRemoval
        ) { welcome in
            // No work budget: the app starts with no input.
            welcome.app.delegate.screen = .loading(.findingLibraries)
            try await welcome.withKeyFocus {
                welcome.app.delegate.loadInitialState()
                try await welcome.settle { welcome.window.attachedSheet != nil }
                #expect(welcome.app.libraryIsOpen)
                try welcome.press("OK")
                try await welcome.settle { welcome.window.attachedSheet == nil }
            }
        }
    }

    @Test(
        "a removal that stopped first is told of when the person opens another library"
    )
    func tellsOfTheStoppedRemovalWhenAnotherLibraryOpens() async throws {
        func prepare(_ host: WelcomeHost) {
            Self.leaveStoppedRemoval(host)
            host.line.hold(call: "openLibrary")
        }
        try await Welcome.with(
            libraries: [
                .fake(id: Self.library, name: "Home library"),
                .fake(id: "library-2", name: "Vinyl"),
            ],
            prepare: prepare
        ) { welcome in
            // No work budget: the app starts with no input.
            welcome.app.delegate.screen = .loading(.findingLibraries)
            try await welcome.withKeyFocus {
                welcome.app.delegate.loadInitialState()
                try await welcome.settleLoading {
                    welcome.calls("openLibrary").count == 1
                }
                welcome.app.delegate.openLocalLibrary(id: "library-2")
                welcome.host.line.release(call: "openLibrary")
                try await welcome.settle { welcome.window.attachedSheet != nil }
                #expect(welcome.app.libraryIsOpen)
                try welcome.press("OK")
                try await welcome.settle { welcome.window.attachedSheet == nil }
            }
        }
    }

    @Test("opening another library cancels the restore that core finishes")
    func openingAnotherLibraryCancelsTheRestoreThatRuns() async throws {
        func prepare(_ host: WelcomeHost) {
            host.succeedReset(of: Self.library)
            host.line.hold(call: "finishRestore")
        }
        try await Welcome.with(
            libraries: [
                .fake(
                    id: Self.library,
                    name: "Home library",
                    state: Self.stoppedRestore
                ),
                .fake(id: "library-2", name: "Vinyl"),
            ],
            prepare: prepare
        ) { welcome in
            // No work budget: the app starts with no input.
            welcome.app.delegate.screen = .loading(.findingLibraries)
            welcome.app.delegate.loadInitialState()
            try await welcome.settle {
                welcome.calls("finishRestore").count == 1
            }
            welcome.app.delegate.openLocalLibrary(id: "library-2")
            let finishing = welcome.host.finishingCancellation.value
            #expect(finishing?.wasCancelled == true)
            try await welcome.settle { welcome.app.libraryIsOpen }
        }
    }
}
