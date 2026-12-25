import BaeKit
import SwiftUI
import UIKit

/// The full player's line of how far the track has played, with the time
/// played and the time left under it. SwiftUI hands a UIKit view each new
/// playback line, which the view moves along: the render server runs the
/// fill, and a timer changes the times at each second they show. A drag along the line shows the dragged
/// time, and the drop seeks there and keeps showing it until playback takes
/// the seek.
struct IosSeekBar: UIViewRepresentable {
    private let line: PlaybackLine?
    private let onSeek: (Double) -> Void

    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.lineClock)
    private var clock
    @Environment(\.dynamicTypeSize)
    private var textSize

    init(
        line: PlaybackLine?,
        onSeek: @escaping (Double) -> Void
    ) {
        self.line = line
        self.onSeek = onSeek
    }

    func makeUIView(context _: Context) -> IosSeekBarView {
        IosSeekBarView(clock: clock, textSize: textSize)
    }

    func updateUIView(_ view: IosSeekBarView, context _: Context) {
        view.accent = UIColor(accent.color(in: colorScheme))
        view.onSeek = onSeek
        view.textSize = textSize
        view.follow(line)
    }

    static func dismantleUIView(_ view: IosSeekBarView, coordinator _: ()) {
        view.stopFollowing()
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        uiView view: IosSeekBarView,
        context _: Context
    ) -> CGSize? {
        CGSize(
            width: proposal.replacingUnspecifiedDimensions().width,
            height: view.intrinsicContentSize.height
        )
    }
}

/// The line and its two times, moving along a playback line.
final class IosSeekBarView: UIView {
    var onSeek: ((Double) -> Void)?
    /// The text size the times under the line are drawn at.
    var textSize: DynamicTypeSize {
        didSet {
            guard textSize != oldValue else { return }
            setFont()
            invalidateIntrinsicContentSize()
            setNeedsLayout()
        }
    }

    var accent: UIColor {
        get { bar.accent }
        set { bar.accent = newValue }
    }

    /// The line's thickness, as the board draws it.
    private static var thickness: CGFloat { 6 }
    /// How far above and below the line a finger still drags it: the line
    /// takes touches across the height of a hit target.
    private static var touchMargin: CGFloat { (ThemeSize.hitTarget - thickness) / 2 }
    /// How far one swipe of VoiceOver's adjust moves the position.
    private static var adjustStep: Double { 0.05 }

    private let bar = IosBarTrackView(
        thickness: thickness,
        squareFill: true,
        track: Theme.hairlineStrong
    )
    private let slider = IosSliderElementView(label: String(localized: "Position"))
    private let elapsed = TickingUILabel()
    private let left = TickingUILabel()
    /// Each time's text, which renders again only when its clock changes.
    private var playedText = ShownText.clock()
    private var remainingText = ShownText.clock()
    private struct Seeking {
        let durationMs: UInt64
        var dragging: Double?
        var dropped: SeekDrop?

        var share: Double? { dragging ?? dropped?.share }
        var positionMs: Int64? {
            dragging.map { Int64($0 * Double(durationMs)) } ?? dropped?.positionMs
        }
    }

    private struct Following {
        let line: PlaybackLine
        var seeking: Seeking?
    }

    /// The time played as the label and the slider element show it.
    private var shownPlayed: String?
    private let clock: any LineClock
    private let ticker: LineTicker
    private var following: Following?

