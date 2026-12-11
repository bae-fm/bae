import AppKit
import BaeKit
import BaeKitStore
import MacComponents
import SwiftUI

/// Which stream a `StreamLabel` follows, whatever its source.
enum StreamLabelKind: CaseIterable {
    case uploadRate, pinRate, exportPercent
}

extension StreamLabelKind {
    /// The widest text the stream can show.
    fileprivate var widestText: String {
        switch self {
        case .uploadRate, .pinRate:
            TransferThroughput.text(bytesPerSecond: 999_900_000)
        case .exportPercent:
            (1.0).formatted(.percent)
        }
    }
}

/// A label of a fast stream's value: the stream hands it each new value, up to
/// four a second, and the label sets its words at once, with no SwiftUI
/// update. It is a `TickingLabel`
/// of the widest text the stream can show, so a changing value never asks
/// SwiftUI to lay the row out again.
final class StreamLabelNSView: TickingLabel {
    private var kind: StreamLabelKind
    private lazy var downloads = ValueFollowing<BridgeDownloadTransferProgress>
    {
        [weak self] progress, _ in self?.showRate(progress?.throughputBps)
    }
    private lazy var percents = ValueFollowing<UInt8> {
        [weak self] percent, _ in
        self?
            .show(
                percent.map { (Double($0) / 100).formatted(.percent) } ?? ""
            )
    }
    private lazy var uploads = ValueFollowing<BridgeUploadTransfer> {
        [weak self] transfer, _ in self?.showRate(transfer?.throughputBps)
    }
    private var rateText = ShownText<ShownFileSize>(
        render: TransferThroughput.text
    )

    init(kind: StreamLabelKind) {
        self.kind = kind
        let font = NSFont.monospacedDigitSystemFont(
            ofSize: ThemeText.body.nsFont.pointSize,
            weight: ThemeText.body.platformWeight
        )
        let color = NSColor(Theme.textSecondary)
        super
            .init(
                font: font,
                color: color,
                alignment: .left,
                width: .widest(kind.widestText),
                height: .line,
                horizontalInset: StreamLabel.inset
            )
        // The text sits `StreamLabel.inset` in from each side, where the
        // label's size leaves room for it.
        let inset = InsetTextFieldCell(textCell: "")
        inset.insets = NSSize(width: StreamLabel.inset, height: 0)
        cell = inset
        isEditable = false
        isSelectable = false
        isBordered = false
        drawsBackground = false
        alignment = .left
        lineBreakMode = .byClipping
        textColor = color
        self.font = font
    }

    // periphery:ignore - Swift requires a subclass of TickingLabel to declare it.
    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    /// The label only shows a value: a click on it is the click of the view
    /// it sits in.
    override func hitTest(_: NSPoint) -> NSView? { nil }

    func follow(_ stream: StreamLabel.Stream) {
        if stream.kind != kind {
            kind = stream.kind
            width = .widest(kind.widestText)
        }
        stopAllBut(stream)
        switch stream {
        case .uploadRate(let total):
            uploads.follow(total)
        case .pinRate(let source):
            downloads.follow(source)
        case .exportPercent(let source):
            percents.follow(source)
        }
    }

    /// Stop what the label followed before, unless it is what `stream`
    /// follows: a label is handed its stream again by each SwiftUI update.
    private func stopAllBut(_ stream: StreamLabel.Stream) {
        for kind in StreamLabelKind.allCases where kind != stream.kind {
            stop(kind)
        }
    }

    func stopFollowing() {
        for kind in StreamLabelKind.allCases {
            stop(kind)
        }
    }

    private func stop(_ kind: StreamLabelKind) {
        switch kind {
        case .uploadRate: uploads.stop()
        case .pinRate: downloads.stop()
        case .exportPercent: percents.stop()
        }
    }

    private func showRate(_ rate: UInt64?) {
        show(rateText.text(for: .rate(bytesPerSecond: rate)))
    }
}

/// SwiftUI's place for a stream's rate, percent or count: it hands the label
/// its stream, never a value, and sizes it for the widest text the stream
/// can show.
struct StreamLabel: NSViewRepresentable {
    /// The stream a footer label shows.
    enum Stream {
        /// How fast every file being sent goes together.
        case uploadRate(LatestSource<BridgeUploadTransfer>)
        /// How fast the pin queue's running release downloads.
        case pinRate(LatestSource<BridgeDownloadTransferProgress>)
        /// How far the export queue's running release has been written.
        case exportPercent(LatestSource<UInt8>)

        var kind: StreamLabelKind {
            switch self {
            case .uploadRate: .uploadRate
            case .pinRate: .pinRate
            case .exportPercent: .exportPercent
            }
        }
    }

    /// The space between the label's edge and its text, on each side.
    static let inset: CGFloat = 2

    let stream: Stream

    func makeNSView(context _: Context) -> StreamLabelNSView {
        let view = StreamLabelNSView(kind: stream.kind)
        view.follow(stream)
        return view
    }

    func updateNSView(_ view: StreamLabelNSView, context _: Context) {
        view.follow(stream)
    }

    static func dismantleNSView(_ view: StreamLabelNSView, coordinator _: ()) {
        view.stopFollowing()
    }

    func sizeThatFits(
        _: ProposedViewSize,
        nsView view: StreamLabelNSView,
        context _: Context
    ) -> CGSize? {
        // The widest text's own width, as the board's is, plus the inset on
        // each side, which the label's cell leaves.
        view.intrinsicContentSize
    }
}
