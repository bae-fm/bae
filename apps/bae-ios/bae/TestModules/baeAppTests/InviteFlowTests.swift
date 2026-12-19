import BaeKit
import FakeCore
import IosServices
import XCTest

@testable import baeAppTestSupport

/// Inviting a person, their open invite and their join request, over a fake
/// core.
///
/// Spec, §5.6 *People and devices* and *Open invites*.
@MainActor
final class InviteFlowTests: PeopleScreenTestCase {
    private typealias Fixture = PeopleFlowFixture

    func testInviteOpensTheInviteSheet() async throws {
        let people = try await openPeople()
        try await people.screen.checkWork(.people(.openInviteForm), activating: .button("Invite"))
        _ = try await people.screen.element(.text("Invite a person"))
        let create = try await people.screen.element(.button("Create invite"))
        XCTAssertFalse(create.isEnabled)
    }

    func testCreateInviteShowsTheNewInvitesCode() async throws {
        let people = try await openPeople()
        let screen = people.screen
        try await screen.settledTap(.button("Invite"))
        try await screen.settledTap(.button("Use my key instead"))
        people.settings.openInvite = Fixture.invite()
        try await screen.checkWork(.people(.createInvite), activating: .button("Create invite"))
        _ = try await screen.element(.button("Cancel invite"))
        XCTAssertTrue(
            people.calls.contains(RecordedCall("inviteMember", "member, sevenDays"))
        )
    }

    private func openPeopleWithAnInvite() async throws -> PeopleScreenRun {
        let people = try await openPeople()
        people.settings.deliverInvites([Fixture.invite()])
        _ = try await people.screen.element(.button(starting: Fixture.address))
        try await people.screen.untilSettled()
        return people
    }

    func testAnOpenInvitesRowShowsItsCode() async throws {
        let people = try await openPeopleWithAnInvite()
        let screen = people.screen
        try await screen.checkWork(.people(.openInvite)) {
            try await screen.tap(.button(starting: Fixture.address))
            try await screen.wait(for: "the invite to be read") {
                !people.settings.inviteReads.isEmpty
            }
            people.settings.inviteReads.last?.read.values.deliver(Fixture.invite())
        }
        _ = try await screen.element(.button("Cancel invite"))
    }

    private func openInviteSheet() async throws -> PeopleScreenRun {
        let people = try await openPeopleWithAnInvite()
        try await people.screen.tap(.button(starting: Fixture.address))
        try await people.screen.wait(for: "the invite to be read") {
            !people.settings.inviteReads.isEmpty
        }
        people.settings.inviteReads.last?.read.values.deliver(Fixture.invite())
        _ = try await people.screen.element(.button("Cancel invite"))
        try await people.screen.untilSettled()
        return people
    }

    func testCancelInviteOnTheSheetAsksFirst() async throws {
        let people = try await openInviteSheet()
        try await people.screen.checkWork(
            .people(.askToCancelInvite),
            activating: .button("Cancel invite")
        )
        _ = try await people.screen.element(
            .text("\(Fixture.address) will not be able to use this invite.")
        )
        XCTAssertFalse(people.calls.contains(RecordedCall("cancelInvite", "invite-1")))
    }

    func testConfirmingCancelsTheInvite() async throws {
        let people = try await openInviteSheet()
        try await people.screen.settledTap(.button("Cancel invite"))
        try await people.screen.checkWork(
            .people(.cancelInvite),
            activating: .button("Cancel invite")
        )
        XCTAssertTrue(people.calls.contains(RecordedCall("cancelInvite", "invite-1")))
        try await people.screen.gone(.button(starting: Fixture.address))
    }

    func testKeepInTheQuestionKeepsTheInvite() async throws {
        let people = try await openInviteSheet()
        try await people.screen.settledTap(.button("Cancel invite"))
        try await people.screen.checkWork(.people(.keepInvite), activating: .button("Keep"))
        try await people.screen.gone(.button("Keep"))
        XCTAssertFalse(people.calls.contains(RecordedCall("cancelInvite", "invite-1")))
    }

    func testDoneOnAnInvitesSheetClosesIt() async throws {
        let people = try await openInviteSheet()
        try await people.screen.checkWork(.people(.closeInvite), activating: .button("Done"))
        try await people.screen.gone(.button("Cancel invite"))
        _ = try await people.screen.element(.button(starting: Fixture.address))
    }

    func testDismissOnARefusedInviteRemovesItsNotice() async throws {
        let people = try await openPeople()
        people.settings.deliverInvites([Fixture.invite()], refused: [Fixture.refused])
        _ = try await people.screen.element(.button("Dismiss"))
        try await people.screen.untilSettled()
        try await people.screen.checkWork(
            .people(.dismissRefusedInvite),
            activating: .button("Dismiss")
        )
        XCTAssertTrue(people.calls.contains(RecordedCall("dismissRefusedInvite", "7")))
        try await people.screen.gone(.button("Dismiss"))
        _ = try await people.screen.element(.button(starting: Fixture.address))
    }

    /// People with a join request's alert showing.
    private func openJoinRequest() async throws -> PeopleScreenRun {
        let people = try await openPeople()
        try XCTUnwrap(people.settings.waitingRequestReads.last).read.values
            .deliver(Fixture.requestingInvite())
        _ = try await people.screen.element(.button("Approve"))
        try await people.screen.untilSettled()
        return people
    }

    func testApproveOnAJoinRequestApprovesIt() async throws {
        let people = try await openJoinRequest()
        try await people.screen.checkWork(
            .people(.approveJoinRequest),
            activating: .button("Approve")
        )
        XCTAssertTrue(people.calls.contains(RecordedCall("approveJoinRequest", "invite-1")))
        try await people.screen.gone(.button("Approve"))
    }

    func testDeclineOnAJoinRequestDeclinesIt() async throws {
        let people = try await openJoinRequest()
        try await people.screen.checkWork(
            .people(.declineJoinRequest),
            activating: .button("Decline")
        )
        XCTAssertTrue(people.calls.contains(RecordedCall("declineJoinRequest", "invite-1")))
        try await people.screen.gone(.button("Approve"))
    }
}
