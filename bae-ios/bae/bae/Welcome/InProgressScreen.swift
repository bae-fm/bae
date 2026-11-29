import BaeKit
import SwiftUI

/// A screen a call in flight fills: what it shows, centred, across the
/// screen's width less its margins.
struct InProgressScreen<Content: View>: View {
    private let content: Content

    init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    var body: some View {
        IosScreen {
            VStack(spacing: ThemeSpace.section) {
                content
            }
            .multilineTextAlignment(.center)
            .padding(ThemeSpace.page)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
    }
}

/// A wait no step of which runs yet, on the screen it fills: a spinner
/// beside the words that name it.
struct LoadingScreen: View {
    let work: LoadingWork

    var body: some View {
        InProgressScreen {
            IosSpinner(work.title)
        }
    }
}

/// A call's steps on the screen it fills: what it waits on, named by
/// `title` beside a spinner, until it runs a step, then the step over its
/// bar in its place.
struct StepsScreen<Step: ProgressStep>: View {
    let steps: LatestSource<Step>
    let title: Text

    var body: some View {
        InProgressScreen {
            IosProgressContainer(steps: steps) {
                IosSpinner(title)
                    .frame(maxWidth: .infinity)
            }
        }
    }
}

/// The screen of a device reset that `reset` follows, which reads where the
/// reset stands as that changes.
struct ResettingScreenContainer: View {
    let reset: DeviceResetSteps

    var body: some View {
        ResettingScreen(status: reset.status, steps: reset.steps)
    }
}

/// A device reset loading its library from storage again: the counted step
/// it runs (`steps`) over its bar, or a spinner beside what it waits on
/// (`status`), which before its first report is the reset itself.
struct ResettingScreen: View {
    let status: BridgeBootstrapStatus?
    let steps: LatestSource<BridgeBootstrapStep>

    var body: some View {
        InProgressScreen {
            IosProgressContainer(steps: steps) {
                BootstrapStatusLine(
                    status: status,
                    waiting: Text("Resetting from cloud…")
                )
                .frame(maxWidth: .infinity)
            }
        }
    }
}
