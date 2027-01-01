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
            role: .member,
            madeAt: Date(timeIntervalSince1970: 0),
            endsAt: Date(timeIntervalSince1970: 604_800),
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
                let sheet = try await PeoplePageWindow.openInviteCode(
                    settings,
                    of: Self.heldInvite
                )
                try settings.expectText(
                    localizedCoreString(Self.reason),
                    in: sheet
                )
                #expect(try !settings.says(Self.cause, in: sheet))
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
                    #expect(try settings.says(Self.cause, in: alert))
                }
            }
        }
    }

}
