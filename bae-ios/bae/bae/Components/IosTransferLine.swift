import BaeKit
import SwiftUI

/// A transfer queue's pause button on its line: Pause, or Resume while the
/// queue is `paused`.
struct IosTransferPause {
    let paused: Bool
    let action: () -> Void
}

/// A transfer in the Activity sheet: its `label` and `count` over a bar
/// filled to the share of its batch's bytes done, which follows the line's
/// stream each display frame (with no `bar`, a moving bar). `pause` ends the
/// line in Pause or Resume.
struct IosTransferLine: View {
    private let label: String
    private let count: String?
    private let bar: LatestSource<Double>?
    private let pause: IosTransferPause?

    /// The bar's thickness, as `IosProgress` draws its track.
    private static var thickness: CGFloat { 4 }

    init(
        label: String,
        count: String?,
        bar: LatestSource<Double>?,
        pause: IosTransferPause?
    ) {
        self.label = label
        self.count = count
        self.bar = bar
        self.pause = pause
    }

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            HStack(spacing: ThemeSpace.related) {
                Text(verbatim: label)
                    .frame(maxWidth: .infinity, alignment: .leading)
                if let count {
                    Text(verbatim: count)
                        .monospacedDigit()
                        .foregroundStyle(Theme.textSecondary)
                }
                if let pause {
                    Button(action: pause.action) {
                        Image(systemName: pause.paused ? "play.fill" : "pause.fill")
                            .themeIcon(.medium)
                            .foregroundStyle(Theme.accent)
                            .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.lead)
                            .contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(pause.paused ? Text("Resume") : Text("Pause"))
                }
            }
            .themeText(.body)
            .frame(minHeight: ThemeSize.lead)
            IosFollowingBar(source: bar, thickness: Self.thickness) { $0 }
                .frame(height: Self.thickness)
                .accessibilityLabel(Text(verbatim: label))
        }
    }
}
