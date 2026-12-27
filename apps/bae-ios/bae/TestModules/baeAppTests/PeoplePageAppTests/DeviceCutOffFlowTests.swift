import BaeKit
import FakeCore
import IosServices
import XCTest

@testable import baeAppTestSupport

/// The step a removed device leaves at the provider, over a fake core.
///
/// Spec, §5.6 *Cutting off a lost device*.
@MainActor
final class DeviceCutOffFlowTests: PeopleScreenTestCase {
    private typealias Fixture = PeopleFlowFixture

    private static let signOut = BridgeProviderSignOut.removeAppAccess(provider: .dropbox)
    private static let step = "bae will remove the device"
    private static let notReached = "The removal has not reached this device yet"

    /// Chooses Remove… for `device` and confirms, which leaves the step at
    /// the provider asking.
    private func removeDevice(
        _ device: String,
        on people: PeopleScreenRun,
        offersCutOff: Bool
    ) async throws {
        people.settings.deviceRemoval = BridgeDeviceRemoval(
            instruction: Self.signOut,
            offersCutOff: offersCutOff
        )
        let screen = people.screen
        try await screen.tap(.button("Options for \(device)"))
        try await screen.settledTap(.button("Remove…"))
        try await screen.settledTap(.button("Remove"))
        _ = try await screen.element(.text(Self.step))
        _ = try await screen.element(.text(Self.signOut.text))
    }

    private func openOwnStep() async throws -> PeopleScreenRun {
        let people = try await open(.devices(adding: false), showing: .button("Add device"))
        try await removeDevice(Fixture.otherDevice, on: people, offersCutOff: true)
        return people
    }

    /// The message that asks to retry, after core refused with `reason`.
    private func openRetry(_ reason: BridgeDeviceCutOff) async throws -> PeopleScreenRun {
        let people = try await openOwnStep()
        people.settings.deviceCutOff = reason
        try await people.screen.settledTap(.button("I cut off this device"))
        _ = try await people.screen.element(.button("Retry"))
        return people
    }

    private func confirmations(_ people: PeopleScreenRun) -> Int {
        people.calls.filter { $0 == RecordedCall("confirmDeviceCutOff", "2") }.count
    }

    func testARemovalThatEndsAfterLeavingThePageStillAsks() async throws {
        let people = try await open(.devices(adding: false), showing: .button("Add device"))
        people.settings.deviceRemoval = BridgeDeviceRemoval(
            instruction: Self.signOut,
            offersCutOff: true
        )
        let screen = people.screen
        try await screen.tap(.button("Options for \(Fixture.otherDevice)"))
        try await screen.settledTap(.button("Remove…"))
        people.library.line.hold(call: "removeDevice")
        let remove = try await screen.element(.button("Remove"))
        let over = try await screen.performing(
            .people(.leavePageWhileRemovingADevice),
            settling: "the step at the provider to show"
        ) {
            try await screen.activate(remove)
            try await screen.untilSettled("the removal to be asked for") {
                people.calls.contains(RecordedCall("removeDevice", "2"))
            }
            let back = try await screen.element(.button("Albums"))
            try await screen.activate(back)
            try await screen.untilSettled("the devices page to close")
            XCTAssertTrue(
                people.library.line.handOnHeld(call: "removeDevice"),
                "Leaving the page ended the removal"
            )
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await screen.element(.text(Self.step))
        _ = try await screen.element(.button("I cut off this device"))
    }

    func testICutOffThisDeviceConfirmsTheStep() async throws {
        let people = try await openOwnStep()
        try await people.screen.checkWork(
            .people(.confirmCutOff),
            activating: .button("I cut off this device")
        )
        XCTAssertEqual(confirmations(people), 1)
        try await people.screen.gone(.text(Self.step))
    }

    func testICutOffThisDeviceBeforeTheRemovalSyncsAsksToRetry() async throws {
        let people = try await openOwnStep()
        people.settings.deviceCutOff = .deviceNotGone
        try await people.screen.checkWork(
            .people(.confirmCutOffTooEarly),
            activating: .button("I cut off this device")
        )
        _ = try await people.screen.element(.text(Self.notReached))
        _ = try await people.screen.element(.text("Try again after the next sync."))
        _ = try await people.screen.element(.button("Retry"))
        _ = try await people.screen.element(.button("Not yet"))
    }

    func testICutOffThisDeviceWhileItSyncsSaysToWait() async throws {
        let people = try await openOwnStep()
        people.settings.deviceCutOff = .providerRequestRunning
        try await people.screen.checkWork(
            .people(.confirmCutOffWhileSyncing),
            activating: .button("I cut off this device")
        )
        _ = try await people.screen.element(.text("This device is still syncing with the cloud"))
        _ = try await people.screen.element(.text("Wait for the sync to end."))
        _ = try await people.screen.element(.button("Retry"))
        _ = try await people.screen.element(.button("Cancel"))
    }

    func testNotYetClosesTheStep() async throws {
        let people = try await openOwnStep()
        try await people.screen.checkWork(.people(.putOffCutOff), activating: .button("Not yet"))
        XCTAssertEqual(confirmations(people), 0)
        try await people.screen.gone(.text(Self.step))
    }

    func testRetryAfterTheRemovalSyncsConfirmsTheStep() async throws {
        let people = try await openRetry(.deviceNotGone)
        people.settings.deviceCutOff = .confirmed
        try await people.screen.checkWork(.people(.retryCutOff), activating: .button("Retry"))
        XCTAssertEqual(confirmations(people), 2)
        try await people.screen.gone(.text(Self.notReached))
    }

    func testNotYetClosesTheRetry() async throws {
        let people = try await openRetry(.deviceNotGone)
        try await people.screen.checkWork(
            .people(.putOffCutOffRetry),
            activating: .button("Not yet")
        )
        XCTAssertEqual(confirmations(people), 1)
        try await people.screen.gone(.text(Self.notReached))
    }

    func testCloseClosesTheStepOfAnotherPersonsDevice() async throws {
        var view = Fixture.view()
        view.others[0].membership.activeDevices[0].canRemove = true
        let people = try await open(
            .person(id: "member-2"),
            showing: .button("Options for Kitchen phone"),
            view: view
        )
        try await removeDevice("Kitchen phone", on: people, offersCutOff: false)
        try await people.screen.untilSettled()
        try await people.screen.checkWork(.people(.closeProviderStep), activating: .button("Close"))
        try await people.screen.gone(.text(Self.step))
    }
}
