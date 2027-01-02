import BaeKit
import FakeCore
import XCTest

@testable import IosApp
@testable import baeAppTestSupport

/// What the iPhone shows for each thing core finds as the app starts.
///
/// Spec, §9.1.
final class AppStartTests: HostedTestCase {
    private static let libraryId = "library-1"
    private static let refused = BridgeError.Diagnostic(
        category: .network,
        detail: "The storage did not answer"
    )
    private static let networkLine = "Could not connect. Check your network connection."
    private static let openable = BridgeLibraryState.openable(storage: nil)
    private static let stoppedReset = BridgeLibraryState.resetUnfinished(
        from: .cloud,
        line: bridgeResetWords(from: .cloud).unfinished
    )
    private static let stoppedRestore = BridgeLibraryState.restoreUnfinished(
        lineKey: "core.error.replacement_unfinished.restore"
    )

    private static func removal(filesRemain: Bool) -> BridgeUnfinishedRemoval {
        BridgeUnfinishedRemoval(
            error: refused,
            filesRemain: filesRemain,
            canRetry: filesRemain
        )
    }

    /// Starts the app on an iPhone whose library stands as `state` says, or
    /// that has none, and gives its session once the app shows `expected`.
    /// The screen's Details then show `reason`.
    @MainActor
    @discardableResult
    private func start(
        _ state: BridgeLibraryState?,
        prepare: (FakeBridgeHost) -> Void = { _ in },
        shows expected: HostedQuery...,
        because reason: String? = nil
    ) async throws -> FakeSession {
        let libraries = state.map {
            [BridgeLibrary.fake(id: Self.libraryId, name: "Household", state: $0)]
        }
        let session = FakeSession(libraries: libraries ?? []) { _ in [] }
        prepare(session.host)
        let screen = try await HostedScreen.fakeSession(session, for: self)
        try await screen.untilSettled("the app to show \(expected)") {
            expected.allSatisfy { screen.find($0) != nil }
        }
        guard let reason else { return session }
        try await screen.activate(screen.element(.button("Details")))
        try await screen.untilSettled("the Details to show \(reason)") {
            screen.find(.any(containing: reason)) != nil
        }
        return session
    }

    /// Makes the finishing of a reset or a restore put the library in place.
    private func finish(_ host: FakeBridgeHost) {
        let opened = FakeOpenedLibrary(id: Self.libraryId, line: host.line)
        host.bootstrapResult.change {
            $0 = .prepared(prepared: BridgePreparedLibrary(library: opened, warning: nil))
        }
    }

    @MainActor
    func testALibraryOpens() async throws {
        let session = try await start(Self.openable, shows: .text("No albums yet"))
        XCTAssertNotNil(session.holder.displayedLibrary)
    }

    @MainActor
    func testAStoppedResetFinishesAndTheLibraryOpens() async throws {
        let session = try await start(
            Self.stoppedReset,
            prepare: finish,
            shows: .text("No albums yet")
        )
        XCTAssertTrue(
            session.line.calls.all.contains(RecordedCall("finishReset", Self.libraryId))
        )
    }

    @MainActor
    func testAStoppedRestoreFinishesAndTheLibraryOpens() async throws {
        let session = try await start(
            Self.stoppedRestore,
            prepare: finish,
            shows: .text("No albums yet")
        )
        XCTAssertTrue(
            session.line.calls.all.contains(RecordedCall("finishRestore", Self.libraryId))
        )
    }

    @MainActor
    func testWithNoLibraryTheWelcomeShows() async throws {
        try await start(nil, shows: .button("Enter code"))
    }

    @MainActor
    func testLibrariesThatCannotBeReadOfferRetry() async throws {
        try await start(
            nil,
            prepare: { $0.listLibrariesFailure.change { $0 = Self.refused } },
            shows: .text("Could not list the libraries on this device"),
            .button("Retry"),
            because: "The storage did not answer"
        )
    }

