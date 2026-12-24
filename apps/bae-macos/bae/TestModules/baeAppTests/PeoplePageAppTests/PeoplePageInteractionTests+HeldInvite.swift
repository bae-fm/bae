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

/// An invite that sync holds. Spec §5.6: the invite says why where its code
/// would be, and *Details* opens the error behind the reason.
extension PeoplePageInteractionTests {
    private static let address = "sam@example.com"
    private static let reason = "core.pending.reason.storage"
    private static let cause = "the fixture's storage refused the request"

    private static var heldInvite: BridgeInvite {
        BridgeInvite(
            id: "invite-held",
            member: "member-held",
            label: address,
            labelInitials: "S",
            access: .providerAccount(email: address),
            shown: .granting,
            held: BridgePendingWait(
                reason: BridgePendingReason(
                    key: reason,
                    detail: cause,
                    causes: []
                )
            )
        )
    }

    @Test("Details on a held invite opens the error behind its reason")
    func heldInviteOpensItsErrorBehindDetails() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let sheet = try await Self.openHeldInvite(settings)
                try settings.expectText(
                    localizedCoreString(Self.reason),
                    in: sheet
                )
                #expect(try !Self.shows(Self.cause, settings, in: sheet))
                let details = try settings.control(
                    "Details",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .peoplePage(.showHeldInviteDetails)
                ) {
                    try settings.click(details, in: sheet)
                    try await settings.settled("the error to show") {
                        sheet.attachedSheet != nil
                    }
                } check: {
                    let alert = try #require(sheet.attachedSheet)
                    #expect(try Self.shows(Self.cause, settings, in: alert))
                }
            }
        }
    }

    /// Hands People the held invite and opens its sheet from its row.
    private static func openHeldInvite(_ settings: SettingsInteractionWindow)
        async throws -> NSWindow
    {
        let members = settings.app.handle.fakeSettings
        members.openInvite = heldInvite
        members.deliverInvites([heldInvite])
        try await settings.settled("the invite's row to show") {
            try settings.screen.element(startingWith: address, as: .button)
                != nil
        }
        try settings.click(
            #require(
                try settings.screen.element(
                    startingWith: address,
                    as: .button
                )
            )
        )
        try await settings.settled("the invite's sheet to open") {
            try settings.window.attachedSheet.map {
                try settings.nodes(in: $0)
                    .contains { $0.controlName == "Cancel invite" }
            } ?? false
        }
        return try #require(settings.window.attachedSheet)
    }

    private static func shows(
        _ words: String,
        _ settings: SettingsInteractionWindow,
        in window: NSWindow
    ) throws -> Bool {
        try settings.nodes(in: window)
            .contains { $0.textWords?.contains(words) == true }
    }
}
