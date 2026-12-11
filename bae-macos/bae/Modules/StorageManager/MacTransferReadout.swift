import AppKit
import BaeKit
import BaeKitStore
import MacComponents
import SwiftUI

/// A release transfer's readout: the bytes it holds of its size and how fast
/// it goes (for a release moved to This Mac, the bytes of the file being
/// downloaded) on one line, over a bar of the same bytes, all from each new
/// progress the stream hands it, up to four a second. Moving bytes run no
/// SwiftUI update: each label sets its words at once and renders them again
/// only when they change, in a width that its words never change, and the bar
/// glides to its new fraction. Before the
/// stream names the release the labels are empty and the bar empty.
final class TransferReadoutNSView: NSView {
    /// The gap between the line of text and the bar.
    static let lineGap: CGFloat = 10

    private let bytesField: TickingLabel
    private let rateField: TickingLabel
    private let bar: ProgressTrackNSView
    private var bytesText = ShownText<ShownBytesProgress> { bytes, locale in
        bytes.text(locale: locale)
    }
    private var rateText = ShownText<ShownFileSize>(
        render: TransferThroughput.text
    )
    private var currentFileText = ShownText<ShownBytesProgress> {
        bytes,
        locale in
        String(localized: "Current file: \(bytes.text(locale: locale))")
    }
    private lazy var uploads = ValueFollowing<BridgeReleaseUploadTransfer> {
        [weak self] transfer, arrival in
        guard let self else { return }
        show(
            bytes: bytesText.text(for: transfer?.bar.shownBytes),
            detail: rateText.text(
                for: .rate(bytesPerSecond: transfer?.throughputBps)
            ),
            fraction: transfer?.bar.fraction,
            arrival: arrival
        )
    }
    private lazy var pins = ValueFollowing<BridgeDownloadTransferProgress> {
        [weak self] progress, arrival in
        guard let self else { return }
        show(
            bytes: bytesText.text(for: progress?.shownBytes),
            detail: rateText.text(
                for: .rate(bytesPerSecond: progress?.throughputBps)
            ),
            fraction: progress?.fraction,
            arrival: arrival
        )
    }
    private lazy var movesToThisDevice = ValueFollowing<
        BridgeMoveToThisDeviceProgress
    > { [weak self] progress, arrival in
        guard let self else { return }
        show(
            bytes: bytesText.text(for: progress?.shownBytes),
            detail: currentFileText.text(for: progress?.shownFileBytes),
            fraction: progress?.fraction,
            arrival: arrival
        )
    }

    /// What the bar counts, as VoiceOver names it.
    var name: String? {
        get { bar.accessibilityLabel() }
        set { bar.setAccessibilityLabel(newValue) }
    }

    var tint: NSColor {
        get { bar.accent }
        set { bar.accent = newValue }
    }

    init(tint: NSColor) {
        bar = ProgressTrackNSView(progress: 0, accent: tint)
        let font = NSFont.monospacedDigitSystemFont(
            ofSize: ThemeText.detail.nsFont.pointSize,
            weight: ThemeText.detail.platformWeight
        )
        // Each label takes half the line, which its constraints say.
        bytesField = TickingLabel(
            font: font,
            color: NSColor(Theme.textSecondary),
            alignment: .natural,
            width: .layout,
            height: .line
        )
        rateField = TickingLabel(
            font: font,
            color: NSColor(Theme.textSecondary),
            alignment: .right,
            width: .layout,
            height: .line
        )
        super.init(frame: .zero)
        bar.translatesAutoresizingMaskIntoConstraints = false
        addSubview(bytesField)
        addSubview(rateField)
        addSubview(bar)
        NSLayoutConstraint.activate([
            bytesField.leadingAnchor.constraint(equalTo: leadingAnchor),
            bytesField.topAnchor.constraint(equalTo: topAnchor),
            bytesField.trailingAnchor.constraint(
                equalTo: centerXAnchor,
                constant: -ThemeSpace.related / 2
            ),
            rateField.trailingAnchor.constraint(equalTo: trailingAnchor),
            rateField.firstBaselineAnchor.constraint(
                equalTo: bytesField.firstBaselineAnchor
            ),
            rateField.leadingAnchor.constraint(
                equalTo: centerXAnchor,
                constant: ThemeSpace.related / 2
            ),
            bar.leadingAnchor.constraint(equalTo: leadingAnchor),
            bar.trailingAnchor.constraint(equalTo: trailingAnchor),
            bar.topAnchor.constraint(
                equalTo: bytesField.bottomAnchor,
                constant: Self.lineGap
            ),
            bar.heightAnchor.constraint(
                equalToConstant: ProgressTrackNSView.trackHeight
            ),
            bar.bottomAnchor.constraint(equalTo: bottomAnchor),
        ])
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    /// The readout's height: a line of text, the gap and the bar.
    static var height: CGFloat {
        let font = ThemeText.detail.nsFont
        return ceil(font.ascender - font.descender + font.leading) + lineGap
            + ProgressTrackNSView.trackHeight
    }

    override var intrinsicContentSize: NSSize {
        NSSize(width: NSView.noIntrinsicMetric, height: Self.height)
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

    private func show(
        bytes: String,
        detail: String,
        fraction: Double?,
        arrival: FastValueArrival
    ) {
        bytesField.show(bytes)
        rateField.show(detail)
        bar.show(fraction ?? 0, arrival: arrival)
    }
}

/// SwiftUI's place for a release transfer's readout: it hands the readout
/// the release's stream and the window's accent, never a value.
struct MacTransferReadout: NSViewRepresentable {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    let stream: ReleaseProgressSource
    let kind: StorageTransferKind

    func makeNSView(context _: Context) -> TransferReadoutNSView {
        let view = TransferReadoutNSView(tint: tint)
        view.name = kind.progressName
        view.follow(stream)
        return view
    }

    func updateNSView(_ view: TransferReadoutNSView, context _: Context) {
        view.name = kind.progressName
        view.tint = tint
        view.follow(stream)
    }

    static func dismantleNSView(
        _ view: TransferReadoutNSView,
        coordinator _: ()
    ) {
        view.stopFollowing()
    }

    private var tint: NSColor {
        NSColor(accent.color(in: colorScheme))
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView _: TransferReadoutNSView,
        context _: Context
    ) -> CGSize? {
        CGSize(width: proposal.width ?? 0, height: TransferReadoutNSView.height)
    }
}
