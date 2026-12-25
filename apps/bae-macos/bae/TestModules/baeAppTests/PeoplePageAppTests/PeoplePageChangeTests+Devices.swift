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

/// Spec, §5.6, *People and devices*: removing one of the person's devices asks
/// first, and confirming that the person cut it off can be tried again.
extension PeoplePageChangeTests {
    @Test("Remove… in a device's menu asks before it removes the device")
    func removeDeviceAsksFirst() async throws {
        try await PeoplePageWindow.openDevices { settings in
            try await settings.withKeyFocus {
                let more = try Self.moreMenu(settings)
                try await settings.interact(.peoplePage(.askToRemoveDevice)) {
                    try settings.click(more)
                    try OpenMenu.press("Remove…")
                    try await settings.settled("the question to show") {
                        settings.window.attachedSheet != nil
                    }
                } check: {
                    let question = try #require(settings.window.attachedSheet)
                    try settings.expectText("Remove Phone?", in: question)
                }
            }
        }
    }

    @Test("Remove on the question removes the device from the list")
    func removeOnTheQuestionRemovesTheDevice() async throws {
        try await PeoplePageWindow.openDevices { settings in
            try await settings.withKeyFocus {
                try settings.click(Self.moreMenu(settings))
                try OpenMenu.press("Remove…")
                try await settings.settled("the question to show") {
                    settings.window.attachedSheet != nil
                }
                let question = try #require(settings.window.attachedSheet)
                let remove = try settings.screen.button("Remove", of: question)
                try await settings.interact(
                    .peoplePage(.removeDevice),
                    calls: [RecordedCall("removeDevice", "6")]
                ) {
                    HostedInput.press(remove)
                    try await settings.settled("the question to close") {
                        settings.window.attachedSheet == nil
                    }
                } check: {
                    let nodes = try settings.nodes()
                    #expect(!nodes.contains { $0.textWords == "Phone" })
                }
            }
        }
    }

    @Test("Try again confirms again after core said a request still runs")
    func retryConfirmsAgainAfterARunningRequest() async throws {
        try await Self.tryAgain(
            after: .providerRequestRunning,
            saying: "This device is still syncing with the cloud"
        )
    }

    @Test("Try again confirms again after core said the removal has not synced")
    func retryConfirmsAgainBeforeTheRemovalHasSynced() async throws {
        try await Self.tryAgain(
            after: .deviceNotGone,
            saying: "This device’s removal has not reached this Mac yet"
        )
    }

    /// Removes Phone, says that it was cut off, which core answers with
    /// `refusal`, and presses Try again on the alert titled `title`.
    private static func tryAgain(
        after refusal: BridgeDeviceCutOff,
        saying title: String
    ) async throws {
        try await PeoplePageWindow.openDevices { settings in
            let members = settings.app.handle.fakeSettings
            members.deviceRemoval = BridgeDeviceRemoval(
                instruction: .removeFromAppleAccount,
                offersCutOff: true
            )
            members.deviceCutOff = refusal
            try await settings.withKeyFocus {
                HostedInput.press(
                    try await PeoplePageWindow.removeDeviceToItsStep(settings)
                )
                let shows = {
                    try settings.window.attachedSheet.map {
                        try settings.nodes(in: $0)
                            .contains { $0.textWords == title }
                    } ?? false
                }
                try await settings.settled("the refusal to show") {
                    try shows()
                }
                let again = try settings.screen.button(
                    "Try again",
                    of: try #require(settings.window.attachedSheet)
                )
                try await settings.interact(
                    .peoplePage(.retryCutOffConfirmation),
                    calls: [RecordedCall("confirmDeviceCutOff", "6")]
                ) {
                    HostedInput.press(again)
                    try await settings.settled("the next refusal to show") {
                        try settings.screen.calls("confirmDeviceCutOff").count
                            == 2 && shows()
                    }
                } check: {
                    #expect(
                        settings.screen.calls("confirmDeviceCutOff")
                            == ["6", "6"]
                    )
                }
            }
        }
    }

    /// The menu button of Your devices' one device that can go.
    private static func moreMenu(_ settings: SettingsInteractionWindow) throws
        -> AccessibilityTree.Node
    {
        try settings.control("More", role: kAXPopUpButtonRole)
    }
}
