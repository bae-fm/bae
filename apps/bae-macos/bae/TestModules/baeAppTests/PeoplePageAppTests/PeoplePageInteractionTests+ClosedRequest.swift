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

/// A join request that the person closed. Spec §5.6: the request opens again
/// from its invite's row.
extension PeoplePageInteractionTests {
    private static let address = "dan@example.com"

    private static var decidingInvite: BridgeInvite {
        BridgeInvite(
            id: "invite-deciding",
            member: "member-4",
            label: address,
            labelInitials: "D",
            access: .providerAccount(email: address),
            shown: .code(
                code: "INVI-TE0002",
                progress: .deciding(
                    request: FakeJoinRequest(
                        BridgeJoinRequestInfo(
                            invite: "invite-deciding",
                            member: "member-4",
                            deviceName: "Dan's Mac",
                            name: "Dan",
                            confirmation: "302 915"
                        )
                    )
                )
            ),
            held: nil
        )
    }

    @Test("A closed join request opens again from its row")
    func aClosedRequestOpensAgainFromItsRow() async throws {
        let invite = Self.decidingInvite
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let fake = settings.app.handle.fakeSettings
                fake.waitingInvite.change { $0 = invite }
                fake.deliverInvites([invite])
                try await settings.settled("the invite to be listed") {
                    try settings.screen.element(
                        startingWith: Self.address,
                        as: .button
                    )
                        != nil
                }
                fake.waitingRequestReads.last?.read.values.deliver(invite)
                try await settings.settled("the request to show") {
                    settings.window.attachedSheet != nil
                }
                let first = try #require(settings.window.attachedSheet)
                try settings.expectText("Dan wants to join", in: first)
                try settings.click(
                    settings.control("Close", role: kAXButtonRole, in: first),
                    in: first
                )
                try await settings.settled("the request to close") {
                    settings.window.attachedSheet == nil
                }
                let row = try #require(
                    try settings.screen.element(
                        startingWith: Self.address,
                        as: .button
                    )
                )
                try await settings.interact(
                    .peoplePage(.openClosedRequest)
                ) {
                    try settings.click(row)
                    try await settings.settled("the request to open") {
                        settings.window.attachedSheet != nil
                    }
                } check: {
                    let sheet = try #require(settings.window.attachedSheet)
                    try settings.expectText("Dan wants to join", in: sheet)
                    #expect(
                        settings.screen.calls("approveJoinRequest").isEmpty
                    )
                }
            }
        }
    }
}
