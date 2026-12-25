import BaeKit
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI

/// This iPhone waiting to be added from another of the person's devices:
/// the code to check against the one that device shows, and the line it
/// waits on, with no Cancel, since the request may be sent. Until then, the
/// pairing's progress, as a restore's. Back leaves the screen, which ends
/// the pairing.
struct IosWelcomeAddThisDeviceWaiting: View {
    @CountsBody(IosWelcomeAddThisDeviceWaiting.self)
    private var countsBody

    let status: BridgeBootstrapStatus?
    let steps: LatestSource<BridgeBootstrapStep>?
    let cancellable: Bool
    let onCancel: () -> Void
    let onBack: () -> Void

    var body: some View {
        Group {
            if case .waitingForApproval(let confirmation) = status {
                IosScreen(Text("Add device"), back: Text("Back")) {
                    IosStep(
                        String(localized: "Check that your other device shows this code"),
                        text: String(localized: "Then add this device there.")
                    ) {
                        IosMatchCode(
                            confirmation,
                            waiting: Text("Waiting for your other device…")
                        )
                    }
                }
                .iosBack(onBack)
            }
            else {
                IosWelcomeAddCodeAdding(
                    status: status,
                    openSteps: nil,
                    steps: steps,
                    cancellable: cancellable,
                    onCancel: onCancel
                )
            }
        }
        .countsLayout(countsBody)
    }
}

/// A pairing that ended without letting this iPhone in, whether it was
/// declined, expired or closed on the other device: one step that says so
/// and what to do. OK returns to the welcome, as Back does.
struct IosWelcomeAddThisDeviceEnded: View {
    @CountsBody(IosWelcomeAddThisDeviceEnded.self)
    private var countsBody

    let onOK: () -> Void

    var body: some View {
        IosScreen(Text("Add device"), back: Text("Back")) {
            IosStep(
                String(localized: "This code has ended"),
                text: String(localized: "Open Add device on your other device for a new one."),
                top: true
            ) {
                IosButton(Text("OK"), large: true, action: onOK)
            }
        }
        .iosBack(onOK)
        .countsLayout(countsBody)
    }
}
