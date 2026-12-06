import AppKit
import BaeKit

/// The stream a seek bar draws: the playing track's position over the
/// parts of it whose bytes are here, or the shot's position.
enum SeekBarSource {
    case track(
        LatestSource<BridgeTrackPosition>,
        buffered: LatestSource<BridgeTrackBuffered>
    )
    case preview(LatestSource<BridgePreviewPosition>)
}

/// One position as the bar draws it, from either stream.
private struct SeekPosition: Equatable {
    let progress: Double
    let positionMs: Int64
    /// `nil` when the track's length is unknown.
    let durationMs: UInt64?
    /// How many seeks playback has taken of the track or clip.
    let seeks: UInt64
}

/// The stream a bar follows: a track's position or a preview's.
private enum FollowedStream: Equatable {
    case track(LatestSource<BridgeTrackPosition>)
    case preview(LatestSource<BridgePreviewPosition>)
}

/// The stream a bar follows and the position a drop named on it, which the
/// bar keeps drawing until playback takes the seek: the drop's position,
/// fill and the count of seeks playback had taken then.
private struct Followed {
    let stream: FollowedStream
    var dropped: SeekPosition?
}

/// What the time labels are worked out from: the seconds their clocks read,
/// or none while nothing plays, and the two settings that change the words.
private struct LabelsShown: Equatable {
    let seconds: ClockSeconds?
    let showsRemaining: Bool
    let showsIdleClock: Bool
}

/// A seek slider between its time labels, set straight from its position
/// stream once per display frame rather than through SwiftUI observation,
/// since core sends positions about as often as the display draws frames.
final class SeekBarNSView: NSView {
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
            }
        }
    }

    private(set) lazy var tracks = FrameFollowing<BridgeTrackPosition>(
        view: self
    ) { [weak self] position in
        self?
            .show(
                position.map {
                    SeekPosition(
                        progress: $0.progress,
                        positionMs: $0.positionMs,
                        durationMs: $0.durationMs,
                        seeks: $0.seeks
                    )
                }
            )
    }
    private(set) lazy var buffered = FrameFollowing<BridgeTrackBuffered>(
        view: self
    ) { [weak self] held in
        self?.slider.held = held?.ranges ?? []
    }
    private(set) lazy var previews = FrameFollowing<BridgePreviewPosition>(
        view: self
    ) { [weak self] position in
        self?
            .show(
                position.map {
                    SeekPosition(
                        progress: $0.progress,
                        positionMs: Int64($0.positionMs),
                        durationMs: $0.durationMs,
                        seeks: $0.seeks
                    )
                }
            )
    }
    /// What the stream last said; `nil` while it holds nothing.
    private var position: SeekPosition?
    /// Set while the user drags the slider: the dragged position, shown until
    /// the drag ends. Nil means the leading label follows playback.
    private var draggingPositionMs: Int64?
    /// The stream the bar follows, with the drop that waits for playback to
    /// take its seek, which the stream says by counting it: the time and the
    /// fill stay at the dropped position while the stream still sends the
    /// playing one. A drop never outlives its stream. Screen state only.
    private var followed: Followed?

    init(showsRemainingTimeToggle: Bool, accent: NSColor) {
        self.showsRemainingTimeToggle = showsRemainingTimeToggle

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

        slider = SeekSlider(accent: accent)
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
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    // MARK: - Position updates

    /// Draw `source` from now on, or nothing.
    func follow(_ source: SeekBarSource?) {
        switch source {
        case .track(let source, let held):
            follow(stream: .track(source))
            previews.stop()
            tracks.follow(source)
            buffered.follow(held)
        case .preview(let source):
            follow(stream: .preview(source))
            tracks.stop()
            buffered.stop()
            slider.held = []
            previews.follow(source)
        case nil:
            followed = nil
            tracks.stop()
            buffered.stop()
            previews.stop()
            slider.held = []
            show(nil)
        }
    }

    private func follow(stream: FollowedStream) {
        if stream != followed?.stream {
            followed = Followed(stream: stream, dropped: nil)
        }
    }

    func stopFollowing() {
        tracks.stop()
        buffered.stop()
        previews.stop()
    }

    /// Position, duration, and progress always belong to the same value. A
    /// track whose length is unknown has no fill to seek to, so the slider is
    /// disabled until one is known.
    private func show(_ position: SeekPosition?) {
        self.position = position
        guard let shown = position else {
            slider.isEnabled = false
            slider.value = 0
            draggingPositionMs = nil
            followed?.dropped = nil
            updateLabels()
            return
        }
        if let held = followed?.dropped?.seeks, shown.seeks > held {
            followed?.dropped = nil
        }
        slider.isEnabled = shown.durationMs != nil
        if !slider.isDragging {
            slider.value = (followed?.dropped ?? shown).progress
        }
        updateLabels()
    }

    // MARK: - Internal

    private static let idleLabelAlpha: CGFloat = 0.5

    /// Both labels come from one core projection, so they agree on which clock
    /// they show; during a drag the leading one reads the dropped position.
    private func updateLabels() {
        let key = LabelsShown(
            seconds: position.map {
                ClockSeconds(
                    positionMs: draggingPositionMs
                        ?? followed?.dropped?.positionMs ?? $0.positionMs,
                    durationMs: $0.durationMs
                )
            },
            showsRemaining: showsRemainingTimeToggle && showRemainingTime,
            showsIdleClock: showsIdleClock
        )
        guard key != labelsShown else { return }
        labelsShown = key
        guard let shown = position else {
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
            positionMs: draggingPositionMs ?? followed?.dropped?.positionMs
                ?? shown.positionMs,
            durationMs: shown.durationMs,
            showRemaining: key.showsRemaining
        )
        elapsedField.show(elapsedText.text(for: clocks.leading))
        durationField.show(durationText.text(for: clocks.trailing))
    }

    @objc
    private func sliderValueChanged(_: SeekSlider) {
        guard slider.isDragging,
            let durationMs = position?.durationMs
        else {
            return
        }
        draggingPositionMs = Int64(slider.positionMs(forDuration: durationMs))
        updateLabels()
    }

    /// The drop keeps the dragged position and fill on the bar until the
    /// stream counts a seek past the one it showed at the drop: core names
    /// the seek's target as the position when it takes the seek, and every
    /// view drawing the track shows it from the next frame.
    private func seekCompleted(_ value: Double) {
        if followed != nil, let shown = position,
            let durationMs = shown.durationMs
        {
            followed?.dropped = SeekPosition(
                progress: value,
                positionMs: draggingPositionMs
                    ?? Int64(slider.positionMs(forDuration: durationMs)),
                durationMs: durationMs,
                seeks: shown.seeks
            )
        }
        draggingPositionMs = nil
        onSeek?(value)
        updateLabels()
    }

    @objc
    private func elapsedTapped() {
        onToggleRemainingTime?()
    }
}
