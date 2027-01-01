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
/// cancelled. While the computer that keeps the library does not answer, the
/// number stays and a notice under it says so.
struct MacWelcomeAddThisDeviceWaiting: View {
    @CountsBody(MacWelcomeAddThisDeviceWaiting.self)
    private var countsBody

    let status: BridgeBootstrapStatus?
    let steps: LatestSource<BridgeBootstrapStep>?
    /// Why the computer that keeps the library is not reached now.
    var unreached: ComputerUnreached?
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
                    VStack(spacing: ThemeSpace.section) {
                        MacMatchCode(
                            code: confirmation,
                            waiting: String(
                                localized: "Waiting for your other device…"
                            )
                        )
                        if let unreached {
                            MacWelcomeUnreachedNotice(
                                unreached: unreached,
                                keepsTrying: true
                            )
                        }
                    }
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
