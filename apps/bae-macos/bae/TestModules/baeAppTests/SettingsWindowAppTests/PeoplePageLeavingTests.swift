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

/// Spec, §9, *Across the apps*: closing a sheet or a pane does not stop a
/// write the person started there, and a failure that arrives afterwards
/// shows in an alert.
@MainActor
@Suite("Writes left on the People and devices page", .serialized)
struct PeoplePageLeavingTests {
    private static let address = "sam@example.com"

    private static var invite: BridgeInvite {
        BridgeInvite(
            id: "invite-1",
            member: "member-3",
            label: address,
            labelInitials: "S",
            access: .providerAccount(email: address),
            shown: .code(code: "INVI-TE0001", progress: .waiting),
            held: nil
        )
    }

    /// The Library pane's read of the rating systems ends as the pane does.
    private static let libraryReadEnds = [
        RecordedCall("RatingSystemsSubscription.cancel"),
        RecordedCall("RatingSystemsSubscription.cancel"),
    ]

    private static let refusal = BridgeError.Diagnostic(
        category: .config,
        detail: "Test refusal"
    )

    @Test("An invite's cancel goes on after Done, and its failure shows")
    func cancellingGoesOnAfterDone() async throws {
        try await PeoplePageWindow.open { settings in
            let members = settings.app.handle.fakeSettings
            members.cancelInviteError.change { $0 = Self.refusal }
            members.openInvite = Self.invite
            members.deliverInvites([Self.invite])
            try await settings.settled("the invite's row to show") {
                try Self.inviteRow(settings) != nil
            }
            try await settings.withKeyFocus {
                let (sheet, confirm) = try await Self.askToCancel(settings)
                settings.app.line.hold(call: "cancelInvite")
                try await settings.interact(
                    .leaving(.closeInviteCodeWhileCancelling),
                    calls: [RecordedCall("cancelInvite", "invite-1")]
                ) {
                    HostedInput.press(confirm)
                    try await settings.settled("the cancel to be asked for") {
                        sheet.attachedSheet == nil
                            && !settings.screen.calls("cancelInvite").isEmpty
                    }
                    try settings.click(
                        settings.control(
                            "Done",
                            role: kAXButtonRole,
                            in: sheet
                        ),
                        in: sheet
                    )
                    try await settings.settled("the sheet to close") {
                        settings.window.attachedSheet == nil
                    }
                    #expect(
                        settings.app.line.handOnHeld(call: "cancelInvite"),
                        "Closing the sheet ended the cancel"
                    )
                } check: {
                    try Self.expectRefusalAlert(
                        settings,
                        after: "Could not cancel the invite: "
                    )
                }
            }
        }
    }

    @Test("An invite's creation goes on after the pane closes")
    func invitingGoesOnAfterThePaneCloses() async throws {
        try await PeoplePageWindow.open(withMainWindow: true) { settings in
            settings.app.handle.fakeSettings.inviteError.change {
                $0 = Self.refusal
            }
            try await settings.withKeyFocus {
                try settings.click(
                    settings.control("Invite…", role: kAXButtonRole)
                )
                try await settings.settled("the form to open") {
                    settings.window.attachedSheet != nil
                }
                let sheet = try #require(settings.window.attachedSheet)
                try settings.click(
                    settings.control(
                        "Use my key instead",
                        role: kAXButtonRole,
                        in: sheet
                    ),
                    in: sheet
                )
                try await settings.settled()
                let create = try settings.control(
                    "Create invite",
                    role: kAXButtonRole,
                    in: sheet
                )
                settings.app.line.hold(call: "inviteMember")
                try await settings.interact(
                    .leaving(.leavePeoplePaneWhileInviting),
                    calls: [RecordedCall("inviteMember", "member, sevenDays")]
                        + Self.libraryReadEnds
                ) {
                    try settings.click(create, in: sheet)
                    try await settings.settled("the invite to be asked for") {
                        !settings.screen.calls("inviteMember").isEmpty
                    }
                    #expect(
                        try
                            !settings.control(
                                "Cancel",
                                role: kAXButtonRole,
                                in: sheet
                            )
                            .enabled
                    )
                    try await Self.leaveThePane(settings)
                    #expect(
                        settings.app.line.handOnHeld(call: "inviteMember"),
                        "Leaving the pane ended the invite's creation"
                    )
                } check: {
                    try Self.expectRefusalAlert(settings)
                }
            }
        }
    }

    @Test("A rename goes on after the pane closes")
    func renamingGoesOnAfterThePaneCloses() async throws {
        try await PeoplePageWindow.open(withMainWindow: true) { settings in
            settings.app.handle.fakeSettings.renameProfileError.change {
                $0 = Self.refusal
            }
            try await settings.withKeyFocus {
                try settings.click(
                    settings.control("Change…", role: kAXButtonRole)
                )
                try await settings.settled("the sheet to open") {
                    settings.window.attachedSheet != nil
                }
                let sheet = try #require(settings.window.attachedSheet)
                try settings.type(
                    "Ana Lee",
                    into: settings.control(
                        "Name",
                        role: kAXTextFieldRole,
                        in: sheet
                    ),
                    in: sheet
                )
                let save = try settings.control(
                    "Save",
                    role: kAXButtonRole,
                    in: sheet
                )
                settings.app.line.hold(call: "renameProfile")
                try await settings.interact(
                    .leaving(.leavePeoplePaneWhileRenaming),
                    calls: [RecordedCall("renameProfile", "Ana Lee")]
                        + Self.libraryReadEnds
                ) {
                    try settings.click(save, in: sheet)
                    try await settings.settled("the rename to be asked for") {
                        !settings.screen.calls("renameProfile").isEmpty
                    }
                    #expect(
                        try
                            !settings.control(
                                "Cancel",
                                role: kAXButtonRole,
                                in: sheet
                            )
                            .enabled
                    )
                    try await Self.leaveThePane(settings)
                    #expect(
                        settings.app.line.handOnHeld(call: "renameProfile"),
                        "Leaving the pane ended the rename"
                    )
                } check: {
                    try Self.expectRefusalAlert(settings)
                }
            }
        }
    }
}

