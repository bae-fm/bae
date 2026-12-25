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
            people.calls.contains(RecordedCall("inviteMember", "member, held key, sevenDays"))
        )
    }

    /// People with the invite form showing.
    private func openInviteForm() async throws -> PeopleScreenRun {
        let people = try await openPeople()
        try await people.screen.settledTap(.button("Invite"))
        return people
    }

    func testCancelOnTheInviteFormClosesIt() async throws {
        let people = try await openInviteForm()
        try await people.screen.checkWork(
            .people(.cancelInviteForm),
            activating: .button("Cancel")
        )
        try await people.screen.gone(.button("Create invite"))
    }

    func testAdminOnTheInviteFormChoosesTheRole() async throws {
        let people = try await openInviteForm()
        try await people.screen.checkWork(.people(.setInviteRole), activating: .button("Admin"))
        let admin = try await people.screen.element(.button("Admin"))
        XCTAssertTrue(admin.isSelected)
    }

    func testThirtyDaysOnTheInviteFormChoosesHowLongItLasts() async throws {
        let people = try await openInviteForm()
        try await people.screen.checkWork(
            .people(.setInviteLifetime),
            activating: .button("30 days")
        )
        let thirty = try await people.screen.element(.button("30 days"))
        XCTAssertTrue(thirty.isSelected)
    }

    func testUseMyKeyInsteadSaysTheyWillUseIt() async throws {
        let people = try await openInviteForm()
        try await people.screen.checkWork(
            .people(.useOwnInviteKey),
            activating: .button("Use my key instead")
        )
        _ = try await people.screen.element(
            .text(
                "They will use your key. To remove them later, you make a new key for yourself and enter it on each of your devices."
            )
        )
        _ = try await people.screen.element(.button("Use their own key instead"))
    }

    func testUseTheirOwnKeyInsteadAsksForTheirKey() async throws {
        let people = try await openPeople()
        let screen = people.screen
        try await screen.awaitingKeyboard(.shows) {
            try await screen.settledTap(.button("Invite"))
        }
        try await screen.awaitingKeyboard(.hides) {
            try await screen.settledTap(.button("Use my key instead"))
        }
        let back = try await screen.element(.button("Use their own key instead"))
        try await screen.checkWork(.people(.useTheirInviteKey)) {
            try await screen.awaitingKeyboard(.shows) {
                try await screen.activate(back)
            }
        }
        _ = try await screen.element(
            .text("Their own key to the S3 storage, so they can join.")
        )
    }

    private func openPeopleWithAnInvite(
        _ invite: BridgeInvite = Fixture.invite()
    ) async throws -> PeopleScreenRun {
        let people = try await openPeople()
        people.settings.deliverInvites([invite])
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

    private func openInviteSheet(
        _ invite: BridgeInvite = Fixture.invite()
    ) async throws -> PeopleScreenRun {
        let people = try await openPeopleWithAnInvite(invite)
        try await people.screen.tap(.button(starting: Fixture.address))
        try await people.screen.wait(for: "the invite to be read") {
            !people.settings.inviteReads.isEmpty
        }
        people.settings.inviteReads.last?.read.values.deliver(invite)
        _ = try await people.screen.element(.button("Cancel invite"))
        try await people.screen.untilSettled()
        return people
    }

    func testDetailsOnAHeldInviteShowsTheErrorBehindItsReason() async throws {
        let cause = "the fixture's storage refused the request"
        let reason = BridgePendingReason(
            key: "core.pending.reason.storage",
            detail: cause,
            causes: []
        )
        let people = try await openInviteSheet(
            Fixture.invite(held: BridgePendingWait(reason: reason))
        )
        let screen = people.screen
        XCTAssertNil(screen.find(.any(containing: cause)))
        try await screen.checkWork(
            .people(.showHeldInviteDetails),
            activating: .button("Details")
        )

        _ = try await screen.element(.button("OK"))
        XCTAssertNotNil(
            screen.find(.any(containing: cause)),
            screen.elements.map(\.label).joined(separator: " / ")
        )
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
        XCTAssertTrue(people.calls.contains(RecordedCall("BridgeInviteScreenHold.release")))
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
