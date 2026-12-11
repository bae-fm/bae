import BaeKit
import BaeKitViews
import SwiftUI

/// The Play button of a source in the import, and the Stop button that
/// replaces it while the second player plays that source.
struct MacAuditionButton: View {
    @CountsBody(MacAuditionButton.self)
    private var countsBody

    let isPlaying: Bool
    var height: CGFloat?
    let action: () -> Void

    var body: some View {
        let label = localizedCoreString(
            isPlaying ? "ui.import.slots.stop" : "ui.import.slots.play"
        )
        Button(action: action) {
            Image(systemName: isPlaying ? "stop.fill" : "play.fill")
                .themeIcon(.chip)
                .frame(width: ThemeIcon.chip.size, height: height)
                .foregroundStyle(
                    isPlaying
                        ? AnyShapeStyle(Theme.accent)
                        : AnyShapeStyle(Theme.textSecondary)
                )
                .contentShape(Rectangle())
        }
        .buttonStyle(.accentPlain)
        .help(label)
        .accessibilityLabel(label)
        .countsLayout(countsBody)
    }
}
