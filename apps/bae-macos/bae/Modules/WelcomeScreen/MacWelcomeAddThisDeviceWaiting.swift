import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// This device waiting to be added from another of the person's devices: the
/// number to check against the one that device shows, and the line it waits
/// on, with no Cancel, since the request may be sent. Until the request is
/// sent, the progress of connecting, with Cancel while the pairing can be
/// cancelled.
struct MacWelcomeAddThisDeviceWaiting: View {
    @CountsBody(MacWelcomeAddThisDeviceWaiting.self)
    private var countsBody

    let status: BridgeBootstrapStatus?
    let steps: LatestSource<BridgeBootstrapStep>?
    let cancellable: Bool
    let onCancel: () -> Void

    var body: some View {
        Group {
            if case .waitingForApproval(let confirmation) = status {
                MacStep(
                    String(
                        localized:
                            "Check that your other device shows this code"
                    ),
                    text: String(localized: "Then add this device there.")
                ) {
                    MacMatchCode(
                        code: confirmation,
                        waiting: String(
                            localized: "Waiting for your other device…"
                        )
                    )
                }
            }
            else {
                MacWelcomeAddCodeAdding(
                    openSteps: nil,
                    steps: steps,
                    status: status,
                    cancellable: cancellable,
                    onCancel: onCancel
                )
            }
        }
        .countsLayout(countsBody)
    }
}
