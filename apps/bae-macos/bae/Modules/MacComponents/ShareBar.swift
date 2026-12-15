import AppKit
import BaeKit
import BaeKitStore
import SwiftUI

/// The design system's progress track for a share of bytes. The stream hands
/// the bar each new share of its key, up to four a second, and the bar glides
/// to it with no SwiftUI update. Before the stream holds the key, the bar is
/// empty.
public final class ShareBarNSView: ProgressTrackNSView {
    private lazy var following = ValueFollowing<Double> {
        [weak self] share, arrival in
        self?.show(share ?? 0, arrival: arrival)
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
    let share: LatestSource<Double>

    public init(
        share: LatestSource<Double>
    ) {
        self.share = share
    }

    public func makeNSView(context _: Context) -> ShareBarNSView {
        let view = ShareBarNSView(progress: 0, accent: fill)
        view.follow(share)
        return view
    }

    public func updateNSView(_ view: ShareBarNSView, context _: Context) {
        view.accent = fill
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
