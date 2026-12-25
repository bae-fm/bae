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

/// Spec §5.6, *Open invites*: the sheet of one of this device's open invites.
extension PeoplePageInteractionTests {
    private static let refusal = BridgeError.Diagnostic(
        category: .config,
        detail: "Test refusal"
    )

    /// The line core has for `refusal`.
    private static func refusalLine() throws -> String {
        try #require(DisplayError(refusal)).line
    }

    /// How many of the labels in `window` are `words`.
    private static func lines(
        _ words: String,
        _ settings: SettingsInteractionWindow,
        in window: NSWindow
    ) throws -> Int {
        try settings.nodes(in: window).filter { $0.textWords == words }.count
    }

    @Test("A failed read of the invite says why, with no Cancel invite")
    func aFailedReadShowsInTheSheet() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let row = try await PeoplePageWindow.listInvite(settings)
                settings.app.handle.fakeSettings.inviteReadError.change {
                    $0 = Self.refusal
                }
                let why = try Self.refusalLine()
                try await settings.interact(
                    .peoplePage(.openUnreadableInvite),
                    calls: [RecordedCall("holdInviteScreenSync")]
                ) {
                    try settings.click(row)
                    try await settings.settled("the sheet to say why") {
                        try settings.window.attachedSheet.map {
                            try settings.nodes(in: $0)
                                .contains { $0.textWords == why }
                        } ?? false
                    }
                } check: {
                    let sheet = try #require(settings.window.attachedSheet)
                    try settings.expectText(why, in: sheet)
                    #expect(
                        try !settings.nodes(in: sheet)
                            .contains { $0.controlName == "Cancel invite" }
                    )
                    _ = try settings.control(
                        "Done",
                        role: kAXButtonRole,
                        in: sheet
                    )
                }
            }
        }
    }

    @Test("A failed Cancel invite shows beside a failed read, with no alert")
    func aFailedCallShowsBesideAFailedRead() async throws {
        try await PeoplePageWindow.open { settings in
            let members = settings.app.handle.fakeSettings
            members.cancelInviteError.change { $0 = Self.refusal }
            try await settings.withKeyFocus {
                let sheet = try await PeoplePageWindow.openInviteCode(settings)
                let confirm = try await PeoplePageWindow.askToCancel(
                    settings,
                    on: sheet
                )
                let why = try Self.refusalLine()
                settings.app.line.hold(call: "cancelInvite")
                try await settings.interact(
                    .peoplePage(.failCancelAndReadOfInvite),
                    calls: [RecordedCall("cancelInvite", "invite-1")]
                ) {
                    HostedInput.press(confirm)
                    try await settings.settled("the cancel to be asked for") {
                        sheet.attachedSheet == nil
                            && !settings.screen.calls("cancelInvite").isEmpty
                    }
                    try #require(members.inviteReads.last).read.values
                        .fail(Self.refusal)
                    try await settings.settled("the sheet to say why") {
                        try settings.nodes(in: sheet)
                            .contains { $0.textWords == why }
                    }
                    #expect(
                        settings.app.line.handOnHeld(call: "cancelInvite")
                    )
                    try await settings.settled("the failed cancel to show") {
                        try Self.lines(why, settings, in: sheet) == 2
                    }
                } check: {
                    let shown = try Self.lines(why, settings, in: sheet)
                    #expect(shown == 2)
                    #expect(sheet.attachedSheet == nil)
                    #expect(settings.window.attachedSheet === sheet)
                }
            }
        }
    }
}
