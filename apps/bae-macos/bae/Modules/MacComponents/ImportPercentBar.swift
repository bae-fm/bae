import AppKit
import BaeKit
import BaeKitStore
import SwiftUI

/// A bar that glides to each import percent of one candidate the stream
/// hands it: the marching pill until the import's step counts a percent.
public final class ImportPercentBarNSView: ProgressTrackNSView {
    private lazy var following = ValueFollowing<UInt32> {
        [weak self] percent, arrival in
        self?.show(percent.map { Double($0) / 100 }, arrival: arrival)
    }

    func follow(_ percent: LatestSource<UInt32>?) {
        guard let percent else {
            following.stop()
            progress = nil
            return
        }
        following.follow(percent)
    }

    func stopFollowing() {
        following.stop()
    }
}

/// SwiftUI's place for an import's bar: it hands the bar its stream, never a
/// value.
public struct ImportPercentBar: NSViewRepresentable {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.clockNow)
    private var clockNow
    let percent: LatestSource<UInt32>?

    public init(percent: LatestSource<UInt32>?) {
        self.percent = percent
    }

    public func makeNSView(context _: Context) -> ImportPercentBarNSView {
        let view = ImportPercentBarNSView(progress: nil, accent: fill)
        view.holdsStill = clockNow != nil
        view.follow(percent)
        return view
    }

    public func updateNSView(_ view: ImportPercentBarNSView, context _: Context)
    {
        view.accent = fill
        view.holdsStill = clockNow != nil
        view.follow(percent)
    }

    public static func dismantleNSView(
        _ view: ImportPercentBarNSView,
        coordinator _: ()
    ) {
        view.stopFollowing()
    }

    private var fill: NSColor {
        NSColor(accent.color(in: colorScheme))
    }

    public func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView _: ImportPercentBarNSView,
        context _: Context
    ) -> CGSize? {
        CGSize(
            width: proposal.width ?? 0,
            height: ProgressTrackNSView.trackHeight
        )
    }
}
