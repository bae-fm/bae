import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWelcomeTestSupport
@testable import baeWorkBudgets

extension WelcomeInteractionTests {
    private static let removalNotice = "Could not remove the library"

    /// What the last removal left unfinished, with files still on this Mac.
    private static func filesLeft(
        _ category: BridgeErrorCategory,
        canRetry: Bool
    ) -> BridgeUnfinishedRemoval {
        BridgeUnfinishedRemoval(
            error: .Diagnostic(category: category, detail: "The files remain"),
            filesRemain: true,
            canRetry: canRetry
        )
    }

    @Test("Retry on a removal that left files deletes them")
    func aRemovalThatLeftFilesOffersRetry() async throws {
        try await Self.launched(leaving: .network, canRetry: true) { welcome in
            try await welcome.settle {
                try welcome.control("Retry") != nil
            }
            try await welcome.withKeyFocus {
                let call = "finishRemovals"
                let line = welcome.host.line
                line.hold(call: call)
                try await welcome.count(.welcomeRecovery(.finishLeftFiles)) {
                    try welcome.press("Retry")
                    try await welcome.held(call)
                    try await welcome.settle()
                    welcome.host.removals.showFinishingStep(
                        BridgeSetupProgress(
                            step: .finishingRemovals,
                            key: "core.library.setup_step.finishing_removals",
                            done: 0,
                            total: 0,
                            fraction: nil
                        )
                    )
                    try await welcome.settle {
                        try welcome.shows("Finishing earlier removals…")
                    }
                    #expect(try welcome.shows(Self.removalNotice))
                    #expect(try welcome.control("Retry")?.enabled == false)
                    try #require(line.handOnHeld(call: call))
                } until: {
                    try !welcome.shows(Self.removalNotice)
                }
            }
            #expect(try !welcome.shows("Finishing earlier removals…"))
            #expect(welcome.calls("finishRemovals").count == 1)
        }
    }

    @Test("Retry is off while another library's removal runs")
    func retryIsOffWhileALibraryIsRemoved() async throws {
        try await WelcomeWindow.with(
            libraries: [Self.unreadableLibrary],
            prepare: { host in
                host.removals.left.change {
                    $0 = Self.filesLeft(.network, canRetry: true)
                }
            },
            launch: { $0.loadInitialState() },
            { welcome in
                try await welcome.settle {
                    try welcome.control("Retry")?.enabled == true
                }
                try await welcome.withKeyFocus {
                    try await welcome.askToRemove()
                    let call = "removeUnopenableLibrary"
                    welcome.host.line.hold(call: call)
                    try welcome.press("Remove")
                    try await welcome.held(call)
                    try await welcome.settle {
                        try welcome.control("Retry")?.enabled == false
                    }
                    welcome.host.line.release(call: call)
                    try await welcome.settle {
                        try welcome.libraryRow(Self.unreadableLibrary.title)
                            == nil
                    }
                }
            }
        )
    }

    @Test("Finish removing drops another library's count and its question")
    func finishingARemovalDropsAnotherLibrarysCount() async throws {
        let stopped = Self.stoppedRemoval
        try await WelcomeWindow.with(libraries: [Self.library, stopped]) {
            welcome in
            try await welcome.withKeyFocus {
                let line = welcome.host.line
                line.hold(call: "unsentBeforeRemoval")
                line.hold(call: "finishDeletion")
                try await welcome.openLibraryMenu()
                try OpenMenu.press("Delete…")
                try await welcome.held("unsentBeforeRemoval")
                try await welcome.settle()
                // The counting row has no menu, so this is the stopped one's.
                try await welcome.openLibraryMenu()
                try OpenMenu.press("Finish removing")
                try await welcome.held("finishDeletion")
                line.release(call: "unsentBeforeRemoval")
                try await welcome.settle()
                #expect(welcome.window.attachedSheet == nil)
                line.release(call: "finishDeletion")
                try await welcome.settle {
                    try welcome.libraryRow(stopped.title) == nil
                }
                #expect(welcome.window.attachedSheet == nil)
                #expect(try welcome.libraryRow(Self.library.title) != nil)
            }
            #expect(welcome.calls("removeLibrary").isEmpty)
        }
    }

    @Test("Discard drops a library's count and its question")
    func discardingAnInstallationDropsALibrarysCount() async throws {
        try await WelcomeWindow.with(
            libraries: [Self.library],
            prepare: { host in
                host.unfinished.unreadableInstallation.change {
                    $0 = "damaged-library"
                }
            },
            { welcome in
                try await welcome.withKeyFocus {
                    let line = welcome.host.line
                    line.hold(call: "unsentBeforeRemoval")
                    try await welcome.openLibraryMenu()
                    try OpenMenu.press("Delete…")
                    try await welcome.held("unsentBeforeRemoval")
                    try await welcome.settle()
                    try welcome.press("Discard…")
                    try await welcome.settle {
                        welcome.window.attachedSheet != nil
                    }
                    line.release(call: "unsentBeforeRemoval")
                    try await welcome.settle()
                    try welcome.press("Cancel")
                    try await welcome.settle {
                        welcome.window.attachedSheet == nil
                    }
                }
                #expect(welcome.calls("removeLibrary").isEmpty)
            }
        )
    }

    @Test("A removal that failed is said before the lists are read again")
    func aFailedRemovalIsSaidBeforeTheListsAreReadAgain() async throws {
        try await WelcomeWindow.with(libraries: [Self.library]) { welcome in
            welcome.host.removalError.change {
                $0 = .Diagnostic(
                    category: .network,
                    detail: "The storage did not answer"
                )
            }
            try await welcome.withKeyFocus {
                let line = welcome.host.line
                try await welcome.askToRemove("Delete…")
                line.hold(call: "listLibraries")
                try welcome.press("Delete")
                try await welcome.held("listLibraries")
                try await welcome.settle {
                    try welcome.control("Retry") != nil
                }
                try welcome.press("Cancel")
                try await welcome.settle {
                    welcome.window.attachedSheet == nil
                }
                line.release(call: "listLibraries")
                try await welcome.settle()
                #expect(welcome.window.attachedSheet == nil)
            }
        }
    }

    private static var stoppedRemoval: BridgeLibrary {
        .fake(
            id: "stopped-library",
            name: "Stopped library",
            state: .deletionUnfinished(
                lineKey: "core.error.deletion_unfinished"
            ),
            offersOpen: false
        )
    }

    @Test("A removal that another try can't finish offers no Retry")
    func aRemovalThatCannotBeRetriedOffersNoRetry() async throws {
        try await Self.launched(leaving: .databaseDamaged, canRetry: false) {
            welcome in
            try await welcome.settle {
                try welcome.shows(Self.removalNotice)
            }
            #expect(try welcome.control("Retry") == nil)
        }
    }

    /// Runs `body` over the welcome of a Mac whose last removal left files on
    /// it, once the app has launched and read that removal.
    private static func launched(
        leaving category: BridgeErrorCategory,
        canRetry: Bool,
        _ body: (baeWelcomeTestSupport.WelcomeWindow) async throws -> Void
    ) async throws {
        try await WelcomeWindow.with(
            prepare: { host in
                host.removals.left.change {
                    $0 = filesLeft(category, canRetry: canRetry)
                }
            },
            launch: { $0.loadInitialState() },
            body
        )
    }
}
