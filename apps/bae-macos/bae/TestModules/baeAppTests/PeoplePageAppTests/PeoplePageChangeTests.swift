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
@testable import baeWorkBudgets

/// Spec, §5.6, *People and devices*: the person renames themselves and
/// chooses who sees their listening history, and an admin changes a role,
/// removes a person or a device after a question, dismisses a finished change
/// from *Changes from this Mac* and dismisses a refused invite's notice.
@MainActor
@Suite("Changes on the People and devices page", .serialized)
struct PeoplePageChangeTests {
    static let ownId = "4a1f2c3d-0000-4000-8000-000000000001"
    private static let benId = "4a1f2c3d-0000-4000-8000-000000000002"

    @Test("Save in the rename sheet renames the person")
    func saveRenamesThePerson() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let sheet = try await Self.openRenameSheet(
                    settings,
                    typing: "Ana Lee"
                )
                let save = try settings.control(
                    "Save",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .peoplePage(.saveProfileName),
                    calls: [RecordedCall("renameProfile", "Ana Lee")]
                ) {
                    try settings.click(save, in: sheet)
                    try await settings.settled("the sheet to close") {
                        settings.window.attachedSheet == nil
                    }
                } check: {
                    try settings.expectText("Ana Lee")
                }
            }
        }
    }

    @Test("Everyone under Listening history shares the person's plays")
    func everyoneSharesThePlays() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                try settings.expectChoice("Only me", in: "Listening history")
                try await settings.choose(
                    "Everyone",
                    in: "Listening history",
                    .peoplePage(.changeHistorySharing),
                    calls: [RecordedCall("setHistorySharing", "household")]
                )
            }
        }
    }

    @Test("Make admin on a person's page makes them an admin")
    func makeAdminChangesTheRole() async throws {
        try await PeoplePageWindow.openBen { settings in
            let make = try settings.control("Make admin", role: kAXButtonRole)
            try await settings.interact(
                .peoplePage(.changeRole),
                calls: [RecordedCall("setMemberRole", "\(Self.benId), admin")]
            ) {
                try settings.click(make)
            } check: {
                _ = try settings.control("Make member", role: kAXButtonRole)
            }
        }
    }

    @Test("Remove from library… asks before it removes the person")
    func removePersonAsksFirst() async throws {
        try await PeoplePageWindow.openBen { settings in
            try await settings.withKeyFocus {
                let remove = try PeoplePageWindow.removeFromLibrary(settings)
                try await settings.interact(.peoplePage(.askToRemovePerson)) {
                    try settings.click(remove)
                    try await settings.settled("the question to show") {
                        settings.window.attachedSheet != nil
                    }
                } check: {
                    let question = try #require(settings.window.attachedSheet)
                    try settings.expectText("Remove Ben?", in: question)
                }
            }
        }
    }

    @Test("Remove on the question removes the person and shows the people")
    func removeOnTheQuestionRemovesThePerson() async throws {
        try await PeoplePageWindow.openBen { settings in
            try await settings.withKeyFocus {
                try settings.click(PeoplePageWindow.removeFromLibrary(settings))
                try await settings.settled("the question to show") {
                    settings.window.attachedSheet != nil
                }
                let question = try #require(settings.window.attachedSheet)
                let remove = try settings.screen.button("Remove", of: question)
                try await settings.interact(
                    .peoplePage(.removePerson),
                    calls: [RecordedCall("removeMember", Self.benId)]
                ) {
                    HostedInput.press(remove)
                    try await settings.settled("the people to show") {
                        try settings.window.attachedSheet == nil
                            && settings.nodes()
                                .contains { $0.controlName == "Invite…" }
                    }
                } check: {
                    let ben = try settings.screen.element(
                        startingWith: "Ben",
                        as: .button
                    )
                    #expect(ben == nil)
                }
            }
        }
    }

    @Test("Dismiss on a finished change takes it out of Changes from this Mac")
    func dismissAcknowledgesTheChange() async throws {
        try await PeoplePageWindow.open { settings in
            settings.app.handle.fakeSettings.deliverAdminChanges(
                BridgeAdminChanges(
                    changes: [
                        BridgeAdminChange(
                            operation: 12,
                            change: .removeDevice(device: 6, name: "Phone"),
                            state: .done
                        )
                    ],
                    any: true
                )
            )
            try await settings.settled("the change to show") {
                try settings.nodes().contains { $0.controlName == "Dismiss" }
            }
            let dismiss = try settings.control("Dismiss", role: kAXButtonRole)
            try await settings.interact(
                .peoplePage(.dismissAdminChange),
                calls: [RecordedCall("acknowledgeAdminChange", "12")]
            ) {
                try settings.click(dismiss)
            } check: {
                let nodes = try settings.nodes()
                #expect(
                    !nodes.contains { $0.textWords == "Changes from this Mac" }
                )
            }
        }
    }

    @Test("Dismiss on a refused invite takes its notice out of People")
    func dismissTakesTheRefusedInviteOut() async throws {
        try await PeoplePageWindow.open { settings in
            settings.app.handle.fakeSettings.deliverInvites(
                [],
                refused: [
                    BridgeRefusedInvite(
                        operation: 7,
                        address: "dan@example.com",
                        addressInitials: "D",
                        refusal: .invalidAddress,
                        reasonKey: "core.invite.refused.invalid_address"
                    )
                ]
            )
            try await settings.settled("the notice to show") {
                try settings.nodes().contains { $0.controlName == "Dismiss" }
            }
            try settings.expectText("dan@example.com")
            try settings.expectLabel(containing: "Could not invite:")
            let dismiss = try settings.control("Dismiss", role: kAXButtonRole)
            try await settings.interact(
                .peoplePage(.dismissRefusedInvite),
                calls: [RecordedCall("dismissRefusedInvite", "7")]
            ) {
                try settings.click(dismiss)
            } check: {
                let nodes = try settings.nodes()
                #expect(!nodes.contains { $0.textWords == "dan@example.com" })
                #expect(!nodes.contains { $0.controlName == "Dismiss" })
            }
        }
    }

    @Test(
        "A person page open as this person stops being an admin takes no change"
    )
    func aLostAdminRoleTakesThePersonPagesChanges() async throws {
        try await PeoplePageWindow.openBen { settings in
            var people = PreviewData.members(
                reaching: PreviewData.previewStorage
            )
            people.own?.membership.role = .member
            people.others[0].membership.canRemove = false
            people.others[0].membership.roleChange?.enabled = false
            settings.app.handle.fakeSettings.owePeople(people)
            try await settings.settled("Remove from library… to leave") {
                try settings.screen.element(
                    startingWith: "Remove from library",
                    as: .button
                ) == nil
            }

            let make = try settings.control("Make admin", role: kAXButtonRole)
            #expect(!make.enabled)
            try settings.click(make)
            try await settings.settled()

            #expect(settings.screen.calls("setMemberRole").isEmpty)
        }
    }

    /// Opens the rename sheet from the Name row and types `name` into its
    /// field.
    static func openRenameSheet(
        _ settings: SettingsInteractionWindow,
        typing name: String
    ) async throws -> NSWindow {
        try settings.click(
            settings.control("Change…", role: kAXButtonRole)
        )
        try await settings.settled("the sheet to open") {
            settings.window.attachedSheet != nil
        }
        let sheet = try #require(settings.window.attachedSheet)
        try settings.type(
            name,
            into: settings.control("Name", role: kAXTextFieldRole, in: sheet),
            in: sheet
        )
        return sheet
    }
}
