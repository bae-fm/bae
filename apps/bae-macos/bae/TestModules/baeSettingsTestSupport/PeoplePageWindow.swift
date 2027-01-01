import AppKit
import ApplicationServices
import BaeKit
import BaeKitViews
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The Library pane of a synced library over a fake core, with the person
/// whose Mac this is, an admin, and one other person, Ben, a member: the
/// People and devices page and its subpages open from it.
@MainActor
enum PeoplePageWindow {
    /// A failed read of the people, which another read can get past.
    static let readFailure = BridgeError.Diagnostic(
        category: .network,
        detail: "Fixture failure"
    )

    /// The Library pane, before the People and devices page opens. With
    /// `withMainWindow`, the library's window opens beside it and its Activity
    /// button lists the Subsonic server as not running. With
    /// `peopleFailure`, reading the people fails with it.
    static func openLibrary(
        withMainWindow: Bool = false,
        peopleFailure: BridgeError? = nil,
        copyText: CopyTextAction = CopyTextAction { _ in true },
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await SettingsInteractionWindow.open(
            .library,
            seed: .withStorage(.fakeS3()),
            restoreCode: .fake,
            copyText: copyText,
            withMainWindow: withMainWindow,
            prepare: { app in
                if withMainWindow {
                    app.handle.fakeSettings.oweSubsonic(
                        BridgeSubsonicView(
                            status: .notRunning(
                                causes: [.portTaken],
                                tone: .warning
                            ),
                            networks: [],
                            passwordSaved: false
                        )
                    )
                }
                app.handle.fakeSettings.owePeople(
                    PreviewData.members(reaching: PreviewData.previewStorage)
                )
                if let peopleFailure {
                    app.handle.fakeSettings.failPeople(peopleFailure)
                }
                app.handle.fakeSettings.deliverMembership(
                    BridgeMembership(members: [], selfIsAdmin: true)
                )
                app.handle.deliverSyncStatus(.fakeSynced())
            },
            body: { settings in
                try await settings.settled("People and devices to show") {
                    try settings.screen.element(
                        startingWith: "People and devices",
                        as: .button
                    )
                        != nil
                }
                try await body(settings)
            }
        )
    }

