import BaeKit
import BaeKitServices
import BaeKitViews
import IosServices
import SwiftUI
import UIKit
import OSLog

private let logger = Logger.bae("IosFullPlayer")

/// What the full player's volume row shows.
public enum IosFullPlayerVolume {
    /// The slider at `level` (0 to 1).
    case level(PlaybackLevel)
    /// Playing on the receiver `receiver`, which takes no volume from bae:
    /// the line that names where the volume is set.
    case setOn(receiver: String)
}

/// What the full player shows of a track the library holds beyond its title:
/// its artist, its cover (nil draws the cover's tile with no picture) and
/// its track menu.
public struct IosFullPlayerLibraryTrack {
    let artist: String?
    let cover: ImageContent?
    let menu: IosTrackMenuActions

    public init(
        artist: String?,
        cover: ImageContent?,
        menu: IosTrackMenuActions
    ) {
        self.artist = artist
        self.cover = cover
        self.menu = menu
    }
}

/// The full player, as an iPhone opens it from the mini player: a card over
/// the whole screen with its grabber, the cover, the title over the artist
/// with More beside them, the line of how far the track has played with the time played and the
/// time left, previous, play or pause and next, the volume, and at its foot
/// Play on…, the queue and repeat. `waiting` turns a spinner in play's place
/// while the track waits on storage; a track the library no longer holds
/// (`library` nil) draws its title with the cover's tile and no More; with no `playOn` action the foot has no Play
/// on…, as while playing on other devices is off; `casting` draws Play on in
/// the accent while a receiver plays; a receiver that takes no volume from
/// bae names where the volume is set in place of the slider. More opens the
/// track menu of a track the library holds.
public struct IosFullPlayer: View {
    @CountsBody(IosFullPlayer.self)
    private var countsBody

    private let title: String
    private let library: IosFullPlayerLibraryTrack?
    private let isPlaying: Bool
    private let isWaiting: Bool
    private let isCasting: Bool
    private let playbackStore: PlaybackStore
    private let volume: IosFullPlayerVolume
    private let repeating: PlaybackRepeat
    private let actions: IosFullPlayerActions

    public init(
        title: String,
        library: IosFullPlayerLibraryTrack?,
        playing: Bool,
        waiting: Bool,
        casting: Bool,
        playbackStore: PlaybackStore,
        volume: IosFullPlayerVolume,
        repeating: PlaybackRepeat,
        actions: IosFullPlayerActions
    ) {
        self.title = title
        self.library = library
        self.isPlaying = playing
        self.isWaiting = waiting
        self.isCasting = casting
        self.playbackStore = playbackStore
        self.volume = volume
        self.repeating = repeating
        self.actions = actions
    }

