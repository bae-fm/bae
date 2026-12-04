import AppKit
import BaeKit
import SwiftUI

/// A release transfer's readout: the bytes it holds of its size and how fast
/// it goes (for a release moved to This Mac, the bytes of the file being
/// downloaded) on one line, over a bar of the same bytes, all read from the
/// release's latest progress once per display frame while it moves. Moving
/// bytes run no SwiftUI update, and each label renders its words again only
/// when they change, in a width that its words never change. Before the
/// stream names the release the labels are empty and the bar empty.
final class TransferReadoutNSView: NSView {
    /// The gap between the line of text and the bar.
    static let lineGap: CGFloat = 10

    private let bytesField = NSTextField(labelWithString: "")
    private let rateField = NSTextField(labelWithString: "")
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
    private lazy var uploads = FrameFollowing<BridgeReleaseUploadTransfer>(
        view: self
    ) { [weak self] transfer in
        guard let self else { return }
        show(
            bytes: bytesText.text(for: transfer?.bar.shownBytes),
            detail: rateText.text(for: Self.shownRate(transfer?.throughputBps)),
            fraction: transfer?.bar.fraction
        )
    }
    private lazy var pins = FrameFollowing<BridgeDownloadTransferProgress>(
        view: self
    ) { [weak self] progress in
        guard let self else { return }
        show(
            bytes: bytesText.text(for: progress?.shownBytes),
            detail: rateText.text(for: Self.shownRate(progress?.throughputBps)),
            fraction: progress?.fraction
        )
    }
    private lazy var movesToThisDevice = FrameFollowing<
        BridgeMoveToThisDeviceProgress
    >(
        view: self
    ) { [weak self] progress in
        guard let self else { return }
        show(
            bytes: bytesText.text(for: progress?.shownBytes),
            detail: currentFileText.text(for: progress?.shownFileBytes),
            fraction: progress?.fraction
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
        super.init(frame: .zero)
        let font = NSFont.monospacedDigitSystemFont(
            ofSize: ThemeText.detail.nsFont.pointSize,
            weight: ThemeText.detail.platformWeight
        )
        for field in [bytesField, rateField] {
            field.font = font
            field.textColor = NSColor(Theme.textSecondary)
            field.lineBreakMode = .byTruncatingTail
            field.translatesAutoresizingMaskIntoConstraints = false
        }
        rateField.alignment = .right
        bar.translatesAutoresizingMaskIntoConstraints = false
        addSubview(bytesField)
        addSubview(rateField)
        addSubview(bar)
        // Each label takes half the line, so new words change no size and
        // lay nothing out.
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

    /// A zero or unknown rate shows nothing rather than a stalled speed.
    private static func shownRate(_ rate: UInt64?) -> ShownFileSize? {
        rate.flatMap { $0 > 0 ? ShownFileSize(bytes: $0) : nil }
    }

    private func show(bytes: String, detail: String, fraction: Double?) {
        bytesField.show(bytes)
        rateField.show(detail)
        bar.progress = fraction ?? 0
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
