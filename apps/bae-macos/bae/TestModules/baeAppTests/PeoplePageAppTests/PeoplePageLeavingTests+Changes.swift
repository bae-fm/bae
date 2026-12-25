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

/// The page's own changes, which go on after the person leaves it.
extension PeoplePageLeavingTests {
    @Test("A role change goes on after the pane closes, and its failure shows")
    func changingARoleGoesOnAfterThePaneCloses() async throws {
        try await PeoplePageWindow.openBen { settings in
            settings.app.handle.fakeSettings.memberRoleError.change {
                $0 = Self.refusal
            }
            try await settings.withKeyFocus {
                settings.app.line.hold(call: "setMemberRole")
                try settings.click(
                    settings.control("Make admin", role: kAXButtonRole)
                )
                try await settings.settled("the change to be asked for") {
                    !settings.screen.calls("setMemberRole").isEmpty
                }
                try await Self.goBack(to: "People and devices", settings)
                try await Self.goBack(to: "Library", settings)
                try await settings.interact(
                    .leaving(.failARoleChangeAfterLeavingThePeoplePane)
                ) {
                    #expect(
                        settings.app.line.handOnHeld(call: "setMemberRole")
                    )
                } check: {
                    try Self.expectRefusalAlert(settings)
                    let sheet = try #require(settings.window.attachedSheet)
                    try settings.expectLabel(
                        containing: "Role change failed",
                        in: sheet
                    )
                }
            }
        }
    }

    @Test(
        "Picture changes reach core one at a time, after leaving the pane too"
    )
    func pictureChangesKeepTheirOrder() async throws {
        try await PeoplePageWindow.open { settings in
            var people = PreviewData.members(
                reaching: PreviewData.previewStorage
            )
            people.own?.profile?.avatarVersion = "picture-1"
            settings.app.handle.fakeSettings.owePeople(people)
            try await settings.settled("Remove to show") {
                try settings.nodes().contains { $0.controlName == "Remove" }
            }
            try await settings.withKeyFocus {
                settings.app.line.hold(call: "setAvatar")
                try settings.click(
                    settings.control("Remove", role: kAXButtonRole)
                )
                try await settings.settled("the first to be asked for") {
                    !settings.screen.calls("setAvatar").isEmpty
                }
                try await Self.goBack(to: "Library", settings)
                try await Self.openPeople(settings)
                try settings.click(
                    settings.control("Remove", role: kAXButtonRole)
                )
                try await settings.settled()
                #expect(
                    settings.screen.calls("setAvatar").count == 1,
                    "The second change did not wait for the first"
                )
                try await settings.interact(
                    .leaving(.answerPictureChangesInTurn),
                    calls: [RecordedCall("setAvatar", "none")]
                ) {
                    #expect(settings.app.line.handOnHeld(call: "setAvatar"))
                    try await settings.settled("the second to follow") {
                        settings.screen.calls("setAvatar").count == 2
                    }
                    #expect(settings.app.line.handOnHeld(call: "setAvatar"))
                } check: {
                    #expect(settings.window.attachedSheet == nil)
                }
            }
        }
    }

    @Test("A cut-off that changed nothing says so after the pane closes")
    func confirmingACutOffGoesOnAfterThePaneCloses() async throws {
        try await PeoplePageWindow.openDevices { settings in
            let members = settings.app.handle.fakeSettings
            members.deviceRemoval = BridgeDeviceRemoval(
                instruction: .removeFromAppleAccount,
                offersCutOff: true
            )
            members.deviceCutOff = .deviceNotGone
            try await settings.withKeyFocus {
                let confirm = try await PeoplePageWindow.removeDeviceToItsStep(
                    settings
                )
                settings.app.line.hold(call: "confirmDeviceCutOff")
                HostedInput.press(confirm)
                try await settings.settled("the cut-off to be asked for") {
                    settings.window.attachedSheet == nil
                        && !settings.screen.calls("confirmDeviceCutOff").isEmpty
                }
                try await Self.goBack(to: "People and devices", settings)
                try await Self.goBack(to: "Library", settings)
                try await settings.interact(
                    .leaving(.refuseACutOffAfterLeavingThePeoplePane)
                ) {
                    #expect(
                        settings.app.line.handOnHeld(
                            call: "confirmDeviceCutOff"
                        )
                    )
                } check: {
                    let alert = try #require(
                        settings.window.attachedSheet,
                        "The refusal showed no alert"
                    )
                    try settings.expectLabel(
                        containing: "removal has not reached this Mac yet",
                        in: alert
                    )
                    _ = try settings.screen.button("Try again", of: alert)
                }
            }
        }
    }

    @Test("A role change that fails while its library closes shows on an alert")
    func aRoleChangeFailingDuringTheCloseShows() async throws {
        try await PeoplePageWindow.openBen(withMainWindow: true) { settings in
            let delegate = try #require(settings.delegate)
            settings.app.handle.fakeSettings.memberRoleError.change {
                $0 = Self.refusal
            }
            let close = DispatchSemaphore(value: 0)
            settings.app.handle.closeGate.change { $0 = close }
            try await settings.withKeyFocus {
                defer { close.signal() }
                settings.app.line.hold(call: "setMemberRole")
                try settings.click(
                    settings.control("Make admin", role: kAXButtonRole)
                )
                try await settings.settled("the change to be asked for") {
                    !settings.screen.calls("setMemberRole").isEmpty
                }
                let over = try await settings.screen.overBudget(
                    .leaving(.failARoleChangeAsTheLibraryCloses)
                ) {
                    delegate.closeLibrary()
                    #expect(
                        await SnapshotTestSupport.windowsHold {
                            (try? settings.nodes())?
                                .contains {
                                    $0.textWords == "No library loaded"
                                } == true
                        },
                        "The closing library's page stayed up"
                    )
                    #expect(
                        settings.app.line.handOnHeld(call: "setMemberRole")
                    )
                    #expect(
                        await SnapshotTestSupport.windowsHold {
                            settings.window.attachedSheet != nil
                        },
                        "The refusal showed no alert"
                    )
                    // The count ends once the library has closed.
                    close.signal()
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                #expect(settings.screen.calls("closeLibrary").count == 1)
                try Self.expectRefusalAlert(settings)
                let sheet = try #require(settings.window.attachedSheet)
                try settings.expectLabel(
                    containing: "Role change failed",
                    in: sheet
                )
            }
        }
    }

    @Test("A removal that ends after the pane closes still asks to cut off")
    func removingADeviceAsksAfterThePaneCloses() async throws {
        try await PeoplePageWindow.openDevices { settings in
            settings.app.handle.fakeSettings.deviceRemoval =
                BridgeDeviceRemoval(
                    instruction: .removeFromAppleAccount,
                    offersCutOff: true
                )
            try await settings.withKeyFocus {
                settings.app.line.hold(call: "removeDevice")
                HostedInput.press(
                    try await PeoplePageWindow.askToRemoveDevice(settings)
                )
                try await settings.settled("the removal to be asked for") {
                    settings.window.attachedSheet == nil
                        && !settings.screen.calls("removeDevice").isEmpty
                }
                try await Self.goBack(to: "People and devices", settings)
                try await Self.goBack(to: "Library", settings)
                try await settings.interact(
                    .leaving(.removeADeviceAfterLeavingThePeoplePane)
                ) {
                    #expect(
                        settings.app.line.handOnHeld(call: "removeDevice")
                    )
                } check: {
                    let step = try #require(
                        settings.window.attachedSheet,
                        "The removal showed no step"
                    )
                    _ = try settings.screen.button(
                        "I cut off this device",
                        of: step
                    )
                }
            }
        }
    }

    @Test("A removal that fails after the pane closes shows on an alert")
    func aRemovalFailingAfterThePaneClosesShowsInTheAlert() async throws {
        try await PeoplePageWindow.openDevices { settings in
            settings.app.handle.fakeSettings.removeDeviceError.change {
                $0 = Self.refusal
            }
            try await settings.withKeyFocus {
                settings.app.line.hold(call: "removeDevice")
                HostedInput.press(
                    try await PeoplePageWindow.askToRemoveDevice(settings)
                )
                try await settings.settled("the removal to be asked for") {
                    settings.window.attachedSheet == nil
                        && !settings.screen.calls("removeDevice").isEmpty
                }
                try await Self.goBack(to: "People and devices", settings)
                try await Self.goBack(to: "Library", settings)
                try await settings.interact(
                    .leaving(.failADeviceRemovalAfterLeavingThePeoplePane)
                ) {
                    #expect(
                        settings.app.line.handOnHeld(call: "removeDevice")
                    )
                } check: {
                    try Self.expectRefusalAlert(settings)
                    let alert = try #require(settings.window.attachedSheet)
                    try settings.expectLabel(
                        containing: "Removal failed",
                        in: alert
                    )
                }
            }
        }
    }

    @Test("A removal that fails on its page says so there, with Details")
    func aRemovalThatFailsOnThePageShowsThere() async throws {
        try await PeoplePageWindow.openDevices { settings in
            settings.app.handle.fakeSettings.removeDeviceError.change {
                $0 = Self.refusal
            }
            try await settings.withKeyFocus {
                let line = try #require(DisplayError(Self.refusal)).line
                HostedInput.press(
                    try await PeoplePageWindow.askToRemoveDevice(settings)
                )
                try await settings.settled("the page to say why") {
                    try settings.window.attachedSheet == nil
                        && settings.nodes().contains { $0.textWords == line }
                }
                _ = try settings.control("Details", role: kAXButtonRole)
                try settings.expectText("Phone")
                #expect(settings.screen.calls("removeDevice") == ["6"])
            }
        }
    }

    /// Presses the page's back button, which names the page it goes to, and
    /// returns once that page shows.
    private static func goBack(
        to page: String,
        _ settings: SettingsInteractionWindow
    ) async throws {
        let back = "Back to \(page)"
        try settings.click(settings.control(back, role: kAXButtonRole))
        try await settings.settled("\(page) to show") {
            try !settings.nodes().contains { $0.controlName == back }
        }
    }

    /// Opens People and devices from the Library page.
    private static func openPeople(_ settings: SettingsInteractionWindow)
        async throws
    {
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
    }
}
