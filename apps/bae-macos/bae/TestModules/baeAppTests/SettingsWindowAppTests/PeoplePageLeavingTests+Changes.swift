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
                let confirm = try await Self.removeDeviceToItsStep(settings)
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
                }
            }
        }
    }

    /// Removes the other device from Your devices, and returns the button of
    /// the step that shows which confirms that it was cut off.
    private static func removeDeviceToItsStep(
        _ settings: SettingsInteractionWindow
    ) async throws -> NSButton {
        try settings.click(
            settings.control("More", role: kAXPopUpButtonRole)
        )
        try OpenMenu.press("Remove…")
        try await settings.settled("the question to show") {
            settings.window.attachedSheet != nil
        }
        let question = try #require(settings.window.attachedSheet)
        HostedInput.press(
            try settings.screen.button("Remove", of: question)
        )
        try await settings.settled("the step to show") {
            try settings.window.attachedSheet.map {
                try settings.nodes(in: $0)
                    .contains { $0.controlName == "I cut off this device" }
            } ?? false
        }
        let step = try #require(settings.window.attachedSheet)
        return try settings.screen.button("I cut off this device", of: step)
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
}