    /// The grabber's size, as UIKit's sheet draws it.
    private static var grabberWidth: CGFloat { 36 }
    private static var grabberHeight: CGFloat { 5 }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        VStack(spacing: 0) {
            Capsule()
                .fill(Theme.hairlineStrong)
                .frame(width: Self.grabberWidth, height: Self.grabberHeight)
                .padding(.top, ThemeSpace.compact)
                .accessibilityHidden(true)
            VStack(spacing: 0) {
                Artwork(library?.cover, cornerRadius: ThemeRadius.cover)
                HStack(spacing: 0) {
                    VStack(alignment: .leading, spacing: 0) {
                        Text(verbatim: title)
                            .themeText(.contentTitle)
                        if let artist = library?.artist {
                            Text(verbatim: artist)
                                .themeText(.body)
                                .foregroundStyle(Theme.textSecondary)
                        }
                    }
                    .lineLimit(1)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .accessibilityElement(children: .combine)
                    if let library {
                        IosTrackMore(label: Text("More"), actions: library.menu)
                    }
                }
                .padding(.top, ThemeSpace.page)
                IosSeekBarContainer(playbackStore: playbackStore, onSeek: actions.seek)
                    .padding(.top, ThemeSpace.section)
                transport
                    .padding(.top, ThemeSpace.section)
                volumeRow
                    .padding(.top, ThemeSpace.section)
                Spacer(minLength: ThemeSpace.section)
                foot
                    .padding(.bottom, ThemeSpace.related)
            }
            .padding(.top, ThemeSpace.section)
            .padding(.horizontal, ThemeSpace.page)
        }
        .foregroundStyle(Theme.textPrimary)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Theme.background)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Text("Now playing"))
    }

    private var transport: some View {
        HStack(spacing: 0) {
            Spacer(minLength: 0)
            Self.button("backward.fill", Text("Previous"), action: actions.previous)
                .accessibilitySortPriority(2)
            Spacer(minLength: 0)
            Button(action: actions.playPause) {
                Group {
                    if isWaiting {
                        // The button stays Pause to VoiceOver, which reads
                        // the wait as its value, in the spec's words.
                        IosSpinner()
                            .accessibilityHidden(true)
                    }
                    else {
                        Image(systemName: isPlaying ? "pause.fill" : "play.fill")
                            .themeIcon(.large)
                    }
                }
                .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
                .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(isPlaying || isWaiting ? Text("Pause") : Text("Play"))
            .accessibilityValue(isWaiting ? Text("Downloading the track…") : Text(verbatim: ""))
            .accessibilitySortPriority(1)
            Spacer(minLength: 0)
            Self.button("forward.fill", Text("Next"), action: actions.next)
            Spacer(minLength: 0)
        }
        // On a screen laid out from right to left VoiceOver would read this row
        // from Next to Previous, so the row is a container that it reads by
        // the buttons' priorities.
        .accessibilityElement(children: .contain)
        .keepsPlaybackDirection()
    }

    @ViewBuilder
    private var volumeRow: some View {
        switch volume {
        case .level(let level):
            HStack(spacing: ThemeSpace.group) {
                Image(systemName: "speaker.wave.2.fill")
                    .themeIcon(.small)
                    .foregroundStyle(Theme.textSecondary)
                    .accessibilityHidden(true)
                // The row lays out the line at its thickness, as the board
                // does, and the line takes touches across a hit target.
                IosVolumeSlider(level: level)
                    .frame(maxWidth: .infinity)
                    .frame(height: ThemeSize.hitTarget)
                    .padding(
                        .vertical,
                        -(ThemeSize.hitTarget - IosVolumeSlider.thickness) / 2
                    )
            }
            .keepsPlaybackDirection()
        case .setOn(let receiver):
            Text("Volume is set on \(receiver)")
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
                .multilineTextAlignment(.center)
                .frame(maxWidth: .infinity)
        }
    }

    private var foot: some View {
        HStack(spacing: 0) {
            Spacer(minLength: 0)
            if let playOn = actions.playOn {
                Self.button("airplayvideo", Text("Play on…"), action: playOn)
                    .foregroundStyle(isCasting ? Theme.accent : Theme.textSecondary)
                Spacer(minLength: 0)
            }
            Self.button("list.bullet", Text("Queue"), action: actions.queue)
                .foregroundStyle(Theme.textSecondary)
            Spacer(minLength: 0)
            RepeatButton(repeating: repeating)
            Spacer(minLength: 0)
        }
    }

    private struct RepeatButton: View {
        @CountsBody(RepeatButton.self)
        private var countsBody
        let repeating: PlaybackRepeat
        @Environment(Playback.self)
        private var playback

        var body: some View {
            let mode = repeating.mode
            IosFullPlayer.button(
                mode == .track ? "repeat.1" : "repeat",
                Text("Repeat"),
                action: { playback.setRepeatMode(bridgeNextRepeatMode(mode: mode)) }
            )
            .foregroundStyle(mode == .off ? Theme.textSecondary : Theme.accent)
            .accessibilityValue(value(mode))
            .countsLayout(countsBody)
        }

        private func value(_ mode: BridgeRepeatMode) -> Text {
            switch mode {
            case .off: Text("Off")
            case .context: Text("All")
            case .track: Text("One")
            }
        }
    }

    private static func button(
        _ symbol: String,
        _ label: Text,
        action: @escaping () -> Void
    ) -> some View {
        Button(action: action) {
            Image(systemName: symbol)
                .themeIcon(.large)
                .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
                .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(label)
    }
}

/// What the full player's controls do.
public struct IosFullPlayerActions {
    let seek: (Double) -> Void
    let previous: () -> Void
    let playPause: () -> Void
    let next: () -> Void
    /// Open the Play on sheet; `nil` while playing on other devices is off.
    let playOn: (() -> Void)?
    let queue: () -> Void

    public init(
        seek: @escaping (Double) -> Void,
        previous: @escaping () -> Void,
        playPause: @escaping () -> Void,
        next: @escaping () -> Void,
        playOn: (() -> Void)?,
        queue: @escaping () -> Void
    ) {
        self.seek = seek
        self.previous = previous
        self.playPause = playPause
        self.next = next
        self.playOn = playOn
        self.queue = queue
    }
}

/// The level read changes on a write. UIKit moves the fill under the
/// finger between writes, without asking SwiftUI to lay out the player.
private struct IosVolumeSlider: UIViewRepresentable {
    /// The line's thickness, as the board draws it.
    static var thickness: CGFloat { 6 }

    let level: PlaybackLevel
    @Environment(Playback.self)
    private var playback
    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports

    func makeUIView(context _: Context) -> IosVolumeSliderView {
        IosVolumeSliderView()
    }

    func updateUIView(_ view: IosVolumeSliderView, context _: Context) {
        view.bar.accent = UIColor(Theme.textSecondary)
        view.live = playback.setVolumeLive
        view.cancel = playback.cancelVolumeDrag
        view.commit = { ended, finish in
            messages.perform(
                "set the volume",
                receive: { result in
                    finish()
                    if case .failure(let error) = result {
                        logger.reportIfBug(
                            error,
                            operation: "set the volume",
                            detail: "playback did not store the volume",
                            to: bugReports
                        )
                    }
                    return false
                }
            ) {
                try await playback.setVolume(ended)
            }
        }
        view.follow(level.volume)
    }
}

private final class IosVolumeSliderView: UIView {
    var live: ((Float) -> Void)?
    var cancel: (() -> Void)?
    var commit: ((Float, @escaping () -> Void) -> Void)?
    let bar = IosBarTrackView(
        thickness: IosVolumeSlider.thickness,
        squareFill: true,
        track: Theme.hairlineStrong
    )
    private let slider = IosSliderElementView(label: String(localized: "Volume"))
    private var reading: Float?
    private var percent: Int?
    private var sequence = 0
    private var writing: Int?
    private let pan = UIPanGestureRecognizer()

    init() {
        super.init(frame: .zero)
        bar.isAccessibilityElement = false
        bar.accessibilityElementsHidden = true
        addSubview(bar)
        addSubview(slider)
        slider.onIncrement = { [weak self] in self?.step(1) }
        slider.onDecrement = { [weak self] in self?.step(-1) }
        pan.addTarget(self, action: #selector(dragged))
        addGestureRecognizer(pan)
        addGestureRecognizer(UITapGestureRecognizer(target: self, action: #selector(tapped(_:))))
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        bar.frame = CGRect(
            x: 0,
            y: bounds.midY - bar.thickness / 2,
            width: bounds.width,
            height: bar.thickness
        )
        slider.frame = bar.frame
    }

    /// A drag that the slider leaves the screen under ends with no drop.
    override func willMove(toWindow newWindow: UIWindow?) {
        super.willMove(toWindow: newWindow)
        if newWindow == nil, pan.state == .began || pan.state == .changed {
            cancel?()
        }
    }

    func follow(_ volume: Float) {
        guard reading != volume else { return }
        reading = volume
        if writing == nil, pan.state != .began, pan.state != .changed {
            show(volume)
        }
    }

    private func show(_ volume: Float) {
        bar.share = Double(volume)
        slider.value = volume
        let rounded = Int((volume * 100).rounded())
        if percent != rounded {
            percent = rounded
            slider.accessibilityValue = (Double(rounded) / 100)
                .formatted(.percent.precision(.fractionLength(0)))
        }
    }

    private func share(_ gesture: UIGestureRecognizer) -> Float {
        guard bounds.width > 0 else { return slider.value }
        return Float(min(1, max(0, gesture.location(in: self).x / bounds.width)))
    }

    @objc
    private func dragged() {
        switch pan.state {
        case .began, .changed:
            let volume = share(pan)
            show(volume)
            live?(volume)
        case .ended:
            set(share(pan))
        case .cancelled:
            cancel?()
            if let reading { show(reading) }
        default: break
        }
    }

    @objc
    private func tapped(_ tap: UITapGestureRecognizer) {
        set(share(tap))
    }

    private func step(_ direction: Int) {
        set(min(1, max(0, (slider.value * 100 + Float(direction * 10)) / 100)))
    }

    private func set(_ volume: Float) {
        sequence += 1
        let write = sequence
        writing = write
        show(volume)
        commit?(volume) { [weak self] in
            guard let self, writing == write else { return }
            writing = nil
            if let reading, pan.state != .began, pan.state != .changed {
                show(reading)
            }
        }
    }
}

/// The player's seek bar, which reads the track's playback line here so that
/// a new line re-evaluates it alone.
private struct IosSeekBarContainer: View {
    @CountsBody(IosSeekBarContainer.self)
    private var countsBody

    let playbackStore: PlaybackStore
    let onSeek: (Double) -> Void

    var body: some View {
        IosSeekBar(line: playbackStore.trackLine, onSeek: onSeek)
            .countsLayout(countsBody)
    }
}
