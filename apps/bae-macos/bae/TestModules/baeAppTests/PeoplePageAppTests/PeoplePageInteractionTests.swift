import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import bae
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

    @Test("A failed read's Retry leaves once the people are read")
    func aFailedReadLeavesOnceThePeopleAreRead() async throws {
        try await PeoplePageWindow.openDevices { settings in
            let fake = settings.app.handle.fakeSettings
            fake.failPeople(PeoplePageWindow.readFailure)
            try await settings.settled("Retry to show") {
                try settings.nodes().contains { $0.controlName == "Retry" }
            }

            fake.owePeople(
                PreviewData.members(reaching: PreviewData.previewStorage)
            )
            try await settings.settled("Retry to leave") {
                try !settings.nodes().contains { $0.controlName == "Retry" }
            }
            try settings.expectText("Phone")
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

    @Test("Invite… with no recorded storage says something went wrong")
    func inviteWithNoRecordedStorageSaysSomethingWentWrong() async throws {
        try await PeoplePageWindow.open { settings in
            settings.app.handle.fakeSettings.deliverRecordedStorage(
                BridgeRecordedStorage(location: nil, access: nil)
            )
            try await settings.settled()
            try await settings.reveal("Invite…", role: kAXButtonRole)
            let invite = try settings.control("Invite…", role: kAXButtonRole)
            try await settings.interact(
                .peoplePage(.openInviteWithNoStorage)
            ) {
                try settings.click(invite)
                try await settings.settled("the failure to show") {
                    try settings.nodes()
                        .contains { $0.textWords == "Something went wrong." }
                }
            } check: {
                try settings.expectText("Something went wrong.")
                #expect(settings.window.attachedSheet == nil)
                #expect(
                    settings.app.reportedBugs.operations == ["Open an invite"]
                )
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

    @Test("This Mac is first in Your devices and has no menu to remove it")
    func thisComputerIsFirstAndHasNoRemoval() async throws {
        try await PeoplePageWindow.openDevices { settings in
            let nodes = try settings.nodes()
            let words = nodes.compactMap(\.textWords)
            let own = try #require(words.firstIndex(of: "This Mac"))
            let marked = try #require(words.firstIndex(of: "This device"))
            let other = try #require(words.firstIndex(of: "Phone"))
            #expect(own < marked && marked < other, "\(words)")

            // The one menu is on the other device's row.
            let menus = nodes.filter { $0.controlName == "More" }
            #expect(menus.count == 1)
            let menu = try #require(menus.first).center(in: settings.window)
            let phone = try #require(nodes.first { $0.textWords == "Phone" })
                .center(in: settings.window)
            let mac = try #require(nodes.first { $0.textWords == "This Mac" })
                .center(in: settings.window)
            #expect(abs(menu.y - phone.y) < abs(menu.y - mac.y))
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
}

extension PeoplePageInteractionTests {
    private static let scanInstruction =
        "Scan or enter the code on the new device."

    private static let pairingEnd = RecordedCall("endAddDevice", "1")

    /// Presses Add device… on Your devices and returns its sheet once the
    /// pairing's code shows on it.
    private static func openAddDevice(
        _ settings: SettingsInteractionWindow
    ) async throws -> NSWindow {
        try settings.click(
            settings.control("Add device…", role: kAXButtonRole)
        )
        try await settings.settled("the sheet to open") {
            settings.window.attachedSheet != nil
        }
        try await settings.settled()
        let sheet = try #require(settings.window.attachedSheet)
        try settings.expectText(scanInstruction, in: sheet)
        return sheet
    }

    /// Fails the read of the pairing's status, and returns the line `sheet`
    /// then shows in the code's place.
    private static func failStatusRead(
        _ settings: SettingsInteractionWindow,
        on sheet: NSWindow
    ) async throws -> String {
        let failure = BridgeError.Diagnostic(
            category: .database,
            detail: "The status could not be read"
        )
        let why = try #require(DisplayError(failure)).line
        settings.app.handle.fakeSettings.failAddDeviceStatus(failure, of: "1")
        try await settings.settled("the sheet to say why") {
            try settings.nodes(in: sheet).contains { $0.textWords == why }
        }
        return why
    }

    /// A new device's request, as a pairing's status gives it.
    private static func request(
        from deviceName: String,
        confirmation: String
    ) -> BridgeAddDeviceStatus {
        .waiting(
            request: FakeAddDeviceRequest(
                BridgeAddDeviceRequestInfo(
                    deviceName: deviceName,
                    confirmation: confirmation
                )
            )
        )
    }

    /// Chooses Add device… from the person's menu in the library's window and
    /// returns once its sheet is open there.
    private static func openAddDeviceInLibraryWindow(
        _ settings: SettingsInteractionWindow
    ) async throws -> NSWindow {
        let main = try #require(settings.main)
        try await settings.screen.focus(main)
        try settings.click(
            settings.control("Your menu", role: kAXPopUpButtonRole, in: main),
            in: main
        )
        try await OpenMenu.choose("Add device…")
        // The library's window has the keys, so the Settings sheet has none,
        // and `settled` would wait for it.
        try await Wait.untilLaidOut(#require(main.contentView)) {
            main.attachedSheet != nil
        }
        return try #require(main.attachedSheet)
    }

    @Test("Add on one of two sheets approves that sheet's device")
    func addAnswersTheRequestOfItsOwnSheet() async throws {
        try await PeoplePageWindow.openDevices(withMainWindow: true) {
            settings in
            let (sheet, other) = try await settings.withKeyFocus {
                let sheet = try await Self.openAddDevice(settings)
                let other = try await Self.openAddDeviceInLibraryWindow(
                    settings
                )
                return (sheet, other)
            }
            let fake = settings.app.handle.fakeSettings
            fake.deliverAddDeviceStatus(
                Self.request(from: "Tablet", confirmation: "041 778"),
                to: "1"
            )
            try await settings.settled("the first sheet to show its request") {
                try settings.nodes(in: sheet)
                    .contains { $0.controlName == "Add" }
            }
            fake.deliverAddDeviceStatus(
                Self.request(from: "Laptop", confirmation: "302 915"),
                to: "2"
            )
            try await settings.settled("the other sheet to show its request") {
                try settings.nodes(in: other)
                    .contains { $0.controlName == "Add" }
            }
            try settings.expectText("Tablet wants to join", in: sheet)
            try settings.expectText("041 778", in: sheet)
            try settings.expectText("Laptop wants to join", in: other)
            try settings.expectText("302 915", in: other)
            let add = try settings.control(
                "Add",
                role: kAXButtonRole,
                in: sheet
            )

            try await settings.interact(
                .peoplePage(.approveDevice),
                calls: [RecordedCall("approveAddDevice", "1")]
            ) {
                try settings.click(add, in: sheet)
                try await settings.settled("the sheet to add the device") {
                    try settings.nodes(in: sheet)
                        .contains { $0.textWords == "Adding Tablet…" }
                }
            } check: {
                try settings.expectText("Adding Tablet…", in: sheet)
                try settings.expectText("Laptop wants to join", in: other)
                _ = try settings.control(
                    "Add",
                    role: kAXButtonRole,
                    in: other
                )
            }
        }
    }

    @Test("A failed read of the pairing takes the code's place, with Done")
    func failedReadTakesTheCodesPlace() async throws {
        try await PeoplePageWindow.openDevices { settings in
            try await settings.withKeyFocus {
                let sheet = try await Self.openAddDevice(settings)
                _ = try await Self.failStatusRead(settings, on: sheet)
                let spoken = try settings.nodes(in: sheet)
                    .compactMap { $0.textWords ?? $0.controlName }
                #expect(!spoken.contains(Self.scanInstruction))
                _ = try settings.control(
                    "Done",
                    role: kAXButtonRole,
                    in: sheet
                )
            }
        }
    }

    @Test("Done on Add a device ends the pairing")
    func doneEndsThePairing() async throws {
        try await PeoplePageWindow.openDevices { settings in
            try await settings.withKeyFocus {
                let sheet = try await Self.openAddDevice(settings)
                let why = try await Self.failStatusRead(settings, on: sheet)
                let done = try settings.control(
                    "Done",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .peoplePage(.closeAddDevice),
                    calls: [Self.pairingEnd]
                ) {
                    try settings.window.closeSheet {
                        try settings.click(done, in: sheet)
                    }
                    try settings.expectText(why, in: sheet)
                    try await settings.settled("the sheet to close") {
                        settings.window.attachedSheet == nil
                    }
                } check: {
                    #expect(settings.window.attachedSheet == nil)
                }
            }
        }
    }

    @Test("Closing Add a device frees its sheet's window")
    func aClosedSheetsWindowIsFreed() async throws {
        try await PeoplePageWindow.openDevices { settings in
            try await settings.withKeyFocus {
                _ = try await Self.openAddDevice(settings)
                weak let released = autoreleasepool {
                    settings.window.attachedSheet
                }
                try autoreleasepool {
                    let sheet = try #require(released)
                    let done = try settings.control(
                        "Done",
                        role: kAXButtonRole,
                        in: sheet
                    )
                    try settings.click(done, in: sheet)
                }
                try await settings.settled("the sheet to close") {
                    settings.window.attachedSheet == nil
                }
                try await Wait.untilIdle(
                    before: ContinuousClock.now.advanced(by: .seconds(5)),
                    file: #filePath,
                    line: #line
                ) { released == nil }
            }
        }
    }

    @Test("Another Settings page closes Add a device after the layout")
    func anotherPageClosesAddADevice() async throws {
        try await PeoplePageWindow.openDevices { settings in
            try await settings.withKeyFocus {
                _ = try await Self.openAddDevice(settings)
                try settings.window.closeSheet {
                    settings.navigation.selectedPage = .about
                }
                try await settings.settled("the sheet to close") {
                    settings.window.attachedSheet == nil
                }
                #expect(settings.screen.calls("endAddDevice") == ["1"])
            }
        }
    }

    @Test("A closing library closes Add a device after the layout")
    func aClosingLibraryClosesAddADevice() async throws {
        try await PeoplePageWindow.openDevices(withMainWindow: true) {
            settings in
            try await settings.withKeyFocus {
                _ = try await Self.openAddDevice(settings)
                let delegate = try #require(settings.delegate)
                try settings.window.closeSheet {
                    delegate.prepareForLibraryShutdown()
                }
                try await settings.settled("the sheet to close") {
                    settings.window.attachedSheet == nil
                }
                #expect(settings.screen.calls("endAddDevice") == ["1"])
            }
        }
    }

    @Test("Another Settings page closes Remove's question after the layout")
    func anotherPageClosesTheRemoveQuestion() async throws {
        try await PeoplePageWindow.openBen { settings in
            try await settings.withKeyFocus {
                try settings.click(PeoplePageWindow.removeFromLibrary(settings))
                try await settings.settled("the question to show") {
                    settings.window.attachedSheet != nil
                }
                try settings.window.closeSheet {
                    settings.navigation.selectedPage = .about
                }
                try await settings.settled("the question to close") {
                    settings.window.attachedSheet == nil
                }
                #expect(settings.screen.calls("removeMember").isEmpty)
            }
        }
    }

    @Test("Escape on Add a device ends the pairing, as Done does")
    func escapeEndsThePairing() async throws {
        try await PeoplePageWindow.openDevices { settings in
            try await settings.withKeyFocus {
                let sheet = try await Self.openAddDevice(settings)
                try await settings.interact(
                    .peoplePage(.escapeAddDevice),
                    calls: [Self.pairingEnd]
                ) {
                    try settings.window.closeSheet {
                        try HostedInput.dispatch(.escape, in: sheet)
                    }
                    try settings.expectText(Self.scanInstruction, in: sheet)
                    try await settings.settled("the sheet to close") {
                        settings.window.attachedSheet == nil
                    }
                } check: {
                    #expect(settings.window.attachedSheet == nil)
                }
            }
        }
    }

    /// Delivers a new device's request to the first pairing and returns once
    /// `sheet` shows it.
    private static func showRequest(
        _ settings: SettingsInteractionWindow,
        on sheet: NSWindow
    ) async throws {
        settings.app.handle.fakeSettings.deliverAddDeviceStatus(
            request(from: "Tablet", confirmation: "041 778"),
            to: "1"
        )
        try await settings.settled("the sheet to show the request") {
            try settings.nodes(in: sheet).contains { $0.controlName == "Add" }
        }
    }

    @Test("Decline on a new device's request closes the sheet")
    func aDeclineClosesTheSheet() async throws {
        try await PeoplePageWindow.openDevices { settings in
            try await settings.withKeyFocus {
                let sheet = try await Self.openAddDevice(settings)
                try await Self.showRequest(settings, on: sheet)
                let decline = try settings.control(
                    "Decline",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .peoplePage(.declineDevice),
                    calls: [
                        RecordedCall("declineAddDevice", "1"), Self.pairingEnd,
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

    @Test("Decline does nothing while an approval of the request runs")
    func aDeclineWhileAnApprovalRunsSendsNothing() async throws {
        try await PeoplePageWindow.openDevices { settings in
            try await settings.withKeyFocus {
                let sheet = try await Self.openAddDevice(settings)
                try await Self.showRequest(settings, on: sheet)
                settings.app.line.hold(call: "approveAddDevice")
                try settings.click(
                    settings.control("Add", role: kAXButtonRole, in: sheet),
                    in: sheet
                )
                try await settings.settled("the approval to be asked for") {
                    !settings.screen.calls("approveAddDevice").isEmpty
                }
                let decline = try settings.control(
                    "Decline",
                    role: kAXButtonRole,
                    in: sheet
                )
                try settings.click(decline, in: sheet)
                try await settings.settled()
                #expect(
                    settings.app.line.handOnHeld(call: "approveAddDevice")
                )
                try await settings.settled("the sheet to add the device") {
                    try settings.nodes(in: sheet)
                        .contains { $0.textWords == "Adding Tablet…" }
                }
                #expect(settings.screen.calls("declineAddDevice").isEmpty)
            }
        }
    }

    @Test("Closing Settings with Add a device open ends the pairing once")
    func closingTheWindowEndsThePairing() async throws {
        try await PeoplePageWindow.openDevices(withMainWindow: true) {
            settings in
            try await settings.withKeyFocus {
                _ = try await Self.openAddDevice(settings)
            }
            // The app lets a closed window go, and its views with it. A closed
            // window draws no frames, so the wait reads the app after the
            // library window's frames.
            settings.window.close()
            settings.window.contentViewController = nil
            try await Wait.untilSettled(
                "the pairing to end",
                window: #require(settings.main),
                fake: settings.app.line
            ) {
                !settings.screen.calls("endAddDevice").isEmpty
            }
            #expect(settings.screen.calls("endAddDevice") == ["1"])
        }
    }

    @Test("Add device… after a code ended shows a new code")
    func theNextSheetStartsWithTheCode() async throws {
        let ended = "This code has ended"
        try await PeoplePageWindow.openDevices { settings in
            try await settings.withKeyFocus {
                let sheet = try await Self.openAddDevice(settings)
                settings.app.handle.fakeSettings.deliverAddDeviceStatus(
                    .ended(end: .expired),
                    to: "1"
                )
                try await settings.settled("the code to end") {
                    try settings.nodes(in: sheet)
                        .contains { $0.textWords == ended }
                }
                try settings.click(
                    settings.control("Done", role: kAXButtonRole, in: sheet),
                    in: sheet
                )
                try await settings.settled("the sheet to close") {
                    settings.window.attachedSheet == nil
                }

                let next = try await Self.openAddDevice(settings)

                #expect(
                    try !settings.nodes(in: next)
                        .contains { $0.textWords == ended }
                )
                _ = try settings.control(
                    "Copy code",
                    role: kAXButtonRole,
                    in: next
                )
            }
        }
    }

    private static let inviteSyncEnd = RecordedCall(
        "BridgeInviteScreenHold.release"
    )

    /// Whether the fake's read of the open invite's code is open. The read
    /// of the request that waits for a decision has the same name.
    private static func readsTheInvite(
        _ settings: SettingsInteractionWindow
    ) -> Bool {
        let read = RecordedCall(
            "OpenInviteSubscription",
            PeoplePageWindow.invite.id
        )
        return settings.app.line.openReads.contains { $0.subscription == read }
    }

    @Test("Done on an invite's code ends its read and its sync")
    func doneOnAnInviteEndsItsSync() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let sheet = try await PeoplePageWindow.openInviteCode(settings)
                try await settings.settled()
                #expect(Self.readsTheInvite(settings))
                #expect(
                    settings.screen.calls("holdInviteScreenSync").count == 1
                )
                let done = try settings.control(
                    "Done",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .peoplePage(.closeInviteCode),
                    calls: [Self.inviteSyncEnd]
                ) {
                    try settings.window.closeSheet {
                        try settings.click(done, in: sheet)
                    }
                    _ = try settings.control(
                        "Cancel invite",
                        role: kAXButtonRole,
                        in: sheet
                    )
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

    @Test("Escape on an invite's code ends its read and its sync")
    func escapeOnAnInviteEndsItsSync() async throws {
        try await PeoplePageWindow.open { settings in
            try await settings.withKeyFocus {
                let sheet = try await PeoplePageWindow.openInviteCode(settings)
                try await settings.interact(
                    .peoplePage(.escapeInviteCode),
                    calls: [Self.inviteSyncEnd]
                ) {
                    try settings.window.closeSheet {
                        try HostedInput.dispatch(.escape, in: sheet)
                    }
                    _ = try settings.control(
                        "Cancel invite",
                        role: kAXButtonRole,
                        in: sheet
                    )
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
}
