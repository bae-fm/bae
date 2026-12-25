import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// `MacWelcomeOpening` over the device reset `reset` follows, which reads
/// where the reset stands as that changes. Until the reset says, the screen
/// shows as it does with no reset.
public struct MacWelcomeOpeningContainer<Leading: ProgressStep>: View {
    @CountsBody(MacWelcomeOpeningContainer.self)
    private var countsBody

    let title: LocalizedStringResource
    let leading: LatestSource<Leading>?
    let opening: LatestSource<BridgeOpenProgress>?
    let reset: DeviceResetSteps?

    public init(
        title: LocalizedStringResource,
        leading: LatestSource<Leading>?,
        opening: LatestSource<BridgeOpenProgress>?,
        reset: DeviceResetSteps?
    ) {
        self.title = title
        self.leading = leading
        self.opening = opening
        self.reset = reset
    }

    public var body: some View {
        MacWelcomeOpening(
            title: title,
            leading: leading,
            opening: opening,
            reset: reset.flatMap { reset in
                reset.state.map {
                    MacWelcomeOpeningReset(
                        steps: reset.steps,
                        state: $0,
                        onCancel: reset.cancel
                    )
                }
            }
        )
        .countsLayout(countsBody)
    }
}
