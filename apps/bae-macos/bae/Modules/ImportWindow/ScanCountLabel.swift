import AppKit
import BaeKit
import BaeKitStore
import BaeKitViews
import SwiftUI

/// How many of a scanning folder's folders its scan has read, such as
/// "12 of 40 folders": hidden while the scan has not listed the folder, or the
/// folder has no folder in it. The stream hands the label each new count, up
/// to four a second, with no SwiftUI update.
final class ScanCountNSView: TickingLabel {
    private lazy var following = ValueFollowing<BridgeFolderScanCount> {
        [weak self] count, _ in self?.show(count)
    }

    init() {
        super
            .init(
                font: ThemeText.body.tabularNSFont,
                color: NSColor(Theme.textSecondary),
                alignment: .right,
                width: .widest("")
            )
        lineBreakMode = .byClipping
        // A label with no count is no element of the popover.
        isHidden = true
    }

    // periphery:ignore - Swift requires a subclass of TickingLabel to declare it.
    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    func follow(_ count: LatestSource<BridgeFolderScanCount>) {
        following.follow(count)
    }

    func stopFollowing() {
        following.stop()
    }

    private func show(_ count: BridgeFolderScanCount?) {
        // The widest count of a listing is the one that has read all of it.
        let widest = count.map { Self.words($0.listed, of: $0.listed) } ?? ""
        if case .widest(let shown) = width, shown != widest {
            width = .widest(widest)
        }
        show(count.map { Self.words($0.read, of: $0.listed) } ?? "")
        isHidden = count == nil
    }

    private static func words(_ read: UInt32, of listed: UInt32) -> String {
        localizedCoreString(
            "ui.import.scan.folders",
            Int(read),
            Int(listed)
        )
    }
}

/// SwiftUI's place for a scanning folder's count: it hands the label its
/// stream, never a value.
struct ScanCountLabel: NSViewRepresentable {
    let count: LatestSource<BridgeFolderScanCount>

    func makeNSView(context _: Context) -> ScanCountNSView {
        let view = ScanCountNSView()
        view.follow(count)
        return view
    }

    func updateNSView(_ view: ScanCountNSView, context _: Context) {
        view.follow(count)
    }

    static func dismantleNSView(_ view: ScanCountNSView, coordinator _: ()) {
        view.stopFollowing()
    }

    func sizeThatFits(
        _: ProposedViewSize,
        nsView view: ScanCountNSView,
        context _: Context
    ) -> CGSize? {
        view.intrinsicContentSize
    }
}
