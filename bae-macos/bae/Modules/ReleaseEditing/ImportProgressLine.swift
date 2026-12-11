import AppKit
import BaeKit
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// A running import's line under a triage row: the step it is at and the
/// bar. The bar is how far through it is; a number beside it would say the
/// same thing again in a row that has no room for it.
///
/// The step is the row's, which the list's live query delivers as the worker
/// writes each one; the import percents' stream hands the bar each new
/// percent, up to four a second, and the bar glides to it with no SwiftUI
/// update.
public struct ImportProgressLineContainer: View {
    @CountsBody(ImportProgressLineContainer.self)
    private var countsBody

    let key: Data
    let step: BridgeImportStep

    public init(
        key: Data,
        step: BridgeImportStep
    ) {
        self.key = key
        self.step = step
    }
    @Environment(\.importPercents)
    private var percents

    public var body: some View {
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
    public var importPercents: LatestStream<UInt32>?
}
