import BaeKit
import FakeCore
import IosServices
import XCTest

@testable import baeAppTestSupport

/// Writes the person starts on People and devices and then leaves, over a
/// fake core.
///
/// Spec, §9, *Across the apps*: closing a sheet or a page does not stop a
/// write the person started there, and a failure that arrives afterwards
/// shows in an alert.
@MainActor
final class PeopleLeavingTests: PeopleScreenTestCase {
    private typealias Fixture = PeopleFlowFixture

    private static let refusal = BridgeError.Diagnostic(category: .config, detail: "Test refusal")

    func testLeavingThePeoplePageLeavesThePictureRemovalRunning() async throws {
        let people = try await open(
            .people(inviting: false),
            showing: .button("Remove picture"),
            view: Fixture.view(avatarVersion: "1")
        )
        let screen = people.screen
        people.settings.avatarError.change { $0 = Self.refusal }
        people.library.line.hold(call: "setAvatar")
        let remove = try await screen.element(.button("Remove picture"))
        let back = try await screen.element(.button("Albums"))
        let over = try await screen.performing(
            .people(.leavePageWhileRemovingPicture),
            settling: "the failed removal to show"
        ) {
            try await screen.activate(remove)
            try await screen.untilSettled("the removal to be asked for") {
                people.calls.contains(RecordedCall("setAvatar", "none"))
            }
            try await screen.activate(back)
            try await screen.untilSettled("the People page to close")
            XCTAssertTrue(
                people.library.line.handOnHeld(call: "setAvatar"),
                "Leaving the page ended the removal"
            )
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let line = try XCTUnwrap(DisplayError(Self.refusal)).line
        _ = try await screen.element(.any(containing: line))
    }

    func testClosingTheInviteFormLeavesTheInvitesCreationRunning() async throws {
        let people = try await openPeople()
        let screen = people.screen
        try await screen.settledTap(.button("Invite"))
        try await screen.settledTap(.button("Use my key instead"))
        people.settings.inviteError.change { $0 = Self.refusal }
        people.library.line.hold(call: "inviteMember")
        let create = try await screen.element(.button("Create invite"))
        let over = try await screen.performing(
            .people(.closeInviteFormWhileCreating),
            settling: "the failed invite to show"
        ) {
            try await screen.activate(create)
            try await screen.untilSettled("the invite to be asked for") {
                people.calls.contains(RecordedCall("inviteMember", "member, sevenDays"))
            }
            let cancel = try await screen.element(.button("Cancel"))
            XCTAssertFalse(cancel.isEnabled)
            // UIKit closes a sheet on a swipe without running its Cancel
            // button.
            let sheet = try XCTUnwrap(screen.window.presentedControllers.last)
            await withCheckedContinuation { dismissal in
                sheet.dismiss(animated: true) { dismissal.resume() }
            }
            try await screen.untilSettled("the invite form to close")
            XCTAssertTrue(
                people.library.line.handOnHeld(call: "inviteMember"),
                "Closing the sheet ended the invite's creation"
            )
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let line = try XCTUnwrap(DisplayError(Self.refusal)).line
        _ = try await screen.element(.any(containing: line))
    }
}
