import BaeKit
import SwiftUI

/// What a track row's More menu runs.
struct IosTrackRowActions {
    let play: () -> Void
    let playNext: () -> Void
    let addToQueue: () -> Void
    /// Opens the playlists the track can go into; nil while the person can
    /// make no playlist.
    var addToPlaylist: (() -> Void)?
}

/// One track of an album: its lead (the track's number, or on the current
/// track the speaker while it plays and play while it is paused), its title,
/// in the accent on the current track, over the artist when it differs from
/// the album's and the work it records, its length, and More with Play next,
/// Add to queue and, while the person can make playlists, Add to playlist…. A tap on the row plays from the track. A hairline runs
/// above the row from its text unless it is `first` in its run.
struct IosTrackRow: View {
    private let position: String
    private let title: String
    private let artist: String?
    private let work: String?
    private let duration: String
    private let isCurrent: Bool
    private let isPlaying: Bool
    private let isFirst: Bool
    private let actions: IosTrackRowActions

    init(
        position: String,
        title: String,
        artist: String?,
        work: String?,
        duration: String,
        current: Bool,
        playing: Bool,
        first: Bool,
        actions: IosTrackRowActions
    ) {
        self.position = position
        self.title = title
        self.artist = artist
        self.work = work
        self.duration = duration
        self.isCurrent = current
        self.isPlaying = playing
        self.isFirst = first
        self.actions = actions
    }

    var body: some View {
        HStack(spacing: ThemeSpace.related) {
            Button(action: actions.play) {
                HStack(spacing: ThemeSpace.related) {
                    lead
                    VStack(alignment: .leading, spacing: 0) {
                        Text(verbatim: title)
                            .themeText(.body)
                            .foregroundStyle(isCurrent ? Theme.accent : Theme.textPrimary)
                        if let artist {
                            Text(verbatim: artist)
                                .themeText(.detail)
                                .foregroundStyle(Theme.textSecondary)
                        }
                        if let work {
                            Text(verbatim: work)
                                .themeText(.detail)
                                .foregroundStyle(Theme.textSecondary)
                        }
                    }
                    .lineLimit(1)
                    .padding(.vertical, ThemeSpace.fieldInset)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    Text(verbatim: duration)
                        .themeText(.detail)
                        .monospacedDigit()
                        .foregroundStyle(Theme.textSecondary)
                }
                .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityElement(children: .combine)
            Menu {
                Button(action: actions.playNext) { Text("Play next") }
                Button(action: actions.addToQueue) { Text("Add to queue") }
                if let addToPlaylist = actions.addToPlaylist {
                    Button(action: addToPlaylist) { Text("Add to playlist…") }
                }
            } label: {
                Image(systemName: "ellipsis")
                    .themeIcon(.medium)
                    .foregroundStyle(Theme.textSecondary)
                    .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
                    .contentShape(.rect)
            }
            .accessibilityLabel(Text("Options for \(title)"))
        }
        .padding(.leading, ThemeSpace.edge)
        .frame(minHeight: ThemeSize.hitTarget)
        .overlay(alignment: .top) {
            Rectangle()
                .fill(Theme.hairline)
                .frame(height: ThemeSpace.hairline)
                .padding(.leading, ThemeSpace.edge + ThemeSize.lead + ThemeSpace.related)
                .opacity(isFirst ? 0 : 1)
                .accessibilityHidden(true)
        }
    }

    @ViewBuilder
    private var lead: some View {
        Group {
            if isCurrent {
                Image(systemName: isPlaying ? "speaker.wave.2.fill" : "play.fill")
                    .themeIcon(.medium)
                    .foregroundStyle(Theme.accent)
                    .accessibilityLabel(isPlaying ? Text("Now playing") : Text("Paused"))
            }
            else {
                Text(verbatim: position)
                    .themeText(.body)
                    .monospacedDigit()
                    .foregroundStyle(Theme.textSecondary)
            }
        }
        .frame(width: ThemeSize.lead)
    }
}
