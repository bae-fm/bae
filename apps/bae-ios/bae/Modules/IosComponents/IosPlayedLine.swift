import BaeKit
import SwiftUI
import UIKit

/// A bar filled as far as the track has played, which runs along the track's
/// playback line: SwiftUI hands a UIKit view each new line, and the render
/// server runs the fill. The bar is decoration to VoiceOver.
struct IosPlaybackBar: UIViewRepresentable {
    private let line: PlaybackLine?
    private let thickness: CGFloat

    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.lineClock)
    private var clock

    init(line: PlaybackLine?, thickness: CGFloat) {
        self.line = line
        self.thickness = thickness
    }

    func makeUIView(context _: Context) -> IosBarTrackView {
        let view = IosBarTrackView(thickness: thickness, rounded: false)
        view.isAccessibilityElement = false
        view.share = 0
        return view
    }

    func updateUIView(_ view: IosBarTrackView, context: Context) {
        view.accent = UIColor(accent.color(in: colorScheme))
        // A fill that runs begins when its line arrives, so an update that
        // brings the same line keeps the one it has.
        guard line != context.coordinator.line else { return }
        context.coordinator.line = line
        view.follow(
            line?.fill(now: clock.now, mediaTime: clock.mediaTime) ?? .stands(0),
            on: clock
        )
    }

    func makeCoordinator() -> Coordinator {
        Coordinator()
    }

    /// The line the bar's fill was last set from.
    @MainActor
    final class Coordinator {
        var line: PlaybackLine?
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        uiView _: IosBarTrackView,
        context _: Context
    ) -> CGSize? {
        CGSize(
            width: proposal.replacingUnspecifiedDimensions().width,
            height: thickness
        )
    }
}
