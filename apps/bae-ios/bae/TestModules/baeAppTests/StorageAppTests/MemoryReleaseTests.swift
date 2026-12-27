import BaeKit
import FakeCore
import UIKit
import XCTest

@testable import IosApp
@testable import IosServices
@testable import ShotsHarness
@testable import baeAppTestSupport

/// The open library gives back the memory its store keeps cached on a
/// low-memory warning and as bae goes to the background, and no release
/// reaches a library that closed.
///
/// Spec, §9.1, on the memory a phone gives back.
final class MemoryReleaseTests: HostedTestCase {
    private static let libraryId = "library-1"
    private static let album = "Twelve Discs, Wilder Fenn"
    private static let household = BridgeLibrary.fake(
        id: libraryId,
        name: "Household",
        isActive: true
    )

    /// The app with Household open.
    @MainActor
    private func openedInSession() async throws -> (HostedScreen, FakeSession) {
        let session = FakeSession(libraries: [Self.household]) { _ in [.twelveDiscs] }
        let screen = try await HostedScreen.fakeSession(
            session,
            showing: Self.album,
            for: self
        )
        return (screen, session)
    }

    /// Tell the session of `notification`, as UIKit does.
    @MainActor
    private func post(_ notification: Notification.Name, to session: FakeSession) {
        session.notifications.post(name: notification, object: UIApplication.shared)
    }

    /// The releases that reached the library's handle.
    @MainActor
    private func releases(_ session: FakeSession) -> Int {
        session.line.calls.all.count { $0.name == "releaseMemory" }
    }

    @MainActor
    func testAMemoryWarningReleasesTheLibrarysMemory() async throws {
        let (screen, session) = try await openedInSession()
        post(UIApplication.didReceiveMemoryWarningNotification, to: session)
        try await screen.untilSettled("the release to reach core") {
            releases(session) == 1
        }
        XCTAssertEqual(session.reporter.operations, [])
    }

    @MainActor
    func testGoingToTheBackgroundReleasesTheLibrarysMemory() async throws {
        let (screen, session) = try await openedInSession()
        post(UIApplication.didEnterBackgroundNotification, to: session)
        try await screen.untilSettled("the release to reach core") {
            releases(session) == 1
        }
        XCTAssertEqual(session.reporter.operations, [])
    }

    @MainActor
    func testAFailedReleaseIsReportedAsABug() async throws {
        let (screen, session) = try await openedInSession()
        let handle = try XCTUnwrap(session.host.openedHandle.value)
        handle.releaseMemoryError.change {
            $0 = .Diagnostic(category: .database, detail: "the cache would not empty")
        }
        post(UIApplication.didReceiveMemoryWarningNotification, to: session)
        try await screen.untilSettled("the failure to be reported") {
            session.reporter.operations == ["AppHandle.releaseMemory"]
        }
    }

    @MainActor
    func testNoReleaseReachesAClosedLibrary() async throws {
        let (screen, session) = try await openedInSession()
        session.holder.leaveLibrary()
        try await screen.untilSettled("the welcome to ask to remove Household") {
            screen.find(.text("Remove Household from this iPhone?")) != nil
        }
        post(UIApplication.didReceiveMemoryWarningNotification, to: session)
        post(UIApplication.didEnterBackgroundNotification, to: session)
        try await screen.untilSettled("the app to take the notifications")
        XCTAssertEqual(releases(session), 0)
        XCTAssertEqual(session.backgroundTasks.begun, ["Send telemetry"])
    }

    @MainActor
    func testClosingTheLibraryCancelsARunningRelease() async throws {
        let (screen, session) = try await openedInSession()
        session.line.hold(call: "releaseMemory")
        post(UIApplication.didEnterBackgroundNotification, to: session)
        try await screen.untilSettled("the release to reach core") {
            releases(session) == 1
        }
        session.holder.leaveLibrary()
        try await screen.untilSettled("the library to close")
        XCTAssertFalse(session.line.handOnHeld(call: "releaseMemory"))
        XCTAssertTrue(session.backgroundTasks.ended.contains("Release memory"))
        XCTAssertEqual(session.reporter.operations, [])
    }
}
