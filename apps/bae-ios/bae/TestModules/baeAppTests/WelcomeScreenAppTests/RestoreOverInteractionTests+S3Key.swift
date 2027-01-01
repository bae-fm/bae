import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The S3 key that restoring over this iPhone's copy asks for when the code
/// carries none: the sheet that asks, and what Add, Cancel and a swipe on it
/// do.
///
/// Spec, §5.6, *The S3 key*.
extension RestoreOverInteractionTests {
    private typealias Fixture = WelcomeFlowFixture

    @MainActor
    func testRestoreOnACodeWithoutAKeyAsksForTheS3Key() async throws {
        let host = Fixture.host()
        let (screen, _) = try await typed(Fixture.restoreCodeWithoutKey, over: host)
        try await screen.checkWork(.restoreOver(.askForKey), activating: .button("Restore"))
        _ = try await screen.element(.text("S3 key"))
        let add = try await screen.element(.button("Add"))
        XCTAssertFalse(add.isEnabled)
        XCTAssertEqual(host.line.calls.all.map(\.name), [])
    }

    /// The screen with the S3 key sheet up over its field.
    @MainActor
    private func askedForKey(over host: FakeBridgeHost) async throws -> HostedScreen {
        let (screen, _) = try await typed(Fixture.restoreCodeWithoutKey, over: host)
        try await screen.settledTap(.button("Restore"))
        _ = try await screen.element(.field("Access key ID"))
        return screen
    }

    @MainActor
    func testAddOnTheS3KeyRestoresWithTheTypedKey() async throws {
        let host = Self.restoringHost()
        let screen = try await askedForKey(over: host)
        try await screen.type("AKIAEXAMPLE", into: .field("Access key ID"))
        try await screen.type("secret", into: .field("Secret access key"))
        try await screen.untilSettled()
        try await screen.checkWork(.restoreOver(.addKey), activating: .button("Add"))
        _ = try await screen.element(.button("Cancel"))
        try await screen.gone(.field("Access key ID"))
        XCTAssertEqual(
            host.line.calls.all,
            [
                RecordedCall(
                    "restoreReplacingDevice",
                    "\(Self.libraryId), \(Fixture.restoreCodeWithoutKey), AKIAEXAMPLE"
                )
            ]
        )
    }

    @MainActor
    func testCancelOnTheS3KeyReturnsToTheCode() async throws {
        let host = Fixture.host()
        let screen = try await askedForKey(over: host)
        try await screen.checkWork(.restoreOver(.cancelKey), activating: .button("Cancel"))
        try await screen.gone(.field("Access key ID"))
        let restore = try await screen.element(.button("Restore"))
        XCTAssertTrue(restore.isEnabled)
        XCTAssertEqual(host.line.calls.all.map(\.name), [])
    }

    @MainActor
    func testASwipeThatClosesTheS3KeyReturnsToTheCode() async throws {
        let host = Fixture.host()
        let screen = try await askedForKey(over: host)
        try await screen.checkWork(.restoreOver(.swipeKeyAway)) {
            try await screen.swipeSheetAway()
        }
        try await screen.gone(.field("Access key ID"))
        let restore = try await screen.element(.button("Restore"))
        XCTAssertTrue(restore.isEnabled)
        XCTAssertEqual(host.line.calls.all.map(\.name), [])
    }
}
