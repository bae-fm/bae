import BaeKit
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI

/// A restore running: the step it is on over a bar of how much of it is
/// done, or what it waits on, with Cancel while Cancel can stop it. It
/// takes the whole screen.
struct IosWelcomeAddCodeAdding: View {
    @CountsBody(IosWelcomeAddCodeAdding.self)
    private var countsBody

    let status: BridgeBootstrapStatus?
    let openSteps: LatestSource<BridgeOpenProgress>?
    let steps: LatestSource<BridgeBootstrapStep>?
    let cancellable: Bool
    let onCancel: () -> Void

    var body: some View {
        InProgressScreen {
            RunningLines(status: status, openSteps: openSteps, steps: steps)
            if cancellable {
                IosButton(Text("Cancel"), kind: .tinted, action: onCancel)
            }
        }
        .countsLayout(countsBody)
    }
}
