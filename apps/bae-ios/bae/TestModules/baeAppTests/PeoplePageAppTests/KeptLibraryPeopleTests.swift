import BaeKit
import FakeCore
import IosServices
import XCTest

@testable import baeAppTestSupport

/// People and devices of a library that a computer keeps, over a fake core: an
/// invite names nobody, nobody removes the computer or its person, and a code
/// says when that computer does not answer.
///
/// Spec, §6.5.
@MainActor
final class KeptLibraryPeopleTests: PeopleScreenTestCase {
    private typealias Fixture = PeopleFlowFixture

    private static let computer = "Study Mac"
    private static let keptOn = BridgeRecordedStorage(
        location: .ownComputer(computer: computer),
        access: nil
    )

    /// An invite for a member, which names nobody.
    private static let memberInvite = BridgeInvite(
        id: "invite-1",
        member: "member-3",
        label: nil,
        labelInitials: nil,
        role: .member,
        madeAt: Date(timeIntervalSince1970: 1_798_718_400),
        endsAt: Date(timeIntervalSince1970: 1_799_323_200),
        access: .keepingComputer,
        shown: .code(code: "INVI-TE0002", progress: .waiting),
        held: nil
    )

    private func open(
        _ route: LibraryRoute,
        showing query: HostedQuery,
        view: BridgeMembersView = Fixture.view()
    ) async throws -> PeopleScreenRun {
        try await open(route, showing: query, view: view, storage: Self.keptOn)
    }

    /// Core says that the computer does not answer, or that it does.
    private func deliver(answers: Bool, to people: PeopleScreenRun) {
        var shown = BridgeSyncShown.fixtureSynced
        if !answers {
            shown.cause = .computerNotReached(
                computer: Self.computer,
                since: nil,
                unsentChanges: false
            )
        }
        people.library.handle.deliverSyncStatus(
            BridgeSyncStatusSnapshot(
                shown: shown,
                setupRunning: false,
                cloudHome: .keptOn(computer: Self.computer, route: answers ? .localNetwork : nil),
                undoneSetup: nil
            )
        )
    }

    func testTheComputerThatKeepsTheLibraryHasNoMenu() async throws {
        var view = Fixture.view()
        view.own?.membership.keepingComputer = Self.computer
        view.own?.membership.activeDevices[1].name = Self.computer
        view.own?.membership.activeDevices[1].keepsLibrary = true
        view.own?.membership.activeDevices[1].canRemove = false
        let people = try await open(
            .devices(adding: false),
            showing: .button("Add device"),
            view: view
        )
        _ = try await people.screen.element(.any(containing: "Keeps this library"))
        XCTAssertNil(people.screen.find(.button("Options for \(Self.computer)")))
    }

    func testThePageOfThePersonWhoseComputerKeepsTheLibrarySaysWhy() async throws {
        var view = Fixture.view()
        view.others[0].membership.keepingComputer = Self.computer
        view.others[0].membership.canRemove = false
        view.others[0].membership.activeDevices[0].name = Self.computer
        view.others[0].membership.activeDevices[0].keepsLibrary = true
        let why = "\(Self.computer) keeps this library, so you cannot remove \(Fixture.otherName)."
        let people = try await open(
            .person(id: "member-2"),
            showing: .any(containing: why),
            view: view
        )
        XCTAssertNil(people.screen.find(.button("Remove from library")))
    }

    func testTheInviteFormAsksForNoAccountAndNoKey() async throws {
        let people = try await open(.people(inviting: false), showing: .button("Invite"))
        let screen = people.screen
        try await screen.settledTap(.button("Invite"))
        XCTAssertNil(screen.find(.field("Access key ID")))
        let create = try await screen.element(.button("Create invite"))
        XCTAssertTrue(create.isEnabled)

        people.settings.openInvite = Self.memberInvite
        try await screen.settledTap(.button("Create invite"))
        XCTAssertTrue(
            people.calls.contains { $0.name == "inviteMember" },
            "\(people.calls.suffix(8))"
        )
    }

    func testAnInviteThatNamesNobodySaysItsRoleAndWhenItEnds() async throws {
        let people = try await open(.people(inviting: false), showing: .button("Invite"))
        let screen = people.screen
        people.settings.deliverInvites([Self.memberInvite])
        let row = try await screen.element(.button(starting: "Member invite"))
        XCTAssertTrue(row.label.contains("Ends Jan 7"), row.label)
        XCTAssertFalse(row.label.contains("Invited"), row.label)
        try await screen.untilSettled()

        try await screen.tap(.button(starting: "Member invite"))
        try await screen.wait(for: "the invite to be read") {
            !people.settings.inviteReads.isEmpty
        }
        people.settings.inviteReads.last?.read.values.deliver(Self.memberInvite)
        _ = try await screen.element(.button("Cancel invite"))
        try await screen.untilSettled()
        try await screen.settledTap(.button("Cancel invite"))
        _ = try await screen.element(
            .text("The member invite that ends Jan 7 will stop working.")
        )
    }

    func testAnInvitesCodeSaysWhileTheComputerDoesNotAnswer() async throws {
        let people = try await open(.people(inviting: false), showing: .button("Invite"))
        let screen = people.screen
        people.settings.deliverInvites([Self.memberInvite])
        deliver(answers: false, to: people)
        _ = try await screen.element(.button(starting: "Member invite"))
        try await screen.untilSettled()
        try await screen.tap(.button(starting: "Member invite"))
        try await screen.wait(for: "the invite to be read") {
            !people.settings.inviteReads.isEmpty
        }
        people.settings.inviteReads.last?.read.values.deliver(Self.memberInvite)
        _ = try await screen.element(.any(containing: "\(Self.computer) does not answer"))
    }

    func testAPairingCodeSaysWhileTheComputerDoesNotAnswer() async throws {
        let people = try await open(.devices(adding: false), showing: .button("Add device"))
        let screen = people.screen
        deliver(answers: true, to: people)
        try await screen.settledTap(.button("Add device"))
        let notice = HostedQuery.any(containing: "\(Self.computer) does not answer")
        XCTAssertNil(screen.find(notice))

        deliver(answers: false, to: people)
        try await screen.untilSettled("the notice to show") { screen.find(notice) != nil }
        XCTAssertNotNil(
            screen.find(.any(containing: "The new device cannot connect until it does."))
        )

        deliver(answers: true, to: people)
        try await screen.untilSettled("the notice to go") { screen.find(notice) == nil }
    }
}
