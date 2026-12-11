import AppKit
import BaeKit
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// A storage chip for files on the move: its word on the accent's tint,
/// filled left to right as far as the transfer has come. As wide as its word.
/// The fill is a native view that the stream hands each new progress of the
/// release, so moving bytes run no SwiftUI update.
struct StorageProgressChip: View {
    @CountsBody(StorageProgressChip.self)
    private var countsBody

    let label: Text
    /// The release's stream; `nil` draws no fill, as for files only waiting
    /// their turn.
    let fill: ReleaseProgressSource?

    init(
        label: LocalizedStringKey,
        fill: ReleaseProgressSource?
    ) {
        self.init(text: Text(label), fill: fill)
    }

    /// A chip whose words are a `Text` already.
    init(
        text: Text,
        fill: ReleaseProgressSource?
    ) {
        label = text
        self.fill = fill
    }

    var body: some View {
        label
            .themeText(.chip)
            .lineLimit(1)
            .foregroundStyle(Theme.textPrimary)
            .padding(.horizontal, ThemeSpace.compact)
            .padding(.vertical, ThemeSpace.line)
            .background {
                ZStack(alignment: .leading) {
                    Theme.accentSoft
                    if let fill {
                        ChipFillView(fill: fill)
                    }
                }
            }
            .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.chip))
            .countsLayout(countsBody)
    }
}

/// A chip's fill, whose width glides to each new progress the stream hands it
/// for its release, up to four a second. VoiceOver reads the chip's word, not
/// the fill.
final class ChipFillNSView: NSView {
    private let bar: CALayer = StillLayer.make()
    private var fraction: Double = 0
    private lazy var uploads = ValueFollowing<BridgeReleaseUploadTransfer> {
        [weak self] transfer, arrival in
        self?.show(transfer?.bar.fraction, arrival: arrival)
    }
    private lazy var pins = ValueFollowing<BridgeDownloadTransferProgress> {
        [weak self] progress, arrival in
        self?.show(progress?.fraction, arrival: arrival)
    }
    private lazy var movesToThisDevice = ValueFollowing<
        BridgeMoveToThisDeviceProgress
    > { [weak self] progress, arrival in
        self?.show(progress?.fraction, arrival: arrival)
    }

    var color: NSColor {
        didSet { needsDisplay = true }
    }

    init(color: NSColor) {
        self.color = color
        super.init(frame: .zero)
        wantsLayer = true
        // A change of the fill's width, glided or not, keeps its start.
        bar.anchorPoint = CGPoint(x: 0, y: 0.5)
        layer?.addSublayer(bar)
        setAccessibilityElement(false)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override var wantsUpdateLayer: Bool { true }

    override func updateLayer() {
        effectiveAppearance.performAsCurrentDrawingAppearance {
            bar.backgroundColor = color.cgColor
        }
    }

    override func layout() {
        super.layout()
        place()
    }

    func follow(_ fill: ReleaseProgressSource) {
        switch fill {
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

    private func show(_ fraction: Double?, arrival: FastValueArrival) {
        let share = min(max(fraction ?? 0, 0), 1)
        let arrival = arrival.glide(from: self.fraction, to: share)
        self.fraction = share
        FastValueGlide.set(
            bar,
            "bounds.size.width",
            to: bounds.width * share,
            arrival: arrival
        )
    }

    /// Sizes the fill for the view's bounds at once.
    private func place() {
        bar.removeAllAnimations()
        bar.frame = CGRect(
            x: 0,
            y: 0,
            width: bounds.width * fraction,
            height: bounds.height
        )
    }
}

/// SwiftUI's place for a chip's fill: it hands the fill its stream and
/// the window's accent, never a value.
private struct ChipFillView: NSViewRepresentable {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    let fill: ReleaseProgressSource

    func makeNSView(context _: Context) -> ChipFillNSView {
        let view = ChipFillNSView(color: color)
        view.follow(fill)
        return view
    }

    func updateNSView(_ view: ChipFillNSView, context _: Context) {
        view.color = color
        view.follow(fill)
    }

    private var color: NSColor {
        NSColor(
            accent.color(in: colorScheme).opacity(ThemeOpacity.tintStrong)
        )
    }

    static func dismantleNSView(_ view: ChipFillNSView, coordinator _: ()) {
        view.stopFollowing()
    }
}
