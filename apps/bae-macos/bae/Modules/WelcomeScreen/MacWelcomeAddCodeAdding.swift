import BaeKit
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// A restore running: the step it is on over a bar of how much of it is
/// done, with Cancel while it can be cancelled. It takes the whole window, as
/// a library opening does.
struct MacWelcomeAddCodeAdding: View {
    @CountsBody(MacWelcomeAddCodeAdding.self)
    private var countsBody

    let openSteps: LatestSource<BridgeOpenProgress>?
    let steps: LatestSource<BridgeBootstrapStep>?
    let status: BridgeBootstrapStatus?
    let cancellable: Bool
    let onCancel: () -> Void

    var body: some View {
        VStack(spacing: ThemeSpace.section) {
            if let status {
                MacProgressContainer(steps: openSteps, look: .stage) {
                    MacProgressContainer(steps: steps, look: .stage) {
                        BootstrapStatusView(status: status)
                    }
                }
                .frame(maxWidth: StepProgressLayout.width)
            }
            if cancellable {
                MacButton("Cancel", action: onCancel)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .countsLayout(countsBody)
    }
}
