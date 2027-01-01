import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport

/// People and devices of a library that a computer keeps. Spec §6.5: an invite
/// names nobody, and nobody removes the computer or its person.
extension PeoplePageInteractionTests {
    /// An admin's invite for a member, whose times are noon in UTC.
    private static let memberInvite = BridgeInvite(
        id: "invite-for-a-member",
        member: "member-new",
        label: nil,
        labelInitials: nil,
        role: .member,
        madeAt: Date(timeIntervalSince1970: 1_798_718_400),
        endsAt: Date(timeIntervalSince1970: 1_799_323_200),
        access: .keepingComputer,
        shown: .code(code: "INVI-TE0002", progress: .waiting),
        held: nil
    )

    @Test("An invite that names nobody says its role and when it ends")
    func anInviteThatNamesNobodySaysWhenItEnds() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let row = try await PeoplePageWindow.listInvite(
                    settings,
                    Self.memberInvite,
                    titled: "Member invite"
                )
                #expect(row.controlName?.contains("Ends Jan 7") == true)
                let sheet = try await PeoplePageWindow.openInviteCode(
                    settings,
                    of: Self.memberInvite,
                    titled: "Member invite"
                )
                _ = try await PeoplePageWindow.askToCancel(settings, on: sheet)
                try settings.expectLabel(
                    containing:
                        "The member invite that ends Jan 7 will stop working.",
                    in: #require(sheet.attachedSheet)
                )
            }
        }
    }

    @Test("The computer that keeps the library has no menu to remove it")
    func theKeepingComputerHasNoRemoval() async throws {
        try await PeoplePageWindow.openDevices { settings in
            var people = PreviewData.members(
                reaching: .ownComputer(computer: "Phone")
            )
            people.own?.membership.keepingComputer = "Phone"
            people.own?.membership.activeDevices[1].keepsLibrary = true
            people.own?.membership.activeDevices[1].canRemove = false
            settings.app.handle.fakeSettings.owePeople(people)
            try await settings.settled("the keeping computer's line to show") {
                try settings.nodes()
                    .contains { $0.textWords == "Keeps this library" }
            }
            #expect(
                try !settings.nodes().contains { $0.controlName == "More" }
            )
        }
    }

    @Test("The page of the person whose computer keeps the library says so")
    func theKeepingPersonHasNoRemoval() async throws {
        try await PeoplePageWindow.openBen { settings in
            var people = PreviewData.members(
                reaching: .ownComputer(computer: "Ben’s MacBook")
            )
            people.others[0].membership.canRemove = false
            people.others[0].membership.keepingComputer = "Ben’s MacBook"
            people.others[0].membership.activeDevices[0].name = "Ben’s MacBook"
            people.others[0].membership.activeDevices[0].keepsLibrary = true
            people.others[0].membership.activeDevices[0].canRemove = false
            settings.app.handle.fakeSettings.owePeople(people)
            let why =
                "Ben’s MacBook keeps this library, so you cannot remove Ben."
            try await settings.settled("the page to say why") {
                try settings.nodes().contains { $0.textWords == why }
            }
            #expect(
                try !settings.nodes()
                    .contains { $0.controlName == "Remove from library…" }
            )
        }
    }
}