extension PeoplePageLeavingTests {
    /// Opens the invite's sheet and its question whether to cancel, and
    /// returns the sheet and the question's button that cancels.
    private static func askToCancel(_ settings: SettingsInteractionWindow)
        async throws -> (NSWindow, NSButton)
    {
        try settings.click(#require(try inviteRow(settings)))
        try await settings.settled("the invite's sheet to open") {
            try settings.window.attachedSheet.map {
                try settings.nodes(in: $0)
                    .contains { $0.controlName == "Cancel invite" }
            } ?? false
        }
        let sheet = try #require(settings.window.attachedSheet)
        try settings.click(
            settings.control(
                "Cancel invite",
                role: kAXButtonRole,
                in: sheet
            ),
            in: sheet
        )
        try await settings.settled("the question to show") {
            sheet.attachedSheet != nil
        }
        let question = try #require(sheet.attachedSheet)
        let confirm = try settings.screen.button(
            "Cancel invite",
            of: question
        )
        return (sheet, confirm)
    }

    private static func inviteRow(_ settings: SettingsInteractionWindow) throws
        -> AccessibilityTree.Node?
    {
        try settings.screen.element(startingWith: address, as: .button)
    }

    /// Shows the Subsonic pane from the library's window, as the person does
    /// while a sheet covers the sidebar: the Activity button, then the button
    /// of its panel's Subsonic line.
    private static func leaveThePane(_ settings: SettingsInteractionWindow)
        async throws
    {
        let main = try #require(settings.main)
        try settings.click(
            settings.control("Activity", role: kAXButtonRole, in: main),
            in: main
        )
        // The click gives the library's window the keys, so the Settings
        // sheet holds none until the panel's button shows Settings again,
        // and `settled` would wait for it.
        try await Wait.untilLaidOut(#require(main.contentView)) {
            main.childWindows?.isEmpty == false
        }
        let panel = try #require(main.childWindows?.first)
        try await SnapshotTestSupport.settle(#require(panel.contentView))
        try settings.click(
            settings.control(
                "Open Subsonic settings",
                role: kAXButtonRole,
                in: panel
            ),
            in: panel
        )
        try await settings.settled("the Subsonic pane to show") {
            settings.window.attachedSheet == nil
        }
    }

    /// The app's alert is over the window and says core's line after `words`.
    private static func expectRefusalAlert(
        _ settings: SettingsInteractionWindow,
        after words: String = ""
    ) throws {
        let alert = try #require(
            settings.window.attachedSheet,
            "The failure showed no alert"
        )
        try settings.expectLabel(
            containing: words + (try #require(DisplayError(refusal))).line,
            in: alert
        )
    }
}
