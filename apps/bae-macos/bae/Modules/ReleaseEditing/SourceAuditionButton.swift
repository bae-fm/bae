import BaeKit
import BaeKitViews
import SwiftUI

/// The Play button of a source in the import, and the Stop button that
/// replaces it while the second player plays that source.
struct SourceAuditionButton: View {
    @CountsBody(SourceAuditionButton.self)
    private var countsBody

    let audition: SourceAudition
    var height: CGFloat?

    var body: some View {
        let isPlaying = audition.isPlaying
        let label = localizedCoreString(
            isPlaying ? "ui.import.slots.stop" : "ui.import.slots.play"
        )
        Button(action: audition.perform) {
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

/// A playable source offers Play or Stop with its corresponding command.
enum SourceAudition {
    case play(() -> Void)
    case stop(() -> Void)

    var isPlaying: Bool {
        if case .stop = self {
            true
        }
        else {
            false
        }
    }

    func perform() {
        switch self {
        case .play(let action), .stop(let action):
            action()
        }
    }
}
