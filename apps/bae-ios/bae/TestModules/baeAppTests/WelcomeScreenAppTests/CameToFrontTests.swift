import BaeKit
import FakeCore
import UIKit
import XCTest

@testable import IosApp
@testable import baeAppTestSupport

/// Core hears each time the app becomes active, and then looks at once for the
/// computer that keeps the library.
///
/// Spec, §6.5.
final class CameToFrontTests: HostedTestCase {
    private static let household = BridgeLibrary.fake(
        id: "library-1",
        name: "Household",
        isActive: true
    )

    /// Tell the session that the app became active, as UIKit does.
    @MainActor
    private func becomeActive(_ session: FakeSession) {
        session.notifications.post(
            name: UIApplication.didBecomeActiveNotification,
            object: UIApplication.shared
        )
    }

    /// How many times core heard that the app came to the front.
    @MainActor
    private func heard(_ session: FakeSession) -> Int {
        session.line.calls.all.count { $0.name == "cameToFront" }
    }

    @MainActor
    func testWithALibraryOpenCoreHearsThatTheAppBecameActive() async throws {
        let session = FakeSession(libraries: [Self.household]) { _ in [.twelveDiscs] }
        let screen = try await HostedScreen.fakeSession(
            session,
            showing: "Twelve Discs, Wilder Fenn",
            for: self
        )
        XCTAssertEqual(heard(session), 0)
        becomeActive(session)
        try await screen.untilSettled("core to hear it") { heard(session) == 1 }
        XCTAssertNotNil(session.holder.displayedLibrary)
    }

    @MainActor
    func testWhileTheWelcomeRestoresCoreHearsThatTheAppBecameActive() async throws {
        let session = FakeSession(libraries: []) { _ in [] }
        session.host.savedCodes.change {
            $0 = [.readable(code: FakeSavedRestoreCode())]
        }
        session.line.hold(call: "restoreFromSavedCode")
        let screen = try await HostedScreen.fakeSession(session, for: self)
        try await screen.untilSettled("the saved code to show") {
            screen.find(.button(starting: "Studio")) != nil
        }
        try await screen.settledTap(.button(starting: "Studio"))
        try await screen.untilSettled("the restore to run") {
            session.line.calls.all.contains { $0.name == "restoreFromSavedCode" }
        }
        let before = heard(session)
        becomeActive(session)
        try await screen.untilSettled("core to hear it") { heard(session) == before + 1 }
        XCTAssertNil(session.holder.displayedLibrary)
    }
}
