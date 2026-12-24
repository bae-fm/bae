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
        try await PeoplePageWindow.openLibrary { settings in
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

    @Test("Invite… opens the invite sheet")
    func inviteOpensTheSheet() async throws {
        try await PeoplePageWindow.open { settings in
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
        try await PeoplePageWindow.open { settings in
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
        try await PeoplePageWindow.open { settings in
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

    @Test("Removed devices opens the list of them")
    func removedDevicesOpensTheList() async throws {
        try await PeoplePageWindow.openDevices { settings in
            let label = try #require(
                try settings.screen.element(
                    startingWith: "Removed devices",
                    as: .button
                )
            )
            try await settings.interact(.peoplePage(.openRemovedDevices)) {
                try settings.click(label)
                try await settings.settled("the removed devices to show") {
                    try settings.nodes()
                        .contains { $0.textWords == "Old phone" }
                }
            } check: {
                try settings.expectText("Old Mac")
            }
        }
    }

    @Test("Add device… asks core for a pairing and shows its sheet")
    func addDeviceShowsThePairing() async throws {
        try await PeoplePageWindow.open { settings in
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

    @Test("A failed read of the pairing takes the code's place, with Done")
    func failedReadTakesTheCodesPlace() async throws {
        let failure = BridgeError.Diagnostic(
            category: .database,
            detail: "The status could not be read"
        )
        let why = try #require(DisplayError(failure)).line
        let instruction = "Scan or enter the code on the new device."
        try await PeoplePageWindow.openDevices { settings in
            try await settings.withKeyFocus {
                try settings.click(
                    settings.control("Add device…", role: kAXButtonRole)
                )
                try await settings.settled("the sheet to open") {
                    settings.window.attachedSheet != nil
                }
                try await settings.settled()
                let sheet = try #require(settings.window.attachedSheet)
                try settings.expectText(instruction, in: sheet)

                settings.app.handle.fakeSettings.failAddDeviceStatus(failure)
                try await settings.settled("the sheet to say why") {
                    try settings.nodes(in: sheet)
                        .contains { $0.textWords == why }
                }
                let spoken = try settings.nodes(in: sheet)
                    .compactMap { $0.textWords ?? $0.controlName }
                #expect(!spoken.contains(instruction))
                _ = try settings.control(
                    "Done",
                    role: kAXButtonRole,
                    in: sheet
                )
            }
        }
    }
}
