import AppKit
import BaeKit
import SwiftUI

/// A bar of a release transfer's progress: the stream hands it each new
/// value of the release, up to four a second, and the bar glides to it with no
/// SwiftUI update. Before the stream names the release the bar is empty.
final class StreamBarNSView: ProgressTrackNSView {
    private lazy var uploads = ValueFollowing<BridgeReleaseUploadTransfer> {
        [weak self] transfer, arrival in
        self?.show(transfer?.bar.fraction ?? 0, arrival: arrival)
    }
    private lazy var pins = ValueFollowing<BridgeDownloadTransferProgress> {
        [weak self] progress, arrival in
        self?.show(progress?.fraction ?? 0, arrival: arrival)
    }
    private lazy var movesToThisDevice = ValueFollowing<
        BridgeMoveToThisDeviceProgress
    > { [weak self] progress, arrival in
        self?.show(progress?.fraction ?? 0, arrival: arrival)
    }

    func follow(_ stream: ReleaseProgressSource) {
        switch stream {
        case .upload(let source):
            pins.stop()
            movesToThisDevice.stop()
            uploads.follow(source)
        case .pin(let source):
            uploads.stop()
            movesToThisDevice.stop()
            pins.follow(source)
        case .moveToThisDevice(let source):
            uploads.stop()
            pins.stop()
            movesToThisDevice.follow(source)
        }
    }

    func stopFollowing() {
        uploads.stop()
        pins.stop()
        movesToThisDevice.stop()
    }
}

/// SwiftUI's place for a release transfer's bar: it hands the bar its stream
/// and fill, never a value. The bar fills with the window's accent.
struct StreamBar: NSViewRepresentable {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    let stream: ReleaseProgressSource

    func makeNSView(context _: Context) -> StreamBarNSView {
        let view = StreamBarNSView(progress: 0, accent: fill)
        view.follow(stream)
        return view
    }

    func updateNSView(_ view: StreamBarNSView, context _: Context) {
        view.accent = fill
        view.follow(stream)
    }

    static func dismantleNSView(_ view: StreamBarNSView, coordinator _: ()) {
        view.stopFollowing()
    }

    private var fill: NSColor {
        NSColor(accent.color(in: colorScheme))
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView _: StreamBarNSView,
        context _: Context
    ) -> CGSize? {
        CGSize(
            width: proposal.width ?? 0,
            height: ProgressTrackNSView.trackHeight
        )
    }
}