    /// The People and devices page.
    static func open(
        withMainWindow: Bool = false,
        copyText: CopyTextAction = CopyTextAction { _ in true },
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await openLibrary(
            withMainWindow: withMainWindow,
            copyText: copyText
        ) { settings in
            try settings.click(
                #require(
                    try settings.screen.element(
                        startingWith: "People and devices",
                        as: .button
                    )
                )
            )
            try await settings.settled("the page to open") {
                try settings.nodes().contains { $0.textWords == "People" }
            }
            try await body(settings)
        }
    }

    /// Your devices, the page of the person's own devices.
    static func openDevices(
        withMainWindow: Bool = false,
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await open(withMainWindow: withMainWindow) { settings in
            try settings.click(
                #require(
                    try settings.screen.element(
                        startingWith: "Devices",
                        as: .button
                    )
                )
            )
            try await settings.settled("the devices to show") {
                try settings.nodes()
                    .contains { $0.controlName == "Add device…" }
            }
            try await body(settings)
        }
    }

    /// An open invite for sam@example.com.
    static var invite: BridgeInvite {
        let address = "sam@example.com"
        return BridgeInvite(
            id: "invite-1",
            member: "member-3",
            label: address,
            labelInitials: "S",
            role: .member,
            madeAt: Date(timeIntervalSince1970: 0),
            endsAt: Date(timeIntervalSince1970: 604_800),
            access: .providerAccount(email: address),
            shown: .code(code: "INVI-TE0001", progress: .waiting),
            held: nil
        )
    }

    /// Gives the open page `invite`, clicks its row and returns the sheet
    /// of its code once it shows the invite. The row of an invite that names
    /// nobody starts with `title`.
    static func openInviteCode(
        _ settings: SettingsInteractionWindow,
        of invite: BridgeInvite = invite,
        titled title: String? = nil
    ) async throws -> NSWindow {
        let row = try await listInvite(settings, invite, titled: title)
        try settings.click(row)
        try await settings.settled("the invite's sheet to open") {
            try settings.window.attachedSheet.map {
                try settings.nodes(in: $0)
                    .contains { $0.controlName == "Cancel invite" }
            } ?? false
        }
        return try #require(settings.window.attachedSheet)
    }

    /// Gives the open page `invite`, whose reads answer it, and returns its
    /// row once it shows. The row of an invite that names nobody starts with
    /// `title`.
    static func listInvite(
        _ settings: SettingsInteractionWindow,
        _ invite: BridgeInvite = invite,
        titled title: String? = nil
    ) async throws -> AccessibilityTree.Node {
        let members = settings.app.handle.fakeSettings
        members.openInvite = invite
        members.deliverInvites([invite])
        let label = try #require(title ?? invite.label)
        func row() throws -> AccessibilityTree.Node? {
            try settings.screen.element(
                startingWith: label,
                as: .button
            )
        }
        try await settings.settled("the invite's row to show") {
            try row() != nil
        }
        return try #require(try row())
    }

    /// Asks to cancel the invite whose code `sheet` shows, and returns the
    /// question's button that cancels it.
    static func askToCancel(
        _ settings: SettingsInteractionWindow,
        on sheet: NSWindow
    ) async throws -> NSButton {
        try settings.click(
            settings.control(
                "Cancel invite",
                role: kAXButtonRole,
                in: sheet
            ),
            in: sheet
        )
        let question = try await settings.screen.openSheet(over: sheet)
        return try settings.screen.button("Cancel invite", of: question)
    }

    /// Gives the open page a library that a Dropbox folder stores, whose
    /// invites are for an account's email.
    static func storeOnDropbox(
        _ settings: SettingsInteractionWindow
    ) async throws {
        settings.app.handle.fakeSettings.deliverRecordedStorage(
            BridgeRecordedStorage(
                location: PreviewData.previewDropboxStorage,
                access: nil
            )
        )
        try await settings.settled()
    }

    /// Opens the form of a new invite and returns its sheet.
    static func openInviteForm(
        _ settings: SettingsInteractionWindow
    ) async throws -> NSWindow {
        try await settings.reveal("Invite…", role: kAXButtonRole)
        try settings.click(
            settings.control("Invite…", role: kAXButtonRole)
        )
        return try await settings.screen.openSheet()
    }

    /// Ben's page, which an admin opens from the people.
    static func openBen(
        withMainWindow: Bool = false,
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await open(withMainWindow: withMainWindow) { settings in
            try settings.click(
                #require(
                    try settings.screen.element(
                        startingWith: "Ben",
                        as: .button
                    )
                )
            )
            try await settings.settled("Ben's page to open") {
                try settings.nodes().contains { $0.controlName == "Make admin" }
            }
            try await body(settings)
        }
    }

    /// Asks to remove the other device on Your devices, and returns the
    /// question's Remove button.
    static func askToRemoveDevice(
        _ settings: SettingsInteractionWindow
    ) async throws -> NSButton {
        try settings.click(
            settings.control("More", role: kAXPopUpButtonRole)
        )
        try OpenMenu.press("Remove…")
        let question = try await settings.screen.openSheet()
        return try settings.screen.button("Remove", of: question)
    }

    /// Removes the other device from Your devices, and returns the button of
    /// the step that shows which confirms that it was cut off.
    static func removeDeviceToItsStep(
        _ settings: SettingsInteractionWindow
    ) async throws -> NSButton {
        HostedInput.press(try await askToRemoveDevice(settings))
        try await settings.settled("the step to show") {
            try settings.window.attachedSheet.map {
                try settings.nodes(in: $0)
                    .contains { $0.controlName == "I cut off this device" }
            } ?? false
        }
        let step = try #require(settings.window.attachedSheet)
        return try settings.screen.button("I cut off this device", of: step)
    }

    /// Ben's page's Remove from library… row.
    static func removeFromLibrary(
        _ settings: SettingsInteractionWindow
    ) throws -> AccessibilityTree.Node {
        try #require(
            try settings.screen.element(
                startingWith: "Remove from library",
                as: .button
            )
        )
    }
}
