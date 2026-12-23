import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The question of removing a device, with Remove in red. The step that a
/// removal leaves at the provider is the session's message
/// (`DeviceCutOffAlert`), which shows after the person left this page too.
struct DeviceRemovalAlerts: View {
    @CountsBody(DeviceRemovalAlerts.self)
    private var countsBody

    let removal: DeviceRemoval

    @Environment(Sync.self)
    private var sync
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        Group {
            if let device = removal.asked {
                IosAlert(
                    Text("Remove this device?"),
                    message: Text("\(device.name) loses access to this library."),
                    isPresented: isPresented,
                    buttons: [
                        IosAlertButton(Text("Cancel")),
                        IosAlertButton(Text("Remove"), destructive: true) { remove(device) },
                    ]
                )
            }
        }
        .countsLayout(countsBody)
    }

    private var isPresented: Binding<Bool> {
        Binding(get: { true }, set: { _ in removal.asked = nil })
    }

    private func remove(_ device: BridgeActiveDevice) {
        messages.perform("remove a device") {
            // With no step left, the question has already closed.
            if let step = try await sync.removeDeviceLeavingStep(device.id) {
                messages.show(step)
            }
        }
    }
}

/// The alert of a removed device's cut-off: the step left to do at the
/// provider, which the device's own person confirms with I cut off this
/// device and another person's device only closes; or why that confirmation
/// changed nothing, with Retry.
public struct DeviceCutOffAlert: View {
    @CountsBody(DeviceCutOffAlert.self)
    private var countsBody

    private let step: DeviceCutOffStep
    private let isPresented: Binding<Bool>

    @Environment(Sync.self)
    private var sync
    @Environment(SessionMessages.self)
    private var messages

    public init(_ step: DeviceCutOffStep, isPresented: Binding<Bool>) {
        self.step = step
        self.isPresented = isPresented
    }

    public var body: some View {
        Group {
            switch step {
            case .provider(let device, let instruction, true):
                IosAlert(
                    Text("bae will remove the device"),
                    message: Text(verbatim: instruction.text),
                    isPresented: isPresented,
                    buttons: [
                        IosAlertButton(Text("I cut off this device"), preferred: true) {
                            confirmCutOff(device)
                        },
                        IosAlertButton(Text("Not yet")),
                    ],
                    stacked: true
                )
            case .provider(_, let instruction, false):
                IosAlert(
                    Text("bae will remove the device"),
                    message: Text(verbatim: instruction.text),
                    isPresented: isPresented,
                    buttons: [IosAlertButton(Text("Close"), preferred: true)]
                )
            case .retry(let device, let reason):
                retryAlert(device: device, reason: reason)
            }
        }
        .countsLayout(countsBody)
    }

    private func retryAlert(device: UInt64, reason: DeviceCutOffRefusal) -> some View {
        let running = reason == .providerRequestRunning
        return IosAlert(
            running
                ? Text("This device is still syncing with the cloud")
                : Text("The removal has not reached this device yet"),
            message: running
                ? Text("Wait for the sync to end.") : Text("Try again after the next sync."),
            isPresented: isPresented,
            buttons: [
                IosAlertButton(running ? Text("Cancel") : Text("Not yet")),
                IosAlertButton(Text("Retry"), preferred: true) { confirmCutOff(device) },
            ]
        )
    }

    private func confirmCutOff(_ device: UInt64) {
        messages.perform("confirm a device cut off") {
            if let step = try await sync.confirmDeviceCutOffLeavingStep(device) {
                messages.show(step)
            }
        }
    }
}
