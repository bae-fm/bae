import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// A device reset the opening screen follows: the counted step it runs, where
/// it stands, and whether Cancel can still stop it.
public struct MacWelcomeOpeningReset {
    let steps: LatestSource<BridgeBootstrapStep>
    let status: BridgeBootstrapStatus
    let cancellable: Bool
    let onCancel: () -> Void

    public init(
        steps: LatestSource<BridgeBootstrapStep>,
        status: BridgeBootstrapStatus,
        cancellable: Bool,
        onCancel: @escaping () -> Void
    ) {
        self.steps = steps
        self.status = status
        self.cancellable = cancellable
        self.onCancel = onCancel
    }
}

/// What the main window shows while a call runs and no screen is ready: the
/// step it is on over a bar of how much of it is done, or `title` while no
/// step runs. `leading` is the call that came first (a close, a setup call),
/// then the library's open, then a device reset with where it stands, with
/// Cancel while it can be cancelled.
public struct MacWelcomeOpening<Leading: ProgressStep>: View {
    @CountsBody(MacWelcomeOpening.self)
    private var countsBody

    let title: LocalizedStringResource
    let leading: LatestSource<Leading>?
    let opening: LatestSource<BridgeOpenProgress>?
    let reset: MacWelcomeOpeningReset?

    public init(
        title: LocalizedStringResource,
        leading: LatestSource<Leading>?,
        opening: LatestSource<BridgeOpenProgress>?,
        reset: MacWelcomeOpeningReset?
    ) {
        self.title = title
        self.leading = leading
        self.opening = opening
        self.reset = reset
    }

    public var body: some View {
        VStack(spacing: ThemeSpace.section) {
            MacProgressContainer(steps: leading, look: .stage) {
                MacProgressContainer(steps: opening, look: .stage) {
                    if let reset {
                        MacProgressContainer(steps: reset.steps, look: .stage) {
                            BootstrapStatusView(status: reset.status)
                        }
                    }
                    else {
                        MacSpinner(Text(title))
                    }
                }
            }
            .frame(maxWidth: StepProgressLayout.width)
            if let reset, reset.cancellable {
                MacButton("Cancel", action: reset.onCancel)
            }
        }
        .countsLayout(countsBody)
    }
}
