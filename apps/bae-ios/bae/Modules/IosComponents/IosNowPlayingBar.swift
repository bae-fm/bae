import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// What the now-playing bar shows in the track's place.
public enum IosNowPlayingTrack {
    /// The track's cover, title and artist, or in the artist's place, after
    /// the Play on glyph in the accent, the receiver that plays it.
    case track(title: String, artist: String?, cover: ImageContent?, casting: String?)
    /// Why bae could not read what plays.
    case failed(String)
}

extension IosNowPlayingBar {
    /// The bar inset from its screen's sides and foot, as the boards place it
    /// over a screen. A screen with nothing playing gets no bar and so no
    /// margin.
    public func iosMiniPlayerMargins() -> some View {
        padding(.horizontal, ThemeSpace.related)
            .padding(.bottom, ThemeSpace.related)
    }
}

extension View {
    /// Places the mini player at the foot of the screen, after its content
    /// in reading order. Hides the mini player while the keyboard is open.
    public func iosMiniPlayerInset<MiniPlayer: View>(
        @ViewBuilder miniPlayer: () -> MiniPlayer
    ) -> some View {
        safeAreaInset(edge: .bottom, spacing: 0) {
            miniPlayer()
                .modifier(IosMiniPlayerPlacement())
                .accessibilitySortPriority(-1)
        }
    }
}

/// Places the mini player, and drops it while the keyboard is open: the
/// screen's foot inset would otherwise lift it above the keyboard, where the
/// boards and the Android app leave it under the keyboard.
private struct IosMiniPlayerPlacement: ViewModifier {
    @State
    private var isKeyboardOpen = false

    func body(content: Content) -> some View {
        VStack(spacing: 0) {
            if !isKeyboardOpen {
                content
            }
            // Listens while the bar is gone: a view with no content may
            // never receive the notification that the keyboard closed.
            Color.clear.frame(width: 0, height: 0)
                .onReceive(
                    NotificationCenter.default.publisher(
                        for: UIResponder.keyboardWillShowNotification
                    )
                ) { _ in
                    if !isKeyboardOpen { isKeyboardOpen = true }
                }
                .onReceive(
                    NotificationCenter.default.publisher(
                        for: UIResponder.keyboardWillHideNotification
                    )
                ) { _ in
                    if isKeyboardOpen { isKeyboardOpen = false }
                }
                .accessibilityHidden(true)
        }
    }
}

/// The playing track in a bar that floats over the foot of a library screen:
/// its cover, title and artist, then play or pause and next, and a line along
/// its foot filled as far as the track has played, which runs along the
/// track's playback line. `waiting` turns a spinner in play's place
/// while the track waits on storage. A tap on the track runs `onOpen`, which
/// opens the full player.
public struct IosNowPlayingBar: View {
    @CountsBody(IosNowPlayingBar.self)
    private var countsBody

    private let track: IosNowPlayingTrack
    private let isPlaying: Bool
    private let isWaiting: Bool
    private let playbackStore: PlaybackStore
    private let onPlayPause: () -> Void
    private let onNext: () -> Void
    private let onOpen: () -> Void

    /// The played line's thickness, as the board draws it.
    private static var lineThickness: CGFloat { 2 }

    public init(
        track: IosNowPlayingTrack,
        playing: Bool,
        waiting: Bool,
        playbackStore: PlaybackStore,
        onPlayPause: @escaping () -> Void,
        onNext: @escaping () -> Void,
        onOpen: @escaping () -> Void
    ) {
        self.track = track
        self.isPlaying = playing
        self.isWaiting = waiting
        self.playbackStore = playbackStore
        self.onPlayPause = onPlayPause
        self.onNext = onNext
        self.onOpen = onOpen
    }