    init(clock: any LineClock, textSize: DynamicTypeSize) {
        self.textSize = textSize
        self.clock = clock
        ticker = LineTicker(clock: clock)
        super.init(frame: .zero)
        bar.share = 0
        addSubview(bar)
        setFont()
        for label in [elapsed, left] {
            label.textColor = UIColor(Theme.textSecondary)
            addSubview(label)
        }
        // Set both sides: the natural alignment follows the app's language.
        elapsed.textAlignment = .left
        left.textAlignment = .right
        slider.onIncrement = { [weak self] in self?.adjust(by: Self.adjustStep) }
        slider.onDecrement = { [weak self] in self?.adjust(by: -Self.adjustStep) }
        bar.isAccessibilityElement = false
        bar.accessibilityElementsHidden = true
        addSubview(slider)
        addGestureRecognizer(
            UIPanGestureRecognizer(target: self, action: #selector(panned(_:)))
        )
        addGestureRecognizer(
            UITapGestureRecognizer(target: self, action: #selector(tapped(_:)))
        )
        // The times set no timer while the app is in the background.
        NotificationCenter.default.addObserver(
            self,
            selector: #selector(enteredBackground),
            name: UIApplication.didEnterBackgroundNotification,
            object: nil
        )
        NotificationCenter.default.addObserver(
            self,
            selector: #selector(enteredForeground),
            name: UIApplication.willEnterForegroundNotification,
            object: nil
        )
        redraw()
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override var intrinsicContentSize: CGSize {
        CGSize(
            width: UIView.noIntrinsicMetric,
            height: Self.thickness + ThemeSpace.compact
                + ThemeText.detail.uiLineHeight(at: textSize)
        )
    }

    override func point(inside point: CGPoint, with _: UIEvent?) -> Bool {
        bounds.insetBy(dx: 0, dy: -Self.touchMargin).contains(point)
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        bar.frame = CGRect(x: 0, y: 0, width: bounds.width, height: Self.thickness)
        slider.frame = bar.frame
        let timesY = bar.frame.maxY + ThemeSpace.compact
        let height = ThemeText.detail.uiLineHeight(at: textSize)
        elapsed.frame = CGRect(x: 0, y: timesY, width: bounds.width / 2, height: height)
        left.frame = CGRect(
            x: bounds.width / 2,
            y: timesY,
            width: bounds.width / 2,
            height: height
        )
    }

    private func setFont() {
        let font = ThemeText.detail.uiFont(at: textSize).monospacedDigits
        elapsed.font = font
        left.font = font
    }

    /// Draw `line` from now on, or nothing.
    func follow(_ line: PlaybackLine?) {
        guard line != following?.line else { return }
        let previous = following
        following = line.map { line in
            let seeking = line.durationMs.map { durationMs in
                Seeking(
                    durationMs: durationMs,
                    dragging: previous?.line.subject == line.subject
                        ? previous?.seeking?.dragging : nil,
                    dropped: previous?.seeking?.dropped.flatMap { $0.holds(over: line) ? $0 : nil }
                )
            }
            return Following(line: line, seeking: seeking)
        }
        redraw()
    }

    func stopFollowing() {
        ticker.stop()
    }

    @objc
    private func enteredBackground() {
        ticker.stop()
    }

    @objc
    private func enteredForeground() {
        showTimes()
        scheduleTick()
    }

    /// Sets the fill and the times from the finger, the drop or the playback
    /// line, and the times' next change.
    private func redraw() {
        if let share = following?.seeking?.share {
            bar.share = share
        }
        else {
            bar.follow(
                following?.line.fill(now: clock.now, mediaTime: clock.mediaTime) ?? .stands(0),
                on: clock
            )
        }
        showTimes()
        scheduleTick()
    }

    /// The times change by themselves only while they show the playback
    /// line's own position.
    private func scheduleTick() {
        let follows = following?.seeking?.share == nil
        ticker.schedule(
            follows ? following?.line : nil,
            faces: .elapsedAndRemaining
        ) { [weak self] in
            self?.showTimes()
            self?.scheduleTick()
        }
    }

    /// Sets each label and the slider element only when the words they show
    /// change. A track whose length is unknown has no time left to show.
    private func showTimes() {
        guard let following else {
            shownPlayed = nil
            elapsed.show("")
            left.show("")
            slider.value = 0
            slider.accessibilityValue = nil
            return
        }
        let line = following.line
        let positionMs = following.seeking?.positionMs ?? line.positionMs(at: clock.now)
        let clocks = bridgeElapsedAndRemaining(positionMs: positionMs, durationMs: line.durationMs)
        let played = playedText.text(for: clocks.elapsed)
        if shownPlayed != played {
            shownPlayed = played
            slider.value = Float(bar.share ?? 0)
            slider.accessibilityValue = played
            elapsed.show(played)
        }
        left.show(remainingText.text(for: clocks.remaining))
    }

    private func share(at point: CGPoint) -> Double {
        guard bounds.width > 0 else { return 0 }
        return min(1, max(0, Double(point.x / bounds.width)))
    }

    @objc
    private func panned(_ pan: UIPanGestureRecognizer) {
        guard let following, var seeking = following.seeking else { return }
        switch pan.state {
        case .began, .changed:
            seeking.dragging = share(at: pan.location(in: self))
            self.following?.seeking = seeking
            redraw()
        case .ended:
            drop(at: share(at: pan.location(in: self)), on: following.line, seeking: seeking)
        default:
            self.following?.seeking?.dragging = nil
            redraw()
        }
    }

    @objc
    private func tapped(_ tap: UITapGestureRecognizer) {
        guard let following, let seeking = following.seeking else { return }
        drop(at: share(at: tap.location(in: self)), on: following.line, seeking: seeking)
    }

    /// Seek to `share` of the track, and keep the fill there until playback
    /// takes the seek.
    private func drop(at share: Double, on line: PlaybackLine, seeking: Seeking) {
        following?.seeking = Seeking(
            durationMs: seeking.durationMs,
            dropped: SeekDrop(
                share: share,
                on: line,
                durationMs: seeking.durationMs,
                after: seeking.dropped
            )
        )
        onSeek?(share)
        redraw()
    }

    private func adjust(by step: Double) {
        guard let following, let seeking = following.seeking else { return }
        let from =
            seeking.dropped?.share
            ?? PlaybackLine.share(
                positionMs: following.line.positionMs(at: clock.now),
                durationMs: seeking.durationMs
            )
        drop(at: min(1, max(0, from + step)), on: following.line, seeking: seeking)
    }
}