    @MainActor
    func testALibraryThatCannotBeReadSaysWhy() async throws {
        let unreadable = BridgeError.Diagnostic(
            category: .database,
            detail: "The settings are no text"
        )
        let session = try await start(
            .unreadable(error: unreadable),
            shows: .text("The library did not open"),
            because: "The settings are no text"
        )
        XCTAssertFalse(session.line.calls.all.contains { $0.name == "openLibrary" })
    }

    @MainActor
    func testARemovalWithFilesLeftOpensNoLibrary() async throws {
        let session = try await start(
            Self.openable,
            prepare: { $0.removals.left.change { $0 = Self.removal(filesRemain: true) } },
            shows: .text("Could not remove the library")
        )
        XCTAssertFalse(session.line.calls.all.contains { $0.name == "openLibrary" })
    }

    @MainActor
    func testARemovalThatStoppedFirstIsToldOverTheLibraryThatOpens() async throws {
        let session = try await start(
            Self.openable,
            prepare: { $0.removals.left.change { $0 = Self.removal(filesRemain: false) } },
            shows: .text(Self.networkLine)
        )
        XCTAssertNotNil(session.holder.displayedLibrary)
    }

    @MainActor
    func testALockedKeychainOffersRetry() async throws {
        let locked = BridgeError.Diagnostic(
            category: .keyringLocked,
            detail: "The keychain refused the read"
        )
        try await start(
            Self.openable,
            prepare: { $0.openError.change { $0 = .KeychainLocked(error: locked) } },
            shows: .text("The library did not open"),
            .button("Retry"),
            because: "keychain is locked"
        )
    }

    @MainActor
    func testAResetWhoseSignInWasRefusedOffersToSignInAgain() async throws {
        let signedOut = BridgeError.Diagnostic(
            category: .signedOut(provider: .dropbox),
            detail: "Dropbox refused the saved sign-in"
        )
        try await start(
            Self.stoppedReset,
            prepare: { $0.bootstrapError.change { $0 = signedOut } },
            shows: .button("Sign in again…")
        )
    }

    @MainActor
    func testAResetWhoseFinishingFailedOffersToFinishIt() async throws {
        try await start(
            Self.stoppedReset,
            prepare: { $0.bootstrapError.change { $0 = Self.refused } },
            shows: .button("Finish reset from cloud")
        )
    }

    @MainActor
    func testARestoreWhoseFinishingFailedAsksForTheCode() async throws {
        try await start(
            Self.stoppedRestore,
            prepare: { $0.bootstrapError.change { $0 = Self.refused } },
            shows: .field("Restore code"),
            .any(containing: Self.networkLine)
        )
    }

    @MainActor
    func testARestoreWhoseFinishingWasCancelledAsksForTheCodeWithNoFailure() async throws {
        let session = FakeSession(
            libraries: [.fake(id: Self.libraryId, name: "Household", state: Self.stoppedRestore)]
        ) { _ in [] }
        session.host.bootstrapError.change { $0 = .Cancelled }
        let screen = try await HostedScreen.fakeSession(session, for: self)
        try await screen.untilSettled("the app to ask for the code") {
            screen.find(.field("Restore code")) != nil
        }
        XCTAssertEqual(
            screen.elements.map(\.label),
            [
                "Back",
                "Finish restoring this library",
                "Restoring this library on this device did not finish.",
                "Restore code",
                "Restore",
            ]
        )
    }

    @MainActor
    func testADamagedCopyOffersAReset() async throws {
        let damaged = BridgeError.Diagnostic(category: .databaseDamaged, detail: "damaged")
        try await start(
            Self.openable,
            prepare: {
                $0.openError.change { $0 = .ResetOffered(from: .cloud, error: damaged) }
            },
            shows: .button("Reset from cloud…")
        )
    }

    @MainActor
    func testAnOpenThatFailedOffersRetry() async throws {
        try await start(
            Self.openable,
            prepare: { $0.openError.change { $0 = .Failed(error: Self.refused) } },
            shows: .text("The library did not open"),
            .button("Retry"),
            because: "The storage did not answer"
        )
    }
}
