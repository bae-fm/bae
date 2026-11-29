import BaeKit
import SwiftUI
import UIKit

/// The full player's line of how far the track has played, with the time
/// played and the time left under it. SwiftUI places it once, and a UIKit
/// view reads the track's position on each display frame, so a position
/// never reruns SwiftUI's update. A drag along the line shows the dragged
/// time, and the drop seeks there and keeps showing it until playback takes
/// the seek.
struct IosSeekLine: UIViewRepresentable {
    private let position: LatestSource<BridgeTrackPosition>?
    private let onSeek: (Double) -> Void

    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme

    init(
        position: LatestSource<BridgeTrackPosition>?,
        onSeek: @escaping (Double) -> Void
    ) {
        self.position = position
        self.onSeek = onSeek
    }

    func makeUIView(context _: Context) -> IosSeekLineView {
        IosSeekLineView()
    }

    func updateUIView(_ view: IosSeekLineView, context _: Context) {
        view.accent = UIColor(accent.color(in: colorScheme))
        view.onSeek = onSeek
        view.follow(position)
    }

    static func dismantleUIView(_ view: IosSeekLineView, coordinator _: ()) {
        view.follow(nil)
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        uiView view: IosSeekLineView,
        context _: Context
    ) -> CGSize? {
        CGSize(
            width: proposal.replacingUnspecifiedDimensions().width,
            height: view.intrinsicContentSize.height
        )
    }
}

/// One position as the line draws it.
private struct SeekPosition: Equatable {
    let progress: Double
    let positionMs: Int64
    /// `nil` when the track's length is unknown.
    let durationMs: UInt64?
    /// How many seeks playback has taken of the track.
    let seeks: UInt64

    init(_ position: BridgeTrackPosition) {
        self.init(
            progress: position.progress,
            positionMs: position.positionMs,
            durationMs: position.durationMs,
            seeks: position.seeks
        )
    }

    init(progress: Double, positionMs: Int64, durationMs: UInt64?, seeks: UInt64) {
        self.progress = progress
        self.positionMs = positionMs
        self.durationMs = durationMs
        self.seeks = seeks
    }
}

/// The line and its two times, set from the position stream by
/// `FrameFollowing`.
final class IosSeekLineView: UIView {
    var onSeek: ((Double) -> Void)?
    var accent: UIColor {
        get { line.accent }
        set { line.accent = newValue }
    }

    /// The line's thickness, as the board draws it.
    private static var thickness: CGFloat { 6 }
    /// How far above and below the line a finger still drags it: the line
    /// takes touches across the height of a hit target.
    private static var touchMargin: CGFloat { (ThemeSize.hitTarget - thickness) / 2 }
    /// How far one swipe of VoiceOver's adjust moves the position.
    private static var adjustStep: Double { 0.05 }

    private let line = IosBarTrackView(thickness: thickness, track: Theme.hairlineStrong)
    private let elapsed = UILabel()
    private let left = UILabel()
    private lazy var following = FrameFollowing<BridgeTrackPosition>(
        view: self
    ) { [weak self] position in
        self?.show(position.map(SeekPosition.init))
    }
    /// What the stream last said; `nil` while it holds nothing.
    private var position: SeekPosition?
    /// The share of the line under the finger while it drags; `nil` while
    /// none does.
    private var dragging: Double?
    /// The position a drop named, which the line shows until the stream
    /// counts a seek past the ones it had counted at the drop.
    private var dropped: SeekPosition?
    /// The stream the line follows, whose drop the line keeps.
    private var source: LatestSource<BridgeTrackPosition>?

