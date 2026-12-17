import BaeKit
import BaeKitServices
import BaeKitViews
import IosServices
import SwiftUI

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
    private let repeatMode: BridgeRepeatMode
    private let actions: IosFullPlayerActions

    public init(
        title: String,
        library: IosFullPlayerLibraryTrack?,
        playing: Bool,
        waiting: Bool,
        casting: Bool,
        playbackStore: PlaybackStore,
        volume: IosFullPlayerVolume,
        repeatMode: BridgeRepeatMode,
        actions: IosFullPlayerActions
    ) {
        self.title = title
        self.library = library
        self.isPlaying = playing
        self.isWaiting = waiting
        self.isCasting = casting
        self.playbackStore = playbackStore
        self.volume = volume
        self.repeatMode = repeatMode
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
                PlayerSeekLine(playbackStore: playbackStore, onSeek: actions.seek)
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
            button("backward.fill", Text("Previous"), action: actions.previous)
            Spacer(minLength: 0)
            Button(action: actions.playPause) {
                Group {
                    if isWaiting {
                        IosSpinner()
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
            Spacer(minLength: 0)
            button("forward.fill", Text("Next"), action: actions.next)
            Spacer(minLength: 0)
        }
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
                IosVolumeLine(level: level)
            }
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
                button("airplayvideo", Text("Play on…"), action: playOn)
                    .foregroundStyle(isCasting ? Theme.accent : Theme.textSecondary)
                Spacer(minLength: 0)
            }
            button("list.bullet", Text("Queue"), action: actions.queue)
                .foregroundStyle(Theme.textSecondary)
            Spacer(minLength: 0)
            button(
                repeatMode == .track ? "repeat.1" : "repeat",
                Text("Repeat"),
                action: { actions.setRepeat(bridgeNextRepeatMode(mode: repeatMode)) }
            )
            .foregroundStyle(repeatMode == .off ? Theme.textSecondary : Theme.accent)
            .accessibilityValue(repeatValue)
            Spacer(minLength: 0)
        }
    }

    /// What VoiceOver reads of the repeat button's mode.
    private var repeatValue: Text {
        switch repeatMode {
        case .off: Text("Off")
        case .context: Text("All")
        case .track: Text("One")
        }
    }

    private func button(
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
    /// Set the repeat mode to the one given.
    let setRepeat: (BridgeRepeatMode) -> Void

    public init(
        seek: @escaping (Double) -> Void,
        previous: @escaping () -> Void,
        playPause: @escaping () -> Void,
        next: @escaping () -> Void,
        playOn: (() -> Void)?,
        queue: @escaping () -> Void,
        setRepeat: @escaping (BridgeRepeatMode) -> Void
    ) {
        self.seek = seek
        self.previous = previous
        self.playPause = playPause
        self.next = next
        self.playOn = playOn
        self.queue = queue
        self.setRepeat = setRepeat
    }
}

/// The volume's line: filled as far as the level, which a drag along it
/// moves. The drag moves the output as it goes and sets the level it ends
/// on, and the line shows that level until the set returns.
private struct IosVolumeLine: View {
    @CountsBody(IosVolumeLine.self)
    private var countsBody

    let level: PlaybackLevel
    @Environment(Playback.self)
    private var playback
    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports

    private enum Adjustment {
        case dragging(Float)
        case writing(Float, sequence: Int)

        var volume: Float {
            switch self {
            case .dragging(let value), .writing(let value, _): value
            }
        }
    }

    @State
    private var adjustment: Adjustment?
    @State
    private var sequence = 0

    private var volume: Float { adjustment?.volume ?? level.volume }

    /// How far one swipe of VoiceOver's adjust moves the level.
    private static var adjustStep: Float { 0.1 }
    private static var thickness: CGFloat { 6 }

    var body: some View {
        GeometryReader { geometry in
            let shown = CGFloat(volume)
            Capsule()
                .fill(Theme.hairlineStrong)
                .overlay(alignment: .leading) {
                    Capsule()
                        .fill(Theme.textSecondary)
                        .frame(width: geometry.size.width * min(1, max(0, shown)))
                }
                .frame(height: Self.thickness)
                .frame(maxHeight: .infinity)
                .contentShape(.rect)
                .gesture(
                    DragGesture(minimumDistance: 0)
                        .onChanged { drag in
                            let at = share(drag.location.x, of: geometry.size.width)
                            adjustment = .dragging(at)
                            playback.setVolumeLive(at)
                        }
                        .onEnded { drag in
                            set(share(drag.location.x, of: geometry.size.width))
                        }
                )
        }
        .frame(height: ThemeSize.hitTarget)
        .overlay {
            IosSliderElement(
                label: String(localized: "Volume"),
                value: volume,
                spoken: volume.formatted(.percent.precision(.fractionLength(0))),
                onIncrement: { set(min(1, volume + Self.adjustStep)) },
                onDecrement: { set(max(0, volume - Self.adjustStep)) }
            )
        }
        .onDisappear {
            adjustment = nil
        }
        .countsLayout(countsBody)
    }

    private func share(_ x: CGFloat, of width: CGFloat) -> Float {
        guard width > 0 else { return 0 }
        return Float(min(1, max(0, x / width)))
    }

    private func set(_ ended: Float) {
        sequence += 1
        let write = sequence
        adjustment = .writing(ended, sequence: write)
        messages.perform(
            "set the volume",
            receive: { result in
                // A new drag can start before the previous write returns.
                if case .writing(_, write) = adjustment {
                    adjustment = nil
                }
                if case .failure(let error) = result {
                    bugReports.report(
                        operation: "set the volume",
                        detail: String(reflecting: error)
                    )
                }
                return false
            }
        ) {
            try await playback.setVolume(ended)
        }
    }
}

/// The player's seek line, which reads the track's playback line here so that
/// a new line re-evaluates it alone.
private struct PlayerSeekLine: View {
    @CountsBody(PlayerSeekLine.self)
    private var countsBody

    let playbackStore: PlaybackStore
    let onSeek: (Double) -> Void

    var body: some View {
        IosSeekLine(line: playbackStore.trackLine, onSeek: onSeek)
            .countsLayout(countsBody)
    }
}
