import BaeKit
import BaeKitServices
import FakeCore
import XCTest

@testable import IosApp
@testable import baeAppTestSupport

/// What the welcome over a library that a computer keeps says when the person
/// restores over this iPhone's copy, removes the library and deletes its saved
/// code.
///
/// Spec, §6.5.
extension WelcomeKeptLibraryTests {
    private typealias Fixture = WelcomeFlowFixture

    private static let computer = "Study Mac"

    /// The app after the Sync page asked to restore a library recorded at
    /// `location` over this iPhone's copy.
    private func offeredRestore(
        of location: BridgeStorageLocation
    ) async throws -> HostedScreen {
        let library = BridgeLibrary.fake(id: "library-1", name: "Household", isActive: true)
        let session = FakeSession(libraries: [library]) { _ in [.twelveDiscs] }
        let screen = try await HostedScreen.fakeSession(
            session,
            showing: "Twelve Discs, Wilder Fenn",
            for: self
        )
        let handle = try XCTUnwrap(session.host.openedHandle.value)
        handle.fakeSettings.deliverRecordedStorage(
            BridgeRecordedStorage(location: location, access: nil)
        )
        try await screen.untilSettled()
        session.holder.restoreOver(library.id)
        _ = try await screen.element(.any(containing: "Restore this library"))
        return screen
    }

    func testRestoringOverThisCopyNamesTheComputerThatKeepsTheLibrary() async throws {
        let screen = try await offeredRestore(of: .ownComputer(computer: Self.computer))
        _ = try await screen.element(
            .any(containing: "loads the library from \(Self.computer) again")
        )
    }

    func testRestoringOverACopyOfACloudLibraryNamesTheCloud() async throws {
        let screen = try await offeredRestore(of: .fakeS3)
        _ = try await screen.element(.any(containing: "loads the library from the cloud again"))
    }

    /// The question before the library that the computer keeps goes from this
    /// iPhone, where the count before it answered `before`.
    private func askToRemove(_ before: BridgeBeforeRemoval) async throws -> HostedScreen {
        let host = Fixture.host(
            libraries: [
                .fake(
                    id: "welcome-library",
                    name: "Practice",
                    state: .openable(storage: .ownComputer(computer: Self.computer))
                )
            ]
        )
        host.removals.before.change { $0 = before }
        let screen = try await HostedScreen.welcome(over: host, for: self)
        try await screen.untilSettled("the library to show") {
            screen.find(.button(starting: "Practice")) != nil
        }
        try await screen.tap(.button("Options for Practice"))
        try await screen.settledTap(.button("Remove…"))
        return screen
    }

    func testRemoveSaysThatTheComputerKeepsTheLibrary() async throws {
        let screen = try await askToRemove(
            BridgeBeforeRemoval(holdsUnsent: false, computerAway: nil)
        )
        _ = try await screen.element(
            .any(
                containing:
                    "The library will remain on \(Self.computer) and on your other devices."
            )
        )
    }

    /// Remove's question while the computer does not answer, which says what
    /// would be lost when this iPhone `holdsUnsent` changes.
    private func checkRemoveWithoutAnAnswer(holdsUnsent: Bool) async throws {
        let screen = try await askToRemove(
            BridgeBeforeRemoval(holdsUnsent: holdsUnsent, computerAway: Self.computer)
        )
        _ = try await screen.element(.any(containing: "\(Self.computer) does not answer."))
        XCTAssertEqual(screen.find(.any(containing: "will be lost")) != nil, holdsUnsent)
        XCTAssertEqual(screen.find(.button("Remove"))?.isEnabled, true)
    }

    func testRemoveSaysThatTheComputerDoesNotAnswer() async throws {
        try await checkRemoveWithoutAnAnswer(holdsUnsent: false)
    }

    func testRemoveWithUnsentChangesSaysThatTheComputerDoesNotAnswer() async throws {
        try await checkRemoveWithoutAnAnswer(holdsUnsent: true)
    }

    /// The question before the saved code of a library at `location` goes.
    private func checkDeletingASavedCode(at location: BridgeStorageLocation?) async throws {
        let host = Fixture.host(
            savedCodes: [
                .readable(
                    code: PreviewSavedRestoreCode(
                        BridgeSavedRestoreCodeInfo(
                            name: "Studio",
                            libraryId: "library-9",
                            location: location,
                            oauthAccess: nil,
                            s3Key: .unused
                        )
                    )
                )
            ]
        )
        let screen = try await HostedScreen.welcome(over: host, for: self)
        try await screen.untilSettled("the saved code to show") {
            screen.find(.button(starting: "Studio")) != nil
        }
        try await screen.tap(.button("Options for Studio"))
        try await screen.settledTap(.button("Delete…"))
        _ = try await screen.element(
            .any(containing: "on this iPhone or on the computer that keeps the library.")
        )
    }

    func testDeletingASavedCodeNamesTheComputerThatKeepsTheLibrary() async throws {
        try await checkDeletingASavedCode(at: .ownComputer(computer: Self.computer))
    }

    /// A code from before the computer first served the library names no place.
    func testDeletingASavedCodeWithNoPlaceNamesTheComputer() async throws {
        try await checkDeletingASavedCode(at: nil)
    }
}
