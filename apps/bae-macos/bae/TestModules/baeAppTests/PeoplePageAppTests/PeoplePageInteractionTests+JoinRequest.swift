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

/// Spec §5.6, *Dan joins*: an invite's request shows in a sheet over the
/// People and devices page, to approve, decline or close.
extension PeoplePageInteractionTests {
    /// The open invite once its person's request waits for a decision.
    private static var askingInvite: BridgeInvite {
        var invite = PeoplePageWindow.invite
        invite.shown = .code(
            code: "INVI-TE0001",
            progress: .deciding(
                request: FakeJoinRequest(
                    BridgeJoinRequestInfo(
                        invite: invite.id,
                        member: invite.member,
                        deviceName: "Sam's phone",
                        name: "Sam",
                        confirmation: "041 778"
                    )
                )
            )
        )
        return invite
    }

    /// Hands the page a request that waits and returns its sheet.
    private static func openRequest(_ settings: SettingsInteractionWindow)
        async throws -> NSWindow
    {
        try #require(
            settings.app.handle.fakeSettings.waitingRequestReads.last
        )
        .read.values.deliver(askingInvite)
        try await settings.settled("the request's sheet to open") {
            try settings.window.attachedSheet.map {
                try settings.nodes(in: $0)
                    .contains { $0.controlName == "Approve" }
            } ?? false
        }
        return try #require(settings.window.attachedSheet)
    }

    @Test("Close on a join request leaves it out, and sends no answer")
    func aClosedRequestIsToldToTheCaller() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let sheet = try await Self.openRequest(settings)
                let members = settings.app.handle.fakeSettings
                let close = try settings.control(
                    "Close",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(.peoplePage(.closeJoinRequest)) {
                    try settings.click(close, in: sheet)
                    try await settings.settled("the read to leave it out") {
                        members.waitingRequestReads.count == 2
                    }
                    try #require(members.waitingRequestReads.last).read.values
                        .deliver(nil)
                    try await settings.settled("the sheet to close") {
                        settings.window.attachedSheet == nil
                    }
                } check: {
                    #expect(
                        members.waitingRequestReads.map(\.closed)
                            == [[], [PeoplePageWindow.invite.id]]
                    )
                    #expect(settings.window.attachedSheet == nil)
                }
            }
        }
    }

    @Test("Decline sends one answer, and the request's sheet closes")
    func aDeclinedRequestSendsOneAnswer() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let sheet = try await Self.openRequest(settings)
                let decline = try settings.control(
                    "Decline",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .peoplePage(.declineJoinRequest),
                    calls: [
                        RecordedCall(
                            "declineJoinRequest",
                            PeoplePageWindow.invite.id
                        )
                    ]
                ) {
                    try settings.click(decline, in: sheet)
                    try await settings.settled("the sheet to close") {
                        settings.window.attachedSheet == nil
                    }
                } check: {
                    #expect(settings.window.attachedSheet == nil)
                }
            }
        }
    }

    @Test("Two presses of Approve send one approval, and the sheet closes")
    func aRequestApprovedOnceSendsOneAnswer() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let sheet = try await Self.openRequest(settings)
                let approve = try settings.control(
                    "Approve",
                    role: kAXButtonRole,
                    in: sheet
                )
                settings.app.line.hold(call: "approveJoinRequest")
                try await settings.interact(
                    .peoplePage(.approveJoinRequest),
                    calls: [
                        RecordedCall(
                            "approveJoinRequest",
                            PeoplePageWindow.invite.id
                        )
                    ]
                ) {
                    try settings.click(approve, in: sheet)
                    try await settings.settled("Approve to turn off") {
                        try
                            !settings.control(
                                "Approve",
                                role: kAXButtonRole,
                                in: sheet
                            )
                            .enabled
                    }
                    try settings.click(approve, in: sheet)
                    #expect(
                        settings.app.line.handOnHeld(call: "approveJoinRequest")
                    )
                    try await settings.settled("the sheet to close") {
                        settings.window.attachedSheet == nil
                    }
                } check: {
                    #expect(settings.window.attachedSheet == nil)
                }
            }
        }
    }
}
