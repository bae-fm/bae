import BaeKit
import FakeCore
import IosServices
import XCTest

@testable import baeAppTestSupport

/// People and devices, a person's page, Your name, Listening history and the
/// person's menu, over a fake core.
///
/// Spec, §5.4 *Profiles* and §5.6 *People and devices*.
@MainActor
final class PeopleFlowTests: PeopleScreenTestCase {
    private typealias Fixture = PeopleFlowFixture

    func testPeopleAndDevicesOnTheLibraryPageOpensTheList() async throws {
        let people = try await open(
            .settingsPage(.library),
            showing: .button(starting: "People and devices")
        )
        let screen = people.screen
        try await screen.checkWork(
            .people(.openPeople),
            activating: .button(starting: "People and devices")
        )
        _ = try await screen.element(.button(starting: "Name, \(Fixture.ownName)"))
        _ = try await screen.element(.button(starting: Fixture.otherName))
        _ = try await screen.element(.button("Invite"))
    }

    func testInviteSomeoneInThePersonsMenuOpensTheInviteSheet() async throws {
        let people = try await open(nil, showing: .button("Your menu"))
        let screen = people.screen
        try await screen.tap(.button("Your menu"))
        try await screen.checkWork(.people(.inviteFromMenu), activating: .button("Invite someone"))
        _ = try await screen.element(.text("Invite a person"))
        _ = try await screen.element(.button("Create invite"))
    }

    func testRemovePictureClearsThePicture() async throws {
        let people = try await open(
            .people(inviting: false),
            showing: .button("Remove picture"),
            view: Fixture.view(avatarVersion: "1")
        )
        try await people.screen.checkWork(
            .people(.removePicture),
            activating: .button("Remove picture")
        )
        XCTAssertTrue(people.calls.contains(RecordedCall("setAvatar", "none")))
        try await people.screen.gone(.button("Remove picture"))
    }

    func testNameOpensTheYourNameSheet() async throws {
        let people = try await openPeople()
        let screen = people.screen
        try await screen.checkWork(.people(.openYourName), activating: .button(starting: "Name"))
        _ = try await screen.element(.text("Your name"))
        _ = try await screen.element(.button("Save"))
    }

    func testSaveOnYourNameRenamesThePerson() async throws {
        let people = try await openPeople()
        let screen = people.screen
        try await screen.settledTap(.button(starting: "Name"))
        try await screen.replaceText(in: .field("Name"), with: "Lena Marsh")
        try await screen.untilSettled()
        try await screen.checkWork(.people(.saveName), activating: .button("Save"))
        try await screen.gone(.button("Save"))
        XCTAssertTrue(people.calls.contains(RecordedCall("renameProfile", "Lena Marsh")))
        _ = try await screen.element(.button(starting: "Name, Lena Marsh"))
    }

    func testListeningHistoryOpensItsChoices() async throws {
        let people = try await openPeople()
        let screen = people.screen
        try await screen.checkWork(
            .people(.openListeningHistory),
            activating: .button(starting: "Listening history")
        )
        let everyone = try await screen.element(.button("Everyone"))
        XCTAssertTrue(everyone.isSelected)
        _ = try await screen.element(.button("Only me"))
        _ = try await screen.element(.button("Off"))
    }

    func testAListeningHistoryChoiceIsCheckedAndWritten() async throws {
        let people = try await open(.listeningHistory, showing: .button("Only me"))
        let screen = people.screen
        try await screen.checkWork(.people(.chooseHistorySharing), activating: .button("Only me"))
        XCTAssertTrue(
            people.calls.contains(RecordedCall("setHistorySharing", "private"))
        )
        let chosen = try await screen.element(.button("Only me"))
        XCTAssertTrue(chosen.isSelected)
    }

    func testAListeningHistoryChoiceStaysCheckedUntilTheReadAnswers() async throws {
        let people = try await open(.listeningHistory, showing: .button("Only me"))
        let screen = people.screen
        people.settings.holdPeopleReads()
        try await screen.checkWork(.people(.chooseHistorySharing), activating: .button("Only me"))
        XCTAssertTrue(
            people.calls.contains(RecordedCall("setHistorySharing", "private"))
        )
        let chosen = try await screen.element(.button("Only me"))
        XCTAssertTrue(chosen.isSelected)
    }

    func testAPersonsRowOpensTheirPage() async throws {
        let people = try await openPeople()
        let screen = people.screen
        try await screen.checkWork(
            .people(.openPerson),
            activating: .button(starting: Fixture.otherName)
        )
        _ = try await screen.element(.button("Make admin"))
        _ = try await screen.element(.button("Remove from library"))
        _ = try await screen.element(.text("Kitchen phone"))
    }

    private func openOtherPerson() async throws -> PeopleScreenRun {
        try await open(.person(id: "member-2"), showing: .button("Remove from library"))
    }

    func testMakeAdminAsksForTheNewRole() async throws {
        let people = try await openOtherPerson()
        try await people.screen.checkWork(.people(.changeRole), activating: .button("Make admin"))
        XCTAssertTrue(people.calls.contains(RecordedCall("setMemberRole", "member-2, admin")))
        _ = try await people.screen.element(.button("Make member"))
    }

    func testRemoveFromLibraryAsksFirst() async throws {
        let people = try await openOtherPerson()
        try await people.screen.checkWork(
            .people(.askToRemovePerson),
            activating: .button("Remove from library")
        )
        _ = try await people.screen.element(.text("Remove \(Fixture.otherName)?"))
        XCTAssertFalse(people.calls.contains(RecordedCall("removeMember", "member-2")))
    }

    func testCancelInTheQuestionKeepsThePerson() async throws {
        let people = try await openPeople()
        let screen = people.screen
        try await screen.settledTap(.button(starting: Fixture.otherName))
        try await screen.settledTap(.button("Remove from library"))
        try await screen.checkWork(.people(.keepPerson), activating: .button("Cancel"))
        try await screen.gone(.button("Cancel"))
        XCTAssertFalse(people.calls.contains(RecordedCall("removeMember", "member-2")))
    }

    func testConfirmingTheRemovalRemovesThePerson() async throws {
        let people = try await openOtherPerson()
        try await people.screen.settledTap(.button("Remove from library"))
        try await people.screen.checkWork(.people(.removePerson), activating: .button("Remove"))
        XCTAssertTrue(people.calls.contains(RecordedCall("removeMember", "member-2")))
        try await people.screen.gone(.button("Remove from library"))
    }

    func testDismissOnAChangeAcknowledgesIt() async throws {
        let people = try await openPeople()
        people.settings.deliverAdminChanges(
            BridgeAdminChanges(
                changes: [
                    BridgeAdminChange(
                        operation: 7,
                        change: .setRole(
                            member: "member-2",
                            memberName: Fixture.otherName,
                            role: .admin
                        ),
                        state: .done
                    )
                ],
                any: true
            )
        )
        _ = try await people.screen.element(.button("Dismiss"))
        try await people.screen.untilSettled()
        try await people.screen.checkWork(
            .people(.dismissAdminChange),
            activating: .button("Dismiss")
        )
        XCTAssertTrue(people.calls.contains(RecordedCall("acknowledgeAdminChange", "7")))
        try await people.screen.gone(.button("Dismiss"))
    }

}
