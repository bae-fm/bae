import AppKit
import BaeKit
import MacComponents
import SwiftUI

/// A compact, display-only playback readout: a slim accent bar plus an elapsed
/// label, moving along the playing track's line as `SeekBarNSView` does.
/// Unlike the seek bar it takes no input: the queue panel's now-playing card
/// shows where playback is; seeking stays with the transport bar, and a seek
/// made there shows here too, since its line starts at the seek's target.
final class ProgressStripNSView: NSView {
    private let bar: PlaybackTrackNSView
    private let clock: any LineClock
    private let ticker: LineTicker
    /// The line the strip draws; `nil` while there is none.
    private var line: PlaybackLine?

    var accent: NSColor {
        get { bar.accent }
        set { bar.accent = newValue }
    }
    private let elapsedField: TickingLabel
    /// The label's text, which renders again only when its clock changes.
    private var elapsedText = ShownText.clock()
    /// What the label was last worked out from; it changes again only when
    /// the clock's seconds do.
    private var labelSeconds: ClockSeconds?

    init(accent: NSColor, clock: any LineClock) {
        self.clock = clock
        ticker = LineTicker(clock: clock)
        bar = PlaybackTrackNSView(accent: accent, clock: clock)
        bar.setAccessibilityLabel(String(localized: "Playback position"))
        let font = NSFont.monospacedDigitSystemFont(
            ofSize: ThemeText.fine.macOSSize,
            weight: ThemeText.fine.platformWeight
        )
        elapsedField = TickingLabel(
            font: font,
            color: NSColor(Theme.textSecondary),
            alignment: .right,
            width: .widest(DurationClock.widest(countsDown: true))
        )
        bar.translatesAutoresizingMaskIntoConstraints = false

        super.init(frame: .zero)

        let stack = NSStackView(views: [bar, elapsedField])
        stack.orientation = .horizontal
        stack.spacing = 8
        stack.translatesAutoresizingMaskIntoConstraints = false
        addSubview(stack)

        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: trailingAnchor),
            stack.centerYAnchor.constraint(equalTo: centerYAnchor),
            bar.heightAnchor.constraint(
                equalToConstant: ProgressTrackNSView.trackHeight
            ),
        ])
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    // MARK: - Position updates

    /// Draw `line` from now on, or nothing.
    func follow(_ line: PlaybackLine?) {
        guard line != self.line else { return }
        self.line = line
        bar.fill =
            line?.fill(now: clock.now, mediaTime: clock.mediaTime)
            ?? .stands(0)
        updateLabel()
        scheduleTick()
    }

    func stopFollowing() {
        ticker.stop()
    }

    private func scheduleTick() {
        ticker.schedule(line, faces: .elapsed) { [weak self] in
            self?.updateLabel()
            self?.scheduleTick()
        }
    }

    /// Sets the label to where the line is now, or empties it.
    private func updateLabel() {
        guard let line else {
            labelSeconds = nil
            elapsedField.show("")
            return
        }
        let positionMs = line.positionMs(at: clock.now)
        let seconds = ClockSeconds(
            positionMs: positionMs,
            durationMs: line.durationMs
        )
        guard seconds != labelSeconds else { return }
        labelSeconds = seconds
        let clocks = bridgeSeekBar(
            positionMs: positionMs,
            durationMs: line.durationMs,
            showRemaining: false
        )
        elapsedField.show(elapsedText.text(for: clocks.leading))
    }
}

// MARK: - SwiftUI bridge

struct ProgressStripRepresentable: NSViewRepresentable {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.lineClock)
    private var clock
    /// The line the playing track follows; `nil` while no track plays.
    let line: PlaybackLine?

    func makeNSView(context _: Context) -> ProgressStripNSView {
        let view = ProgressStripNSView(
            accent: NSColor(accent.color(in: colorScheme)),
            clock: clock
        )
        view.follow(line)
        return view
    }

    func updateNSView(_ view: ProgressStripNSView, context _: Context) {
        view.accent = NSColor(accent.color(in: colorScheme))
        view.follow(line)
    }

    static func dismantleNSView(
        _ view: ProgressStripNSView,
        coordinator _: ()
    ) {
        view.stopFollowing()
    }
}
