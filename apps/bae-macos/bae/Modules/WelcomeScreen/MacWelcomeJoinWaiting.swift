import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// A join running. While it waits for approval, a step that says whom to tell
/// the code to, over the confirmation number and the line it waits on; no
/// date, no countdown, and no Cancel, since its request may be sent. In every
/// other state the library's name over what the join is doing, with Cancel
/// until the request may have been sent. While the computer that keeps the
/// library does not answer, the step stays and a notice under it says so.
struct MacWelcomeJoinWaiting: View {
    @CountsBody(MacWelcomeJoinWaiting.self)
    private var countsBody

    let invite: BridgeInviteInfo
    let status: BridgeBootstrapStatus?
    let steps: LatestSource<BridgeBootstrapStep>?
    let error: DisplayError?
    /// Why the computer that keeps the library is not reached now.
    var unreached: ComputerUnreached?
    let cancellable: Bool
    let onCancel: () -> Void

    var body: some View {
        Group {
            if case .waitingForApproval(let confirmation) = status {
                MacStep(String(localized: "Tell \(invite.inviter) this code")) {
                    VStack(spacing: ThemeSpace.section) {
                        MacMatchCode(
                            code: confirmation,
                            waiting: String(
                                localized:
                                    "Waiting for \(invite.inviter) to let you in…"
                            )
                        )
                        unreachedNotice
                    }
                }
            }
            else {
                MacStep(invite.libraryName) {
                    VStack(spacing: ThemeSpace.section) {
                        if let status {
                            MacProgressContainer(steps: steps) {
                                BootstrapStatusView(status: status)
                            }
                        }
                        if let error {
                            MacNotice(error: error)
                        }
                        unreachedNotice
                        if cancellable {
                            MacStepActions {
                                MacButton("Cancel", action: onCancel)
                            }
                        }
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var unreachedNotice: some View {
        if let unreached {
            MacWelcomeUnreachedNotice(
                unreached: unreached,
                keepsTrying: true,
                isCentered: true
            )
        }
    }
}
