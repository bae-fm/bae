import BaeKit
import SwiftUI

/// What a list adds to the track menu under a divider, in red: its own
/// removal, such as Remove from playlist.
struct IosTrackRemoval {
    let label: Text
    let run: () -> Void
}

/// What a track menu runs. Every list offers the same actions through one
/// menu: Play, Play next, Add to queue, Add to playlist… (while the person
/// can make playlists), Credits, Go to album (in every list but the album
/// page), then the list's own removal.
struct IosTrackMenuActions {
    /// Plays the track's release from it; nil for the track the full player
    /// plays.
    var play: (() -> Void)?
    let playNext: () -> Void
    let addToQueue: () -> Void
    /// Opens the playlists the track can go into; nil while the person can
    /// make no playlist.
    var addToPlaylist: (() -> Void)?
    /// Opens the track's credits.
    let credits: () -> Void
    /// Opens the track's album; nil on the album page.
    var goToAlbum: (() -> Void)?
    var remove: IosTrackRemoval?
}

/// The items of a track menu for `actions`, in order. The list's own removal
/// is in red under a divider (`divided`); an accessibility action list draws
/// no divider.
struct IosTrackMenuItems: View {
    let actions: IosTrackMenuActions
    var divided = true

    var body: some View {
        if let play = actions.play {
            Button(action: play) { Text("Play") }
        }
        Button(action: actions.playNext) { Text("Play next") }
        Button(action: actions.addToQueue) { Text("Add to queue") }
        if let addToPlaylist = actions.addToPlaylist {
            Button(action: addToPlaylist) { Text("Add to playlist…") }
        }
        Button(action: actions.credits) { Text("Credits") }
        if let goToAlbum = actions.goToAlbum {
            Button(action: goToAlbum) { Text("Go to album") }
        }
        if let remove = actions.remove {
            if divided {
                Divider()
            }
            Button(role: .destructive, action: remove.run) { remove.label }
        }
    }
}

/// A track's More: the ellipsis, which VoiceOver names `label`, opening the
/// track menu for `actions`. Only the full player draws it: every track row
/// opens its menu with a long press.
struct IosTrackMore: View {
    let label: Text
    let actions: IosTrackMenuActions

    var body: some View {
        Menu {
            IosTrackMenuItems(actions: actions)
        } label: {
            Image(systemName: "ellipsis")
                .themeIcon(.large)
                .foregroundStyle(Theme.textSecondary)
                .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
                .contentShape(.rect)
        }
        .accessibilityLabel(label)
    }
}