    init() {
        super.init(frame: .zero)
        line.share = 0
        addSubview(line)
        let digits = ThemeText.detail.uiFont.fontDescriptor.addingAttributes([
            .featureSettings: [
                [
                    UIFontDescriptor.FeatureKey.type: kNumberSpacingType,
                    UIFontDescriptor.FeatureKey.selector: kMonospacedNumbersSelector,
                ]
            ]
        ])
        for label in [elapsed, left] {
            label.font = UIFont(descriptor: digits, size: 0)
            label.textColor = UIColor(Theme.textSecondary)
            label.isAccessibilityElement = false
            addSubview(label)
        }
        left.textAlignment = .right
        isAccessibilityElement = true
        accessibilityLabel = String(localized: "Position")
        accessibilityTraits = .adjustable
        addGestureRecognizer(
            UIPanGestureRecognizer(target: self, action: #selector(panned(_:)))
        )
        addGestureRecognizer(
            UITapGestureRecognizer(target: self, action: #selector(tapped(_:)))
        )
        show(nil)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override var intrinsicContentSize: CGSize {
        CGSize(
            width: UIView.noIntrinsicMetric,
            height: Self.thickness + ThemeSpace.compact + elapsed.font.lineHeight
        )
    }

    override func point(inside point: CGPoint, with _: UIEvent?) -> Bool {
        bounds.insetBy(dx: 0, dy: -Self.touchMargin).contains(point)
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        line.frame = CGRect(x: 0, y: 0, width: bounds.width, height: Self.thickness)
        let timesY = line.frame.maxY + ThemeSpace.compact
        let height = elapsed.font.lineHeight
        elapsed.frame = CGRect(x: 0, y: timesY, width: bounds.width / 2, height: height)
        left.frame = CGRect(
            x: bounds.width / 2,
            y: timesY,
            width: bounds.width / 2,
            height: height
        )
    }

    /// Draw `source` from now on, or nothing.
    func follow(_ source: LatestSource<BridgeTrackPosition>?) {
        guard let source else {
            self.source = nil
            dropped = nil
            following.stop()
            show(nil)
            return
        }
        if let current = self.source, !current.isSame(as: source) {
            dropped = nil
        }
        self.source = source
        following.follow(source)
    }

    /// Position, length and fill always come from one value. A track whose
    /// length is unknown has nothing to seek along.
    private func show(_ shown: SeekPosition?) {
        position = shown
        if let held = dropped?.seeks, let shown, shown.seeks > held {
            dropped = nil
        }
        if shown == nil {
            dragging = nil
            dropped = nil
        }
        redraw()
    }

    private func redraw() {
        guard let position else {
            line.share = 0
            elapsed.text = ""
            left.text = ""
            accessibilityValue = nil
            return
        }
        let drawn = dropped ?? position
        line.share = dragging ?? drawn.progress
        let positionMs = draggedMs ?? drawn.positionMs
        let played = DurationClock.seekBar(
            positionMs: positionMs,
            durationMs: position.durationMs,
            showRemaining: false
        )
        let remaining = DurationClock.seekBar(
            positionMs: positionMs,
            durationMs: position.durationMs,
            showRemaining: true
        )
        elapsed.text = played.leading
        left.text = position.durationMs == nil ? "" : remaining.leading
        accessibilityValue = played.leading
    }

    /// The time under the finger while it drags.
    private var draggedMs: Int64? {
        guard let dragging, let durationMs = position?.durationMs else {
            return nil
        }
        return Int64(dragging * Double(durationMs))
    }

    private func share(at point: CGPoint) -> Double {
        guard bounds.width > 0 else { return 0 }
        return min(1, max(0, Double(point.x / bounds.width)))
    }

    @objc
    private func panned(_ pan: UIPanGestureRecognizer) {
        guard position?.durationMs != nil else { return }
        switch pan.state {
        case .began, .changed:
            dragging = share(at: pan.location(in: self))
            redraw()
        case .ended:
            drop(at: share(at: pan.location(in: self)))
        default:
            dragging = nil
            redraw()
        }
    }

    @objc
    private func tapped(_ tap: UITapGestureRecognizer) {
        guard position?.durationMs != nil else { return }
        drop(at: share(at: tap.location(in: self)))
    }

    /// Seek to `share` of the track, and keep the line there until playback
    /// takes the seek.
    private func drop(at share: Double) {
        guard let position, let durationMs = position.durationMs else { return }
        dropped = SeekPosition(
            progress: share,
            positionMs: Int64(share * Double(durationMs)),
            durationMs: durationMs,
            seeks: position.seeks
        )
        dragging = nil
        onSeek?(share)
        redraw()
    }

    override func accessibilityIncrement() {
        adjust(by: Self.adjustStep)
    }

    override func accessibilityDecrement() {
        adjust(by: -Self.adjustStep)
    }

    private func adjust(by step: Double) {
        guard let position, position.durationMs != nil else { return }
        drop(at: min(1, max(0, (dropped ?? position).progress + step)))
    }
}
