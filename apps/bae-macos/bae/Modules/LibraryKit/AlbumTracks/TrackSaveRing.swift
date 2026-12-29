import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

extension EnvironmentValues {
    /// The share each running save of one track has written, by track id,
    /// which the track's rows show in their length's place; `nil` where no
    /// track is saved.
    @Entry
    public var trackSaves: LatestStream<Double>?
}

/// Stands the ring of a track's running save in place of the row's length,
/// in the length's width, so that nothing in the row moves. A modifier of the
/// length's text, so a row with no save builds nothing more.
struct TrackSaveRing: ViewModifier {
    @CountsBody(TrackSaveRing.self)
    private var countsBody

    /// The track's key on the saves' stream; nil on a row of no track that
    /// bae has.
    let save: LatestSource<Double>?

    func body(content: Content) -> some View {
        // The modifier counts its body runs alone: the row counts the
        // layout of the length it modifies.
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        let saving = save?.observedHoldsValue ?? false
        content
            .opacity(saving ? 0 : 1)
            // SwiftUI sends no click to a view of opacity 0, and the ring
            // takes none, so the hidden length keeps its box to click.
            .contentShape(Rectangle())
            .accessibilityHidden(saving)
            .overlay(alignment: .trailing) {
                if saving, let save {
                    MacProgressRing(
                        .followed(save, turnsWithoutShare: false),
                        name: String(localized: "Saving")
                    )
                }
            }
    }
}
