import BaeKitStore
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
    /// The track's key on the saves' stream; nil on a row of no track that
    /// bae has.
    let save: LatestSource<Double>?

    func body(content: Content) -> some View {
        let saving = save?.observedHoldsValue ?? false
        content
            .opacity(saving ? 0 : 1)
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
