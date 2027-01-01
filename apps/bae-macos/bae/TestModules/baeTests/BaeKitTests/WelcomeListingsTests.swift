import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import baeTestSupport

/// What the welcome reads and removes through the bridge, in order.
private actor WelcomeBridge {
    private(set) var calls: [String] = []

    func listLibraries() -> BridgeLibraryListing {
        calls.append("list libraries")
        return .stub([])
    }

    func savedRestoreCodes() -> BridgeSavedRestoreListing {
        calls.append("list saved codes")
        return .preview([])
    }

    func remove(_ libraryId: String) -> BridgeLibraryRemoval {
        calls.append("remove \(libraryId)")
        return .removed
    }
}

private enum WelcomeTestError: Error {
    case notUsed
}

@MainActor
@Suite("WelcomeListings")
struct WelcomeListingsTests {
    private let host = FakeBridgeHost()

    private let bridge = WelcomeBridge()

    private var setup: LibrarySetup {
        let bridge = bridge
        return LibrarySetup(
            listLibraries: { await bridge.listLibraries() },
            libraryStanding: { _ in throw WelcomeTestError.notUsed },
            createLibrary: { _, _ in throw WelcomeTestError.notUsed },
            savedRestoreCodes: { await bridge.savedRestoreCodes() },
            forgetSavedRestoreCode: { _ in throw WelcomeTestError.notUsed },
            unfinishedSetup: { _ in nil },
            unfinishedJoinFor: { _ in nil },
            discardUnfinishedInstallation: { _ in
                throw WelcomeTestError.notUsed
            },
            makeBootstrap: {
                preconditionFailure("the welcome's lists start no restore")
            },
            makeLocalNetwork: { LocalNetworkAccess(refused: false) },
            makeSetupSteps: {
                preconditionFailure("the welcome's lists start no setup call")
            },
            bugReporter: .recording()
        )
    }

    private var removals: LibraryRemovals {
        let bridge = bridge
        let host = host
        return LibraryRemovals(
            makeOpenProgress: { host.openProgress() },
            makeRemovalSteps: { host.closingSteps() },
            makeFinishingSteps: { host.setupSteps() },
            beforeRemoval: { _, _ in throw WelcomeTestError.notUsed },
            removeClosed: { libraryId, _, _ in await bridge.remove(libraryId) },
            removeUnopenable: { _, _ in throw WelcomeTestError.notUsed },
            finishDeletion: { _, _ in throw WelcomeTestError.notUsed },
            findUnfinished: { nil },
            finishUnfinished: { _ in .removed }
        )
    }

    /// A library removed from this Mac keeps its restore code saved, and core
    /// lists the code only for libraries not on this Mac, so the saved codes
    /// are read again with the libraries.
    @Test("removing a library reads both lists again")
    func removalReadsBothListsAgain() async {
        let library = BridgeLibrary(
            id: "library-1",
            name: "Library",
            path: "/libraries/library-1",
            state: .openable(storage: nil),
            isActive: false,
            offersOpen: true
        )
        let listings = WelcomeListings()
        await listings.load(from: setup)
        let loaded = await bridge.calls
        #expect(Set(loaded) == ["list libraries", "list saved codes"])

        await listings.remove(
            closedLibrary: library,
            losing: .counted(holdsUnsent: false),
            with: removals,
            from: setup,
            ended: {}
        )

        let calls = await bridge.calls
        #expect(calls.count == 5)
        #expect(calls[2] == "remove library-1")
        #expect(
            Set(calls[3...]) == ["list libraries", "list saved codes"]
        )
        #expect(listings.localLibraries.value?.hasLibraries == false)
        #expect(listings.savedCodes.list.value?.hasEntries == false)
    }
}