    public var body: some View {
        HStack(spacing: ThemeSpace.related) {
            info
                .frame(maxWidth: .infinity, alignment: .leading)
            HStack(spacing: ThemeSpace.related) {
                Button(action: onPlayPause) {
                    Color.clear
                        .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(isPlaying || isWaiting ? Text("Pause") : Text("Play"))
                // The spinner or the icon is drawn over the button, so that the
                // spinner is the progress bar Loading of its own, not a part of
                // the button, and VoiceOver reads it after Pause, as the board
                // lists them.
                .overlay {
                    if isWaiting {
                        IosSpinner()
                            .allowsHitTesting(false)
                            .accessibilitySortPriority(-1)
                    }
                    else {
                        Image(systemName: isPlaying ? "pause.fill" : "play.fill")
                            .themeIcon(.large)
                            .accessibilityHidden(true)
                            .allowsHitTesting(false)
                    }
                }
                .accessibilityElement(children: .contain)
                Button(action: onNext) {
                    Image(systemName: "forward.fill")
                        .themeIcon(.large)
                        .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(Text("Next"))
            }
            // A container of their own, so that VoiceOver reads Play before
            // Next on a screen laid out from right to left too.
            .accessibilityElement(children: .contain)
            .keepsPlaybackDirection()
        }
        .foregroundStyle(Theme.textPrimary)
        .padding(ThemeSpace.related)
        .overlay(alignment: .bottom) {
            if case .track = track {
                IosPlayedLineContainer(playbackStore: playbackStore, thickness: Self.lineThickness)
                    .frame(height: Self.lineThickness)
                    .accessibilityHidden(true)
            }
        }
        .background(Theme.surfaceElevated)
        .clipShape(.rect(cornerRadius: ThemeRadius.panel, style: .circular))
        // The container comes after the padding and the background, so that
        // the accessibility tree has the bar's whole drawn box, which covers
        // the rows under it from its top edge, as the boards place it.
        .accessibilityElement(children: .contain)
        .shadow(color: Theme.shadow, radius: 16, y: 8)
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var info: some View {
        switch track {
        case .failed(let line):
            Text(verbatim: line)
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
                .frame(minHeight: ThemeSize.barArtwork)
                .padding(.leading, ThemeSpace.related)
                // Read before Play and Next, whose frames start higher.
                .accessibilitySortPriority(1)
        case .track(let title, let artist, let cover, let casting):
            Button(action: onOpen) {
                trackInfo(title: title, artist: artist, cover: cover, casting: casting)
            }
            .buttonStyle(.plain)
        }
    }

    private func trackInfo(
        title: String,
        artist: String?,
        cover: ImageContent?,
        casting: String?
    ) -> some View {
        HStack(spacing: ThemeSpace.group) {
            Artwork(cover)
                .frame(width: ThemeSize.barArtwork, height: ThemeSize.barArtwork)
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: title)
                    .themeText(.body)
                if let casting {
                    HStack(spacing: ThemeSpace.inline) {
                        Image(systemName: "airplayvideo")
                            .themeIcon(.small)
                        Text(verbatim: casting)
                    }
                    .themeText(.detail)
                    .foregroundStyle(Theme.accent)
                }
                else if let artist {
                    Text(verbatim: artist)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
            }
            .lineLimit(1)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .contentShape(.rect)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(trackName(title: title, artist: artist))
    }

    /// What VoiceOver calls the track: what plays and who it is by, or its
    /// title alone when no artist is credited.
    private func trackName(title: String, artist: String?) -> Text {
        guard let artist else { return Text(verbatim: title) }
        return Text("Now playing, \(title) by \(artist)")
    }
}

/// The bar's line, which reads the track's playback line here so that a new
/// line re-evaluates it alone.
private struct IosPlayedLineContainer: View {
    @CountsBody(IosPlayedLineContainer.self)
    private var countsBody

    let playbackStore: PlaybackStore
    let thickness: CGFloat

    var body: some View {
        IosPlayedLine(line: playbackStore.trackLine, thickness: thickness)
            .countsLayout(countsBody)
    }
}
