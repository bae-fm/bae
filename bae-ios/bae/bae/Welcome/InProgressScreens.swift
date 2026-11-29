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

/// A device reset loading its library from storage again: the counted step
/// it runs over its bar, or a spinner beside what it waits on, which before
/// its first report is the reset itself.
struct ResettingScreen: View {
    let reset: DeviceResetSteps?

    var body: some View {
        InProgressScreen {
            if let reset {
                IosProgressContainer(steps: reset.steps) {
                    BootstrapStatusLine(
                        status: reset.status,
                        waiting: Text("Resetting from cloud…")
                    )
                    .frame(maxWidth: .infinity)
                }
            }
            else {
                IosSpinner(Text("Resetting from cloud…"))
            }
        }
    }
}

/// What a running restore, join or reset waits on now, beside a spinner: a
/// step that counts draws its own bar in its place, and a wait for approval
/// is its step's to draw. Before the call says where it stands, `waiting`
/// names the call itself.
struct BootstrapStatusLine: View {
    let status: BridgeBootstrapStatus?
    let waiting: Text?

    var body: some View {
        switch status {
        case nil:
            IosSpinner(waiting)
        case .opening, .loading:
            IosSpinner()
        case .connecting:
            IosSpinner(Text("Connecting…"))
        case .registering:
            IosSpinner(Text("Registering this device…"))
        case .committing:
            IosSpinner(Text("Finishing…"))
        case .pending(let records):
            VStack(spacing: ThemeSpace.related) {
                IosSpinner(Text("Waiting…"))
                ForEach(records, id: \.self) { record in
                    Text(verbatim: localizedCoreString(record.reason.key))
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
            }
        case .waitingForApproval:
            EmptyView()
        }
    }
}
