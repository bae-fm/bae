import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// The network read an apply of a catalog release waits on: the step's title
/// over a progress bar that shows no fraction. The line reads the step from
/// `apply`. While the apply waits on no read, the line stays in the layout
/// with no height and draws nothing.
public struct CatalogApplyStepLine: View {
    @CountsBody(CatalogApplyStepLine.self)
    private var countsBody

    /// Where the line reads the apply's step; `nil` while no apply runs.
    let apply: (any CatalogApplySource)?
    /// The space above and below the line while it shows a step; a line with
    /// no step takes none.
    var space = EdgeInsets()

    public init(
        apply: (any CatalogApplySource)?,
        space: EdgeInsets = EdgeInsets()
    ) {
        self.apply = apply
        self.space = space
    }

    public var body: some View {
        SubscriptionReader(
            id: apply.map(ObjectIdentifier.init),
            subscribe: { apply?.stepValues() },
            // The reader draws nil before the first value, and the
            // subscription's own nil says no apply waits on a read.
            content: { step in Self.line(step ?? nil, space: space) }
        )
        .countsLayout(countsBody)
    }

    /// The line for `step`: its title over the bar, or nothing, with no
    /// height, while there is no step.
    private static func line(
        _ step: BridgeCatalogApplyStep?,
        space: EdgeInsets
    ) -> some View {
        MacProgress(
            title: step?.title ?? "",
            bar: ProgressTrackBar(progress: step?.fraction)
        )
        .frame(height: step == nil ? 0 : nil, alignment: .top)
        .clipped()
        .padding(step == nil ? EdgeInsets() : space)
        .opacity(step == nil ? 0 : 1)
        .accessibilityHidden(step == nil)
    }
}
