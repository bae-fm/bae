import AppKit
import BaeKit
import SwiftUI

/// A running import's line under a triage row: the step it is at and the
/// bar. The bar is how far through it is; a number beside it would say the
/// same thing again in a row that has no room for it.
///
/// The step is the row's, which the list's live query delivers as the worker
/// writes each one; the import percents' stream hands the bar each new
/// percent, up to four a second, and the bar glides to it with no SwiftUI
/// update.
struct ImportProgressLineContainer: View {
    @CountsBody(ImportProgressLineContainer.self)
    private var countsBody

    let key: Data
    let step: BridgeImportStep
    @Environment(\.importPercents)
    private var percents

    var body: some View {
        MacProgressLine(
            step.localizedText,
            bar: ImportPercentBar(percent: percents?.source(for: key))
        )
        .countsLayout(countsBody)
    }
}

/// A running import's step over a wider bar, on its own in the importing
/// pane: reads the import's percent stream by its key and draws `MacProgress`
/// with a bar that follows it.
struct ImportProgressContainer: View {
    @CountsBody(ImportProgressContainer.self)
    private var countsBody

    let key: Data
    let step: BridgeImportStep
    @Environment(\.importPercents)
    private var percents

    var body: some View {
        MacProgress(
            title: step.localizedText,
            bar: ImportPercentBar(percent: percents?.source(for: key))
        )
        .countsLayout(countsBody)
    }
}

extension EnvironmentValues {
    /// How far through its step each running import is, for the native bars
    /// the stream hands each percent; `nil` where no import runs.
    @Entry
    var importPercents: LatestStream<UInt32>?
}

/// A bar that glides to each import percent of one candidate the stream
/// hands it: the marching pill until the import's step counts a percent.
final class ImportPercentBarNSView: ProgressTrackNSView {
    private lazy var following = ValueFollowing<UInt32> {
        [weak self] percent, arrival in
        self?.show(percent.map { Double($0) / 100 }, arrival: arrival)
    }

    func follow(_ percent: LatestSource<UInt32>?) {
        guard let percent else {
            following.stop()
            progress = nil
            return
        }
        following.follow(percent)
    }

    func stopFollowing() {
        following.stop()
    }
}

/// SwiftUI's place for an import's bar: it hands the bar its stream, never a
/// value.
struct ImportPercentBar: NSViewRepresentable {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.clockNow)
    private var clockNow
    let percent: LatestSource<UInt32>?

    func makeNSView(context _: Context) -> ImportPercentBarNSView {
        let view = ImportPercentBarNSView(progress: nil, accent: fill)
        view.holdsStill = clockNow != nil
        view.follow(percent)
        return view
    }

    func updateNSView(_ view: ImportPercentBarNSView, context _: Context) {
        view.accent = fill
        view.holdsStill = clockNow != nil
        view.follow(percent)
    }

    static func dismantleNSView(
        _ view: ImportPercentBarNSView,
        coordinator _: ()
    ) {
        view.stopFollowing()
    }

    private var fill: NSColor {
        NSColor(accent.color(in: colorScheme))
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView _: ImportPercentBarNSView,
        context _: Context
    ) -> CGSize? {
        CGSize(
            width: proposal.width ?? 0,
            height: ProgressTrackNSView.trackHeight
        )
    }
}
