import AppKit
import BaeKit
import BaeKitStore
import SwiftUI

/// The design system's progress track for a share of bytes. The stream hands
/// the bar each new share of its key, up to four a second, and the bar glides
/// to it with no SwiftUI update. While the stream holds no share for the key,
/// the bar is empty, or moves back and forth when `movesWithoutShare`.
public final class ShareBarNSView: ProgressTrackNSView {
    /// Set before the view follows a share.
    var movesWithoutShare = false

    private lazy var following = ValueFollowing<Double> {
        [weak self] share, arrival in
        guard let self else { return }
        show(share ?? (movesWithoutShare ? nil : 0), arrival: arrival)
    }

    func follow(_ share: LatestSource<Double>) {
        following.follow(share)
    }

    func stopFollowing() {
        following.stop()
    }
}

/// SwiftUI's view of a transfer line's bar: it gives the bar its key of the
/// stream and the accent the person chose, never a value.
public struct ShareBar: NSViewRepresentable {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.clockNow)
    private var clockNow
    let share: LatestSource<Double>
    let movesWithoutShare: Bool

    public init(
        share: LatestSource<Double>,
        movesWithoutShare: Bool = false
    ) {
        self.share = share
        self.movesWithoutShare = movesWithoutShare
    }

    public func makeNSView(context _: Context) -> ShareBarNSView {
        let view = ShareBarNSView(progress: 0, accent: fill)
        view.holdsStill = clockNow != nil
        view.movesWithoutShare = movesWithoutShare
        view.follow(share)
        return view
    }

    public func updateNSView(_ view: ShareBarNSView, context _: Context) {
        view.accent = fill
        view.holdsStill = clockNow != nil
        view.follow(share)
    }

    public static func dismantleNSView(
        _ view: ShareBarNSView,
        coordinator _: ()
    ) {
        view.stopFollowing()
    }

    private var fill: NSColor {
        NSColor(accent.color(in: colorScheme))
    }

    public func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView _: ShareBarNSView,
        context _: Context
    ) -> CGSize? {
        CGSize(
            width: proposal.width ?? 0,
            height: ProgressTrackNSView.trackHeight
        )
    }
}
