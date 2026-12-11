import AppKit
import BaeKit
import BaeKitStore

/// What the time labels are worked out from: the seconds their clocks read,
/// or none while nothing plays, and the two settings that change the words.
private struct LabelsShown: Equatable {
    // periphery:ignore - compared to tell changed labels, never read.
    let seconds: ClockSeconds?
    let showsRemaining: Bool
    // periphery:ignore - compared to tell changed labels, never read.
    let showsIdleClock: Bool
}

/// A seek slider between its time labels, moving along a playback line: the
/// render server runs the fill, and a timer changes the labels at each second
/// they show.
public final class SeekBarNSView: NSView {
    private let elapsedField: TickingLabel
    private let slider: SeekSlider
    private let durationField: TickingLabel
    /// Each label's text, which renders again only when its clock changes.
    private var elapsedText = ShownText.clock()
    private var durationText = ShownText.clock()
    /// What the labels were last worked out from; the labels change again only
    /// when this does.
    private var labelsShown: LabelsShown?
    /// Whether clicking the leading label switches it between elapsed and
    /// remaining time, which makes room in it for the minus sign.
    private let showsRemainingTimeToggle: Bool
    private let clock: any LineClock
    private let ticker: LineTicker

    var accent: NSColor {
        get { slider.accent }
        set { slider.accent = newValue }
    }

    var onSeek: ((Double) -> Void)?
    /// Whether the labels read "0:00" at half strength while nothing plays,
    /// instead of showing nothing.
    var showsIdleClock = false {
        didSet {
            if showsIdleClock != oldValue {
                updateLabels()
            }
        }
    }

    /// Called on a click on the leading label; the owner writes the config,
    /// which sets `showRemainingTime` back here.
    var onToggleRemainingTime: (() -> Void)?

    /// Follows the config; clicks go through `onToggleRemainingTime`.
    var showRemainingTime = false {
        didSet {
            if showRemainingTime != oldValue {
                updateLabels()
                scheduleTick()
            }
        }
    }

    private lazy var buffered = ValueFollowing<BridgeTrackBuffered> {
        [weak self] held, arrival in
        self?.slider.show(held: held?.ranges ?? [], arrival: arrival)
    }
    /// The line the bar draws; `nil` while nothing plays.
    private var line: PlaybackLine?
    /// Set while the user drags the slider: the dragged position, shown until
    /// the drag ends. Nil means the leading label follows playback.
    private var draggingPositionMs: Int64?
    /// The drop that waits for playback to take its seek, which a line says
    /// by counting it: the time and the fill stay at the dropped position
    /// meanwhile. Screen state only.
    private var drop: SeekDrop?

