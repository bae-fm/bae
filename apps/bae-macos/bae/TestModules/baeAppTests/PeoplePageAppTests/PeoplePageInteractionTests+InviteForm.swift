import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec §5.6, *Dan joins*: the Invite a person sheet, and the code's sheet
/// that Create invite opens.
extension PeoplePageInteractionTests {
    private static let email = "sam@example.com"

    private static let formRefusal = BridgeError.Diagnostic(
        category: .config,
        detail: "Test refusal"
    )

    /// The invite the form's creation makes, while sync shares the library.
    private static var madeInvite: BridgeInvite {
        var invite = PeoplePageWindow.invite
        invite.shown = .granting
        return invite
    }

    /// Opens the form of a library on Dropbox and types the account's email.
    private static func openFilledForm(_ settings: SettingsInteractionWindow)
        async throws -> NSWindow
    {
        try await PeoplePageWindow.storeOnDropbox(settings)
        settings.app.handle.fakeSettings.openInvite = madeInvite
        let sheet = try await PeoplePageWindow.openInviteForm(settings)
        try settings.type(
            email,
            into: settings.control(
                "Dropbox email",
                role: kAXTextFieldRole,
                in: sheet
            ),
            in: sheet
        )
        try await settings.settled()
        return sheet
    }

    /// The code's sheet of the invite the form made has opened.
    private static func showsTheMadeInvite(
        _ settings: SettingsInteractionWindow
    ) throws -> Bool {
        try settings.window.attachedSheet.map {
            try settings.nodes(in: $0)
                .contains {
                    $0.textWords == "Sharing the library with \(email)…"
                }
        } ?? false
    }

    private static func createCalls(_ asked: String) -> [RecordedCall] {
        [
            RecordedCall("inviteMember", asked),
            RecordedCall("holdInviteScreenSync"),
        ]
    }

    @Test("Return in the email field makes the invite and opens its code")
    func aMadeInvitationOpensItsCode() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let sheet = try await Self.openFilledForm(settings)
                try await settings.interact(
                    .peoplePage(.createInviteWithReturn),
                    calls: Self.createCalls(
                        "member, account \(Self.email), sevenDays"
                    )
                ) {
                    try HostedInput.queuedPress(.return, in: sheet)
                    try await settings.settled("the code's sheet to open") {
                        try Self.showsTheMadeInvite(settings)
                    }
                } check: {
                    let code = try #require(settings.window.attachedSheet)
                    #expect(
                        try !settings.nodes(in: code)
                            .contains { $0.textWords == "Invite a person" }
                    )
                }
            }
        }
    }

    @Test("A refused invite says why in the form and keeps what was typed")
    func aRefusedInvitationKeepsItsFields() async throws {
        try await PeoplePageWindow.open { settings in
            let members = settings.app.handle.fakeSettings
            members.inviteError.change { $0 = Self.formRefusal }
            try await settings.withKeyFocus {
                let sheet = try await Self.openFilledForm(settings)
                let create = try settings.control(
                    "Create invite",
                    role: kAXButtonRole,
                    in: sheet
                )
                let why = try #require(DisplayError(Self.formRefusal)).line
                try await settings.interact(
                    .peoplePage(.refuseInvite),
                    calls: [
                        RecordedCall(
                            "inviteMember",
                            "member, account \(Self.email), sevenDays"
                        )
                    ]
                ) {
                    try settings.click(create, in: sheet)
                    try await settings.settled("the form to say why") {
                        try settings.says(why, in: sheet)
                    }
                } check: {
                    try settings.expectText("Invite a person", in: sheet)
                    let field = try settings.control(
                        "Dropbox email",
                        role: kAXTextFieldRole,
                        in: sheet
                    )
                    guard case .text(let typed) = field.value else {
                        Issue.record("the email field has no text")
                        return
                    }
                    #expect(typed == Self.email)
                }
                try settings.window.closeSheet {
                    try settings.click(
                        settings.control(
                            "Cancel",
                            role: kAXButtonRole,
                            in: sheet
                        ),
                        in: sheet
                    )
                }
                try await settings.settled("the form to close") {
                    settings.window.attachedSheet == nil
                }
                #expect(members.inviteReads.isEmpty)
            }
        }
    }

    @Test("Create invite sends the role and lifetime the person chose")
    func anInvitationAsksForTheChosenRoleAndLifetime() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let sheet = try await Self.openFilledForm(settings)
                for choice in ["Admin", "30 days"] {
                    try settings.click(
                        settings.control(
                            choice,
                            role: kAXRadioButtonRole,
                            in: sheet
                        ),
                        in: sheet
                    )
                    try await settings.settled()
                }
                let create = try settings.control(
                    "Create invite",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .peoplePage(.createInvite),
                    calls: Self.createCalls(
                        "admin, account \(Self.email), thirtyDays"
                    )
                ) {
                    try settings.click(create, in: sheet)
                    try await settings.settled("the code's sheet to open") {
                        try Self.showsTheMadeInvite(settings)
                    }
                } check: {
                    let shown = try Self.showsTheMadeInvite(settings)
                    #expect(shown)
                }
            }
        }
    }

    @Test("Use my key instead hides the key fields, and sends this Mac's key")
    func myKeyReplacesTheFieldsForTheirs() async throws {
        try await PeoplePageWindow.open { settings in
            let members = settings.app.handle.fakeSettings
            members.openInvite = Self.madeInvite
            try await settings.withKeyFocus {
                let sheet = try await PeoplePageWindow.openInviteForm(settings)
                @MainActor
                func press(_ title: String) async throws {
                    try settings.click(
                        settings.control(
                            title,
                            role: kAXButtonRole,
                            in: sheet
                        ),
                        in: sheet
                    )
                    try await settings.settled()
                }
                @MainActor
                func showsKeyFields() throws -> Bool {
                    try settings.nodes(in: sheet)
                        .contains { $0.controlName == "Access key ID" }
                }
                let fieldsAtFirst = try showsKeyFields()
                #expect(fieldsAtFirst)
                let mine = try settings.control(
                    "Use my key instead",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(.peoplePage(.useMyKey)) {
                    try settings.click(mine, in: sheet)
                } check: {
                    #expect(try !showsKeyFields())
                    try settings.expectLabel(
                        containing: "To remove them later",
                        in: sheet
                    )
                }
                let theirs = try settings.control(
                    "Use their own key instead",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(.peoplePage(.useTheirKey)) {
                    try settings.click(theirs, in: sheet)
                } check: {
                    let shown = try showsKeyFields()
                    #expect(shown)
                }
                try await press("Use my key instead")
                try await press("Create invite")
                #expect(
                    settings.screen.calls("inviteMember")
                        == ["member, held key, sevenDays"]
                )
            }
        }
    }
}
