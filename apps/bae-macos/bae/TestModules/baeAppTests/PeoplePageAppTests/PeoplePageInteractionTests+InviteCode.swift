import AppKit
import ApplicationServices
import BaeKit
import BaeKitViews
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

    @Test("Copy code copies the invite's code")
    func copyCodeCopiesTheInvitationsCode() async throws {
        var copied: [String] = []
        try await PeoplePageWindow.open(
            copyText: CopyTextAction {
                copied.append($0)
                return true
            }
        ) { settings in
            try await settings.withKeyFocus {
                let sheet = try await PeoplePageWindow.openInviteCode(settings)
                let copy = try settings.control(
                    "Copy code",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(.peoplePage(.copyInviteCode)) {
                    try settings.click(copy, in: sheet)
                } check: {
                    #expect(copied == ["INVI-TE0001"])
                }
            }
        }
    }

    @Test("Keep on the question closes it and cancels nothing")
    func keepingAnInvitationCancelsNothing() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let sheet = try await PeoplePageWindow.openInviteCode(settings)
                _ = try await PeoplePageWindow.askToCancel(settings, on: sheet)
                let keep = try settings.screen.button(
                    "Keep",
                    of: #require(sheet.attachedSheet)
                )
                try await settings.interact(.peoplePage(.keepInvite)) {
                    HostedInput.press(keep)
                    try await settings.settled("the question to close") {
                        sheet.attachedSheet == nil
                    }
                } check: {
                    #expect(settings.window.attachedSheet === sheet)
                }
            }
        }
    }

    @Test("Cancel invite asks first, then cancels once and closes the sheet")
    func aCancelledInvitationCloses() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let sheet = try await PeoplePageWindow.openInviteCode(settings)
                let cancel = try settings.control(
                    "Cancel invite",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(.peoplePage(.askToCancelInvite)) {
                    try settings.click(cancel, in: sheet)
                    try await settings.settled("the question to show") {
                        sheet.attachedSheet != nil
                    }
                } check: {
                    let question = try #require(sheet.attachedSheet)
                    try settings.expectLabel(
                        containing: "Cancel this invite?",
                        in: question
                    )
                    try settings.expectLabel(
                        containing: "sam@example.com will not be able to use "
                            + "this invite.",
                        in: question
                    )
                }
                let confirm = try settings.screen.button(
                    "Cancel invite",
                    of: #require(sheet.attachedSheet)
                )
                try await settings.interact(
                    .peoplePage(.cancelInvite),
                    calls: [
                        RecordedCall("cancelInvite", "invite-1"),
                        Self.inviteSyncEnd,
                    ]
                ) {
                    HostedInput.press(confirm)
                    try await settings.settled("the sheet to close") {
                        settings.window.attachedSheet == nil
                    }
                } check: {
                    #expect(settings.window.attachedSheet == nil)
                    #expect(!Self.readsTheInvite(settings))
                }
            }
        }
    }

    @Test("The sheet closes when its invite expires")
    func anExpiredInvitationCloses() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                _ = try await PeoplePageWindow.openInviteCode(settings)
                let members = settings.app.handle.fakeSettings
                try #require(members.inviteReads.last).read.values.deliver(nil)
                try await settings.settled("the sheet to close") {
                    settings.window.attachedSheet == nil
                }
                #expect(!Self.readsTheInvite(settings))
                #expect(
                    settings.screen.calls(Self.inviteSyncEnd.name).count == 1
                )
            }
        }
    }

    @Test("The sheet says the code waits for storage once the Mac is offline")
    func anOfflineComputerSaysTheCodeWaits() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                try await PeoplePageWindow.storeOnDropbox(settings)
                var invite = PeoplePageWindow.invite
                invite.shown = .granting
                let sheet = try await PeoplePageWindow.openInviteCode(
                    settings,
                    of: invite
                )
                let sharing = "Sharing the library with sam@example.com…"
                try settings.expectText(sharing, in: sheet)
                invite.shown = .waitingForStorage
                let members = settings.app.handle.fakeSettings
                try #require(members.inviteReads.last).read.values
                    .deliver(invite)
                let waits =
                    "The code shows here once this Mac is online and Dropbox "
                    + "has shared the library with sam@example.com."
                try await settings.settled("the sheet to say it waits") {
                    try settings.nodes(in: sheet)
                        .contains { $0.textWords == waits }
                }
                #expect(
                    try !settings.nodes(in: sheet)
                        .contains { $0.textWords == sharing }
                )
            }
        }
    }

    @Test("Closing the window with an invite's sheet open ends its reads")
    func aClosedWindowReleasesTheHold() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                _ = try await PeoplePageWindow.openInviteCode(settings)
            }
            settings.screen.closeAsTheApp()
            try await Wait.until {
                settings.screen.calls(Self.inviteSyncEnd.name).count == 1
                    && !Self.readsTheInvite(settings)
            }
        }
    }
}
