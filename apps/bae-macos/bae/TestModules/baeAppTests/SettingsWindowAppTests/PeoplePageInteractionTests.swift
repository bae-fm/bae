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

/// Spec, §5.6, *People and devices*: the Library pane's People and devices
/// page shows the person whose device this is, the other people and the
/// devices, and an admin changes them from there.
@MainActor
@Suite("People and devices interactions", .serialized)
struct PeoplePageInteractionTests {
    @Test("Clicking People and devices opens the page with its people")
    func opensThePage() async throws {
        try await Self.openLibrary { settings in
            let row = try #require(
                try settings.screen.element(
                    startingWith: "People and devices",
                    as: .button
                )
            )
            try await settings.interact(.peoplePage(.openPeopleAndDevices)) {
                try settings.click(row)
                try await settings.settled("the page to open") {
                    try settings.nodes().contains { $0.textWords == "People" }
                }
            } check: {
                try settings.expectLabel(containing: "Ben")
            }
        }
    }

    @Test("Change… opens the rename sheet on the person's name")
    func changeOpensTheRenameSheet() async throws {
        try await Self.open { settings in
            try await settings.withKeyFocus {
                let change = try settings.control(
                    "Change…",
                    role: kAXButtonRole
                )
                try await settings.interact(.peoplePage(.openRenameProfile)) {
                    try settings.click(change)
                    try await settings.settled("the sheet to open") {
                        settings.window.attachedSheet != nil
                    }
                } check: {
                    let sheet = try #require(settings.window.attachedSheet)
                    try settings.expectText(
                        "Everyone in the library sees this name.",
                        in: sheet
                    )
                }
            }
        }
    }

    @Test("Invite… opens the invite sheet")
    func inviteOpensTheSheet() async throws {
        try await Self.open { settings in
            try await settings.reveal("Invite…", role: kAXButtonRole)
            try await settings.withKeyFocus {
                let invite = try settings.control(
                    "Invite…",
                    role: kAXButtonRole
                )
                try await settings.interact(.peoplePage(.openInviteSheet)) {
                    try settings.click(invite)
                    try await settings.settled("the sheet to open") {
                        settings.window.attachedSheet != nil
                    }
                } check: {
                    let sheet = try #require(settings.window.attachedSheet)
                    try settings.expectText("Invite a person", in: sheet)
                    _ = try settings.control(
                        "Create invite",
                        role: kAXButtonRole,
                        in: sheet
                    )
                }
            }
        }
    }

    @Test("A person's row opens their page, with the role change")
    func personRowOpensTheirPage() async throws {
        try await Self.open { settings in
            let row = try #require(
                try settings.screen.element(startingWith: "Ben", as: .button)
            )
            try await settings.interact(.peoplePage(.openPerson)) {
                try settings.click(row)
                try await settings.settled("the person's page to open") {
                    try settings.nodes()
                        .contains {
                            $0.controlName == "Make admin"
                        }
                }
            } check: {
                _ = try settings.control("Make admin", role: kAXButtonRole)
            }
        }
    }

    @Test("The Devices row opens the person's devices")
    func devicesRowOpensTheDevices() async throws {
        try await Self.open { settings in
            let row = try #require(
                try settings.screen.element(
                    startingWith: "Devices",
                    as: .button
                )
            )
            try await settings.interact(.peoplePage(.openDevices)) {
                try settings.click(row)
                try await settings.settled("the devices to show") {
                    try settings.nodes()
                        .contains {
                            $0.controlName == "Add device…"
                        }
                }
            } check: {
                try settings.expectText("This device")
            }
        }
    }

    @Test("Add device… asks core for a pairing and shows its sheet")
    func addDeviceShowsThePairing() async throws {
        try await Self.open { settings in
            try await settings.withKeyFocus {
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
                        .contains {
                            $0.controlName == "Add device…"
                        }
                }
                let add = try settings.control(
                    "Add device…",
                    role: kAXButtonRole
                )
                try await settings.interact(
                    .peoplePage(.openAddDevice),
                    calls: [RecordedCall("addDevice")]
                ) {
                    try settings.click(add)
                    try await settings.settled("the sheet to open") {
                        settings.window.attachedSheet != nil
                    }
                } check: {
                    let sheet = try #require(settings.window.attachedSheet)
                    try settings.expectText(
                        "Scan or enter the code on the new device.",
                        in: sheet
                    )
                }
            }
        }
    }

    /// The Library pane of a synced library with two people, before the
    /// People and devices page opens.
    private static func openLibrary(
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await SettingsInteractionWindow.open(
            .library,
            seed: .withStorage(.fakeS3()),
            restoreCode: .fake,
            prepare: { app in
                app.handle.fakeSettings.deliverPeople(
                    PreviewData.members(reaching: PreviewData.previewStorage)
                )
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
    private static func open(
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await openLibrary { settings in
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
}
