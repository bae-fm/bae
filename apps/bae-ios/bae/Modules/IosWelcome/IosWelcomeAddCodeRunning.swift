import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// The code's attempt while it runs, which takes the whole screen: a join's
/// or a pairing's wait for approval, or a restore's progress. It reads where
/// the attempt stands and whether it can be cancelled, so that a new state
/// from core runs this view's body and not the body of the screen around it.
/// Back on a join's or a pairing's screen calls `onBack`.
struct IosWelcomeAddCodeRunning: View {
    @CountsBody(IosWelcomeAddCodeRunning.self)
    private var countsBody

    let form: BootstrapCodeForm
    let onBack: () -> Void

    var body: some View {
        Group {
            if let invite = form.attempt?.invite {
                // While the join's step shows, the join checks for approval
                // every few seconds.
                IosWelcomeJoinWaiting(
                    invite: invite,
                    status: form.status,
                    steps: form.steps,
                    error: form.error,
                    unreached: form.unreached,
                    cancellable: form.cancellable,
                    onCancel: form.cancel,
                    onBack: onBack
                )
                .onAppear { form.setWaitingScreenShown(true) }
                .onDisappear { form.setWaitingScreenShown(false) }
            }
            else if case .pair = form.attempt {
                // While the pairing's step shows, it checks for the other
                // device's approval every few seconds.
                IosWelcomeAddThisDeviceWaiting(
                    status: form.status,
                    steps: form.steps,
                    cancellable: form.cancellable,
                    onCancel: form.cancel,
                    onBack: onBack
                )
                .onAppear { form.setWaitingScreenShown(true) }
                .onDisappear { form.setWaitingScreenShown(false) }
            }
            else {
                IosWelcomeAddCodeAdding(
                    status: form.status,
                    openSteps: form.openSteps,
                    steps: form.steps,
                    cancellable: form.cancellable,
                    onCancel: form.cancel
                )
            }
        }
        .countsLayout(countsBody)
    }
}
