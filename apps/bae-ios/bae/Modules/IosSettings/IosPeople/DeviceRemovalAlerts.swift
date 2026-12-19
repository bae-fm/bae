import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The alerts of removing a device: the question, with Remove in red; the
/// step left to do at the provider, which the device's own person confirms
/// with I cut off this device and another person's device only closes; and
/// why that confirmation changed nothing, with Retry.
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
            if let step = removal.step {
                alert(step)
            }
        }
        .countsLayout(countsBody)
    }

    private var isPresented: Binding<Bool> {
        Binding(get: { true }, set: { _ in removal.step = nil })
    }

    @ViewBuilder
    private func alert(_ step: DeviceRemoval.Step) -> some View {
        switch step {
        case .confirm(let device):
            IosAlert(
                Text("Remove this device?"),
                message: Text("\(device.name) loses access to this library."),
                isPresented: isPresented,
                buttons: [
                    IosAlertButton(Text("Cancel")),
                    IosAlertButton(Text("Remove"), destructive: true) { remove(device) },
                ]
            )
        case .cutOff(let cutOff):
            cutOffAlert(cutOff)
        case .retry(let device, let reason):
            retryAlert(device: device, reason: reason)
        }
    }

    @ViewBuilder
    private func cutOffAlert(_ cutOff: DeviceRemoval.CutOff) -> some View {
        if cutOff.offersCutOff {
            IosAlert(
                Text("bae will remove the device"),
                message: Text(verbatim: cutOff.instruction.text),
                isPresented: isPresented,
                buttons: [
                    IosAlertButton(Text("I cut off this device"), preferred: true) {
                        confirmCutOff(cutOff.device)
                    },
                    IosAlertButton(Text("Not yet")),
                ],
                stacked: true
            )
        }
        else {
            IosAlert(
                Text("bae will remove the device"),
                message: Text(verbatim: cutOff.instruction.text),
                isPresented: isPresented,
                buttons: [IosAlertButton(Text("Close"), preferred: true)]
            )
        }
    }

    @ViewBuilder
    private func retryAlert(device: UInt64, reason: BridgeDeviceCutOff) -> some View {
        let running = reason == .providerRequestRunning
        IosAlert(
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

    private func remove(_ device: BridgeActiveDevice) {
        messages.perform("remove a device") {
            let removed = try await sync.removeDevice(device.id)
            // With no step left, the question has already closed.
            if let instruction = removed.instruction {
                removal.step = .cutOff(
                    DeviceRemoval.CutOff(
                        device: device.id,
                        instruction: instruction,
                        offersCutOff: removed.offersCutOff
                    )
                )
            }
        }
    }

    private func confirmCutOff(_ device: UInt64) {
        messages.perform("confirm a device cut off") {
            switch try await sync.confirmDeviceCutOff(device) {
            case .confirmed: break
            case let reason: removal.step = .retry(device: device, reason: reason)
            }
        }
    }
}
