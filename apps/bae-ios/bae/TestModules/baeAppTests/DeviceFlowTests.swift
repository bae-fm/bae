import BaeKit
import FakeCore
import IosServices
import XCTest

@testable import baeAppTestSupport

/// Your devices, Add a device and removing a device, over a fake core.
///
/// Spec, §5.6 *Adding a device by pairing* and *Removing a device*.
@MainActor
final class DeviceFlowTests: PeopleScreenTestCase {
    private typealias Fixture = PeopleFlowFixture

    func testAddDeviceInThePersonsMenuOpensAddADevice() async throws {
        let people = try await open(nil, showing: .button("Your menu"))
        let screen = people.screen
        try await screen.tap(.button("Your menu"))
        try await screen.checkWork(.people(.addDeviceFromMenu), activating: .button("Add device"))
        _ = try await screen.element(.text("Scan or enter the code on the new device."))
        XCTAssertTrue(people.calls.contains(RecordedCall("addDevice")))
    }

    func testDevicesOpensYourDevices() async throws {
        let people = try await openPeople()
        let screen = people.screen
        try await screen.checkWork(.people(.openDevices), activating: .button(starting: "Devices"))
        _ = try await screen.element(.text("This device"))
        _ = try await screen.element(.button("Options for \(Fixture.otherDevice)"))
        _ = try await screen.element(.button("Add device"))
    }

    private func openDevices() async throws -> PeopleScreenRun {
        try await open(.devices(adding: false), showing: .button("Add device"))
    }

    func testRemovedDevicesOpensTheirList() async throws {
        let people = try await openDevices()
        try await people.screen.checkWork(
            .people(.showRemovedDevices),
            activating: .button(starting: "Removed device")
        )
        _ = try await people.screen.element(.text("Old tablet"))
    }

    func testAddDeviceShowsTheCode() async throws {
        let people = try await openDevices()
        try await people.screen.checkWork(.people(.addDevice), activating: .button("Add device"))
        _ = try await people.screen.element(.text("Scan or enter the code on the new device."))
    }

    /// Your devices with Add a device open and a new device's request asking.
    private func openPairingRequest() async throws -> PeopleScreenRun {
        let people = try await openDevices()
        try await people.screen.settledTap(.button("Add device"))
        people.settings.deliverAddDeviceStatus(request(), to: "1")
        _ = try await people.screen.element(.button("Add"))
        try await people.screen.untilSettled()
        return people
    }

    private func request() -> BridgeAddDeviceStatus {
        .waiting(
            request: FakeAddDeviceRequest(
                BridgeAddDeviceRequestInfo(deviceName: "Den tablet", confirmation: "041 778")
            )
        )
    }

    func testAFailedReadPutsTheSheetInTheRequestsPlaceUntilItReadsAgain() async throws {
        let people = try await openPairingRequest()
        let screen = people.screen
        let failure = BridgeError.Diagnostic(
            category: .database,
            detail: "The status could not be read"
        )

        people.settings.failAddDeviceStatus(failure, of: "1")
        _ = try await screen.element(.text(try XCTUnwrap(DisplayError(failure)).line))
        _ = try await screen.element(.button("Done"))
        try await screen.gone(.button("Add"))
        try await screen.untilSettled()

        people.settings.deliverAddDeviceStatus(request(), to: "1")
        _ = try await screen.element(.button("Add"))
        try await screen.gone(.button("Done"))
        try await screen.untilSettled()
        XCTAssertFalse(people.calls.contains(RecordedCall("endAddDevice", "1")))
    }

    func testDetailsOnAFailedPairingReadShowsWhy() async throws {
        let people = try await openDevices()
        let screen = people.screen
        try await screen.settledTap(.button("Add device"))
        people.settings.failAddDeviceStatus(
            BridgeError.Diagnostic(category: .database, detail: "The status could not be read"),
            of: "1"
        )
        _ = try await screen.element(.button("Details"))
        try await screen.untilSettled()

        try await screen.checkWork(
            .people(.showAddDeviceFailureDetails),
            activating: .button("Details")
        )

        _ = try await screen.element(.any(containing: "The status could not be read"))
    }

    func testAddOnANewDevicesRequestApprovesIt() async throws {
        let people = try await openPairingRequest()
        try await people.screen.checkWork(.people(.approveDevice), activating: .button("Add"))
        XCTAssertTrue(people.calls.contains(RecordedCall("approveAddDevice", "1")))
        _ = try await people.screen.element(.text("Adding Den tablet…"))
    }

    func testDeclineOnANewDevicesRequestDeclinesIt() async throws {
        let people = try await openPairingRequest()
        try await people.screen.checkWork(.people(.declineDevice), activating: .button("Decline"))
        XCTAssertTrue(people.calls.contains(RecordedCall("declineAddDevice", "1")))
        try await people.screen.gone(.button("Decline"))
    }

    func testRemoveInADevicesMenuAsksFirst() async throws {
        let people = try await openDevices()
        let screen = people.screen
        try await screen.tap(.button("Options for \(Fixture.otherDevice)"))
        try await screen.checkWork(.people(.askToRemoveDevice), activating: .button("Remove…"))
        _ = try await screen.element(.text("Remove this device?"))
        XCTAssertFalse(people.calls.contains(RecordedCall("removeDevice", "2")))
    }

    func testCancelInTheQuestionKeepsTheDevice() async throws {
        let people = try await openDevices()
        let screen = people.screen
        try await screen.tap(.button("Options for \(Fixture.otherDevice)"))
        try await screen.settledTap(.button("Remove…"))
        try await screen.checkWork(.people(.keepDevice), activating: .button("Cancel"))
        try await screen.gone(.button("Cancel"))
        XCTAssertFalse(people.calls.contains(RecordedCall("removeDevice", "2")))
    }

    func testDoneOnAddADeviceEndsThePairing() async throws {
        let people = try await openDevices()
        let screen = people.screen
        try await screen.settledTap(.button("Add device"))
        try await screen.checkWork(.people(.closeAddDevice), activating: .button("Done"))
        XCTAssertTrue(people.calls.contains(RecordedCall("endAddDevice", "1")))
        try await screen.gone(.button("Done"))
    }

    func testConfirmingTheRemovalRemovesTheDevice() async throws {
        let people = try await openDevices()
        let screen = people.screen
        try await screen.tap(.button("Options for \(Fixture.otherDevice)"))
        try await screen.settledTap(.button("Remove…"))
        try await screen.checkWork(.people(.removeDevice), activating: .button("Remove"))
        XCTAssertTrue(people.calls.contains(RecordedCall("removeDevice", "2")))
        try await screen.gone(.button("Options for \(Fixture.otherDevice)"))
    }
}
