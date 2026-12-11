import BaeKit
import BaeKitViews
import SwiftUI

/// What a list adds to the track menu under a divider, in red: its own
/// removal, such as Remove from playlist.
public struct IosTrackRemoval {
    let label: Text
    let run: () -> Void

    public init(
        label: Text,
        run: @escaping () -> Void
    ) {
        self.label = label
        self.run = run
    }
}

/// What a track menu runs. Every list offers the same actions through one
/// menu: Play, Play next, Add to queue, Add to playlist… (while the person
/// can make playlists), Credits, Go to album (in every list but the album
/// page), then the list's own removal.
public struct IosTrackMenuActions {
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

    public init(
        play: (() -> Void)? = nil,
        playNext: @escaping () -> Void,
        addToQueue: @escaping () -> Void,
        addToPlaylist: (() -> Void)? = nil,
        credits: @escaping () -> Void,
        goToAlbum: (() -> Void)? = nil,
        remove: IosTrackRemoval? = nil
    ) {
        self.play = play
        self.playNext = playNext
        self.addToQueue = addToQueue
        self.addToPlaylist = addToPlaylist
        self.credits = credits
        self.goToAlbum = goToAlbum
        self.remove = remove
    }
}

/// One line of a track menu.
struct IosTrackMenuLine: Identifiable {
    let id: Int
    let kind: IosTrackMenuLineKind
}

enum IosTrackMenuLineKind {
    /// The space with a hairline between the menu's actions and the list's
    /// own removal.
    case divider
    case action(Text, destructive: Bool, run: () -> Void)
}

extension IosTrackMenuActions {
    /// The menu's lines, in order: Play (when the menu has it), Play next,
    /// Add to queue, Add to playlist… (while the person can make playlists),
    /// Credits, Go to album (in every list but the album page), then the
    /// list's own removal in red under a divider.
    var lines: [IosTrackMenuLine] {
        var lines: [IosTrackMenuLine] = []
        func add(_ title: Text, destructive: Bool = false, _ run: @escaping () -> Void) {
            lines.append(
                IosTrackMenuLine(
                    id: lines.count,
                    kind: .action(title, destructive: destructive, run: run)
                )
            )
        }
        if let play { add(Text("Play"), play) }
        add(Text("Play next"), playNext)
        add(Text("Add to queue"), addToQueue)
        if let addToPlaylist { add(Text("Add to playlist…"), addToPlaylist) }
        add(Text("Credits"), credits)
        if let goToAlbum { add(Text("Go to album"), goToAlbum) }
        if let remove {
            lines.append(IosTrackMenuLine(id: lines.count, kind: .divider))
            add(remove.label, destructive: true, remove.run)
        }
        return lines
    }
}

/// The items of a track menu for `actions`, in order. The list's own removal
/// is in red under a divider (`divided`); an accessibility action list draws
/// no divider.
struct IosTrackMenuItems: View {
    @CountsBody(IosTrackMenuItems.self)
    private var countsBody

    let actions: IosTrackMenuActions
    var divided = true

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        ForEach(actions.lines) { line in
            switch line.kind {
            case .divider:
                if divided {
                    Divider()
                }
            case .action(let title, let destructive, let run):
                if destructive {
                    Button(role: .destructive, action: run) { title }
                }
                else {
                    Button(action: run) { title }
                }
            }
        }
    }
}

/// A track's More: the ellipsis, which VoiceOver names `label`, opening the
/// track menu for `actions`. Only the full player draws it: every track row
/// opens its menu with a long press.
struct IosTrackMore: View {
    @CountsBody(IosTrackMore.self)
    private var countsBody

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
        // iOS opens the menu upward where it fits and then lists its items in
        // reverse; the spec fixes their order.
        .menuOrder(.fixed)
        .accessibilityLabel(label)
        .countsLayout(countsBody)
    }
}
