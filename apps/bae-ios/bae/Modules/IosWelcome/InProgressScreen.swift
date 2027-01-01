import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// A screen a call in flight fills: what it shows, centred, across the
/// screen's width less its margins.
struct InProgressScreen<Content: View>: View {
    @CountsBody(InProgressScreen.self)
    private var countsBody

    private let content: Content

    init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    var body: some View {
        IosScreen {
            VStack(spacing: ThemeSpace.section) {
                content
            }
            .centredAsAWait()
        }
        .countsLayout(countsBody)
    }
}

extension View {
    /// Where what a wait shows stands in the space it fills: centred, across
    /// the width less its margins.
    public func centredAsAWait() -> some View {
        multilineTextAlignment(.center)
            .padding(ThemeSpace.page)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

/// A wait no step of which runs yet, on the screen it fills: a spinner
/// beside the words that name it.
public struct LoadingScreen: View {
    @CountsBody(LoadingScreen.self)
    private var countsBody

    let work: LoadingWork

    public init(
        work: LoadingWork
    ) {
        self.work = work
    }

    public var body: some View {
        InProgressScreen {
            IosSpinner(work.title)
        }
        .countsLayout(countsBody)
    }
}

/// A call's steps on the screen it fills: what it waits on, named by
/// `title` beside a spinner, until it runs a step, then the step over its
/// bar in its place.
public struct StepsScreen<Step: ProgressStep>: View {
    @CountsBody(StepsScreen.self)
    private var countsBody

    let steps: LatestSource<Step>
    let title: Text

    public init(
        steps: LatestSource<Step>,
        title: Text
    ) {
        self.steps = steps
        self.title = title
    }

    public var body: some View {
        InProgressScreen {
            IosProgressContainer(steps: steps) {
                IosSpinner(title)
                    .frame(maxWidth: .infinity)
            }
        }
        .countsLayout(countsBody)
    }
}

/// The screen of a device reset that `reset` follows, which reads where the
/// reset stands as that changes.
public struct ResettingScreenContainer: View {
    @CountsBody(ResettingScreenContainer.self)
    private var countsBody

    let reset: DeviceResetSteps
    /// Where the library is stored, which the reset loads it from.
    let from: BridgeStoredAt

    public init(
        reset: DeviceResetSteps,
        from: BridgeStoredAt
    ) {
        self.reset = reset
        self.from = from
    }

    public var body: some View {
        ResettingScreen(from: from, status: reset.state?.status, steps: reset.steps)
            .countsLayout(countsBody)
    }
}

/// A device reset loading its library again `from` where it is stored: the
/// counted step it runs (`steps`) over its bar, or a spinner beside what it waits on
/// (`status`), which before its first report is the reset itself.
struct ResettingScreen: View {
    @CountsBody(ResettingScreen.self)
    private var countsBody

    let from: BridgeStoredAt
    let status: BridgeBootstrapStatus?
    let steps: LatestSource<BridgeBootstrapStep>

    var body: some View {
        InProgressScreen {
            IosProgressContainer(steps: steps) {
                BootstrapStatusLine(
                    status: status,
                    waiting: Text(verbatim: bridgeResetWords(from: from).running.localizedLine)
                )
                .frame(maxWidth: .infinity)
            }
        }
        .countsLayout(countsBody)
    }
}
