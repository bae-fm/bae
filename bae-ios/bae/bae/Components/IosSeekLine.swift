import BaeKit
import SwiftUI
import UIKit

/// The full player's line of how far the track has played, with the time
/// played and the time left under it. SwiftUI hands a UIKit view each new
/// playback line, which the view moves along: the render server runs the
/// fill, and a timer changes the times at each second they show. A drag along the line shows the dragged
/// time, and the drop seeks there and keeps showing it until playback takes
/// the seek.
struct IosSeekLine: UIViewRepresentable {
    private let line: PlaybackLine?
    private let onSeek: (Double) -> Void

    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.lineClock)
    private var clock

    init(
        line: PlaybackLine?,
        onSeek: @escaping (Double) -> Void
    ) {
        self.line = line
        self.onSeek = onSeek
    }

    func makeUIView(context _: Context) -> IosSeekLineView {
        IosSeekLineView(clock: clock)
    }

    func updateUIView(_ view: IosSeekLineView, context _: Context) {
        view.accent = UIColor(accent.color(in: colorScheme))
        view.onSeek = onSeek
        view.follow(line)
    }

    static func dismantleUIView(_ view: IosSeekLineView, coordinator _: ()) {
        view.stopFollowing()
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

/// The line and its two times, moving along a playback line.
final class IosSeekLineView: UIView {
    var onSeek: ((Double) -> Void)?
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

    private let bar = IosBarTrackView(thickness: thickness, track: Theme.hairlineStrong)
    private let slider = IosSliderElementView(label: String(localized: "Position"))
    private let elapsed = TickingUILabel()
    private let left = TickingUILabel()
    /// Each time's text, which renders again only when its clock changes.
    private var playedText = ShownText.clock()
    private var remainingText = ShownText.clock()
    /// The seconds the times were last worked out from; they change again
    /// only when these do.
    private var shownSeconds: ClockSeconds?
    private var playedWords = ""
    private var remainingWords = ""
    /// The played time the slider element last said; the element moves with
    /// it, once a second.
    private var spokenPlayed: String?
    private let clock: any LineClock
    private let ticker: LineTicker
    /// The playback line the view draws; `nil` while there is none.
    private var line: PlaybackLine?
    /// The share of the line under the finger while it drags; `nil` while
    /// none does.
    private var dragging: Double?
    /// The drop that waits for playback to take its seek, which a playback
    /// line says by counting it.
    private var dropped: SeekDrop?

    init(clock: any LineClock) {
        self.clock = clock
        ticker = LineTicker(clock: clock)
        super.init(frame: .zero)
        bar.share = 0
        addSubview(bar)
        for label in [elapsed, left] {
            label.font = ThemeText.detail.uiFont.monospacedDigits
            label.textColor = UIColor(Theme.textSecondary)
            addSubview(label)
        }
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
            height: Self.thickness + ThemeSpace.compact + ThemeText.detail.uiLineHeight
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
        let height = ThemeText.detail.uiLineHeight
        elapsed.frame = CGRect(x: 0, y: timesY, width: bounds.width / 2, height: height)
        left.frame = CGRect(
            x: bounds.width / 2,
            y: timesY,
            width: bounds.width / 2,
            height: height
        )
    }

    /// Draw `line` from now on, or nothing.
    func follow(_ line: PlaybackLine?) {
        guard line != self.line else { return }
        self.line = line
        if let waiting = dropped, line.map(waiting.holds(over:)) != true {
            dropped = nil
        }
        if line == nil {
            dragging = nil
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
        if let share = dragging ?? dropped?.share {
            bar.share = share
        }
        else {
            bar.follow(
                line?.fill(now: clock.now, mediaTime: clock.mediaTime) ?? .stands(0),
                on: clock
            )
        }
        showTimes()
        scheduleTick()
    }

    /// The times change by themselves only while they show the playback
    /// line's own position.
    private func scheduleTick() {
        let follows = dragging == nil && dropped == nil
        ticker.schedule(
            follows ? line : nil,
            faces: .elapsedAndRemaining
        ) { [weak self] in
            self?.showTimes()
            self?.scheduleTick()
        }
    }

    /// Sets each label and the slider element only when the words they show
    /// change. A track whose length is unknown has no time left to show.
    private func showTimes() {
        guard let line else {
            shownSeconds = nil
            show(played: "", remaining: "")
            spokenPlayed = nil
            slider.value = 0
            slider.accessibilityValue = nil
            return
        }
        let positionMs = draggedMs ?? dropped?.positionMs ?? line.positionMs(at: clock.now)
        let seconds = ClockSeconds(
            positionMs: positionMs,
            durationMs: line.durationMs
        )
        if seconds != shownSeconds {
            shownSeconds = seconds
            playedWords = playedText.text(
                for: bridgeSeekBar(
                    positionMs: positionMs,
                    durationMs: line.durationMs,
                    showRemaining: false
                )
                .leading
            )
            let remaining = remainingText.text(
                for: bridgeSeekBar(
                    positionMs: positionMs,
                    durationMs: line.durationMs,
                    showRemaining: true
                )
                .leading
            )
            remainingWords = line.durationMs == nil ? "" : remaining
        }
        show(played: playedWords, remaining: remainingWords)
        if playedWords != spokenPlayed {
            spokenPlayed = playedWords
            slider.value = Float(bar.share ?? 0)
            slider.accessibilityValue = playedWords
        }
    }

    private func show(played: String, remaining: String) {
        elapsed.show(played)
        left.show(remaining)
    }

    /// The time under the finger while it drags.
    private var draggedMs: Int64? {
        guard let dragging, let durationMs = line?.durationMs else {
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
        guard line?.durationMs != nil else { return }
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
        guard line?.durationMs != nil else { return }
        drop(at: share(at: tap.location(in: self)))
    }

    /// Seek to `share` of the track, and keep the fill there until playback
    /// takes the seek.
    private func drop(at share: Double) {
        guard let line, let seek = SeekDrop(share: share, on: line, after: dropped)
        else { return }
        dropped = seek
        dragging = nil
        onSeek?(share)
        redraw()
    }

    private func adjust(by step: Double) {
        guard let line, line.durationMs != nil else { return }
        let from =
            dropped?.share
            ?? PlaybackLine.share(
                positionMs: line.positionMs(at: clock.now),
                durationMs: line.durationMs
            )
        drop(at: min(1, max(0, from + step)))
    }
}
