import BaeKit
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI

/// The line a restore or join shows while it runs: the open's step, when it
/// opens this iPhone's own copy, else the counted step it runs, else what it
/// waits on beside a spinner.
struct RunningLines: View {
    @CountsBody(RunningLines.self)
    private var countsBody

    let status: BridgeBootstrapStatus?
    let openSteps: LatestSource<BridgeOpenProgress>?
    let steps: LatestSource<BridgeBootstrapStep>?

    var body: some View {
        IosProgressContainer(steps: openSteps) {
            IosProgressContainer(steps: steps) {
                BootstrapStatusLine(status: status, waiting: nil)
                    .frame(maxWidth: .infinity)
            }
        }
        .countsLayout(countsBody)
    }
}