    init(
        showsRemainingTimeToggle: Bool,
        accent: NSColor,
        clock: any LineClock
    ) {
        self.showsRemainingTimeToggle = showsRemainingTimeToggle
        self.clock = clock
        ticker = LineTicker(clock: clock)

        let font = NSFont.monospacedDigitSystemFont(
            ofSize: ThemeText.fine.macOSSize,
            weight: ThemeText.fine.platformWeight
        )
        let color = NSColor(Theme.textSecondary)

        // The leading label shows a minus sign for a countdown, and before
        // the track starts.
        elapsedField = TickingLabel(
            font: font,
            color: color,
            alignment: .right,
            width: .widest(DurationClock.widest(countsDown: true))
        )

        slider = SeekSlider(accent: accent, clock: clock)
        slider.setAccessibilityLabel(String(localized: "Position"))
        slider.translatesAutoresizingMaskIntoConstraints = false

        durationField = TickingLabel(
            font: font,
            color: color,
            alignment: .left,
            width: .widest(DurationClock.widest(countsDown: false))
        )

        super.init(frame: .zero)

        slider.target = self
        slider.action = #selector(sliderValueChanged(_:))
        slider.onSeekComplete = { [weak self] value in
            self?.seekCompleted(value)
        }

        if showsRemainingTimeToggle {
            let click = NSClickGestureRecognizer(
                target: self,
                action: #selector(elapsedTapped)
            )
            elapsedField.addGestureRecognizer(click)
        }

        let stack = NSStackView(views: [elapsedField, slider, durationField])
        stack.orientation = .horizontal
        stack.spacing = 11
        stack.translatesAutoresizingMaskIntoConstraints = false
        addSubview(stack)

        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: trailingAnchor),
            stack.centerYAnchor.constraint(equalTo: centerYAnchor),
        ])
        showLine()
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    // MARK: - Position updates

    /// Draw `line` from now on, over the parts of its track whose bytes are
    /// here, which `held` says while a library track plays.
    func follow(
        _ line: PlaybackLine?,
        held: LatestSource<BridgeTrackBuffered>?
    ) {
        if let held {
            buffered.follow(held)
        }
        else {
            buffered.stop()
            slider.show(held: [], arrival: .current)
        }
        guard line != self.line else { return }
        self.line = line
        if let waiting = drop, line.map(waiting.holds(over:)) != true {
            drop = nil
        }
        if line == nil {
            draggingPositionMs = nil
        }
        showLine()
    }

    func stopFollowing() {
        buffered.stop()
        ticker.stop()
    }

    /// Sets the fill, the labels and the labels' next change from the line.
    /// A track whose length is unknown has no fill to seek to, so the slider
    /// is disabled until one is known.
    private func showLine() {
        slider.isEnabled = line?.durationMs != nil
        if !slider.isDragging {
            slider.fill =
                drop.map { BarFill.stands($0.share) }
                ?? line?.fill(now: clock.now, mediaTime: clock.mediaTime)
                ?? .stands(0)
        }
        updateLabels()
        scheduleTick()
    }

    /// The labels change by themselves only while they show the line's own
    /// position.
    private func scheduleTick() {
        let follows = drop == nil && draggingPositionMs == nil
        ticker.schedule(
            follows ? line : nil,
            faces: showsRemaining ? .remaining : .elapsed
        ) { [weak self] in
            self?.updateLabels()
            self?.scheduleTick()
        }
    }

    private var showsRemaining: Bool {
        showsRemainingTimeToggle && showRemainingTime
    }

    // MARK: - Internal

    private static let idleLabelAlpha: CGFloat = 0.5

    /// Both labels come from one core projection, so they agree on which clock
    /// they show; during a drag the leading one reads the dragged position.
    private func updateLabels() {
        let positionMs = line.map {
            draggingPositionMs ?? drop?.positionMs
                ?? $0.positionMs(at: clock.now)
        }
        let key = LabelsShown(
            seconds: positionMs.map {
                ClockSeconds(positionMs: $0, durationMs: line?.durationMs)
            },
            showsRemaining: showsRemaining,
            showsIdleClock: showsIdleClock
        )
        guard key != labelsShown else { return }
        labelsShown = key
        guard let positionMs else {
            let idle =
                showsIdleClock
                ? bridgeSeekBar(
                    positionMs: 0,
                    durationMs: 0,
                    showRemaining: false
                )
                : nil
            elapsedField.show(elapsedText.text(for: idle?.leading))
            durationField.show(durationText.text(for: idle?.trailing))
            elapsedField.alphaValue = Self.idleLabelAlpha
            durationField.alphaValue = Self.idleLabelAlpha
            return
        }
        elapsedField.alphaValue = 1
        durationField.alphaValue = 1
        let clocks = bridgeSeekBar(
            positionMs: positionMs,
            durationMs: line?.durationMs,
            showRemaining: key.showsRemaining
        )
        elapsedField.show(elapsedText.text(for: clocks.leading))
        durationField.show(durationText.text(for: clocks.trailing))
    }

    @objc
    private func sliderValueChanged(_: SeekSlider) {
        guard slider.isDragging,
            let durationMs = line?.durationMs
        else {
            return
        }
        draggingPositionMs = Int64(slider.positionMs(forDuration: durationMs))
        updateLabels()
        scheduleTick()
    }

    /// The drop keeps the dragged position and fill on the bar until a line
    /// counts a seek past the ones before it: core names the seek's target
    /// as the position when it takes the seek.
    private func seekCompleted(_ value: Double) {
        if let line {
            drop = SeekDrop(share: value, on: line, after: drop)
        }
        draggingPositionMs = nil
        onSeek?(value)
        showLine()
    }

    @objc
    private func elapsedTapped() {
        onToggleRemainingTime?()
    }
}
