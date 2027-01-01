import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI

/// A join running. While it waits for approval, a step that says whom to
/// tell the code to, over the code and the line it waits on: no date, no
/// countdown and no Cancel, since its request may be sent. In every other
/// state, the library's name over what the join is doing, with Cancel while
/// it can be cancelled. While the computer that keeps the library does not
/// answer, a notice under either says so, and the join keeps trying. Back
/// leaves the screen, and the join goes on at bae's next start.
struct IosWelcomeJoinWaiting: View {
    @CountsBody(IosWelcomeJoinWaiting.self)
    private var countsBody

    let invite: BridgeInviteInfo
    let status: BridgeBootstrapStatus?
    let steps: LatestSource<BridgeBootstrapStep>?
    let error: DisplayError?
    /// Why the computer that keeps the library is not reached now.
    var unreached: ComputerUnreached?
    let cancellable: Bool
    let onCancel: () -> Void
    let onBack: () -> Void

    var body: some View {
        IosScreen(Text("Join library"), back: Text("Back")) {
            if case .waitingForApproval(let confirmation) = status {
                IosStep(String(localized: "Tell \(invite.inviter) this code")) {
                    IosMatchCode(
                        confirmation,
                        waiting: Text("Waiting for \(invite.inviter) to let you in…")
                    )
                    unreachedNotice
                }
            }
            else {
                IosStep(invite.libraryName) {
                    RunningLines(status: status, openSteps: nil, steps: steps)
                    if let error {
                        IosNotice(Text(verbatim: error.line), tone: .danger, look: .quiet)
                    }
                    unreachedNotice
                    if cancellable {
                        IosButton(Text("Cancel"), kind: .tinted, action: onCancel)
                    }
                }
            }
        }
        .iosBack(onBack)
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var unreachedNotice: some View {
        if let unreached {
            IosWelcomeUnreachedNotice(unreached: unreached, keepsTrying: true)
        }
    }
}

/// A join that ended without letting this iPhone in, whether the invite was
/// declined, cancelled or expired, or the device that made it is gone: one
/// step that says so and whom to ask for a new one. OK returns to the
/// welcome, as Back does.
struct IosWelcomeJoinEnded: View {
    @CountsBody(IosWelcomeJoinEnded.self)
    private var countsBody

    let inviter: String
    let onOK: () -> Void

    var body: some View {
        IosScreen(Text("Join library"), back: Text("Back")) {
            IosStep(
                String(localized: "This invite has ended"),
                text: String(localized: "Ask \(inviter) for a new one."),
                top: true
            ) {
                IosButton(Text("OK"), large: true, action: onOK)
            }
        }
        .iosBack(onOK)
        .countsLayout(countsBody)
    }
}
