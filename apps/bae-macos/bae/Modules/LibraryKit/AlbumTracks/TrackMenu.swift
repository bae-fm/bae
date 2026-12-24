import BaeKit
import BaeKitViews
import MacServices

/// Where a list's own menu item takes a track out of: a playlist the person
/// owns, or the queue.
public enum TrackRemoval {
    case fromPlaylist(() -> Void)
    case fromQueue(() -> Void)
}

/// A track row's menu. On a row among several picked tracks it plays,
/// queues and adds to a playlist every picked track; on any other row it
/// plays, queues, rates, adds to a playlist, opens the credits of and saves
/// the row's track alone. A list other than the album page adds Go to album,
/// and a playlist the person owns or the queue adds the track's removal.
public struct TrackMenu: MacMenuPart {
    let trackId: String
    /// The tracks the menu acts on: every picked track when the row is
    /// among several, else the row's track alone.
    let targets: [String]
    /// What the menu does with several picked tracks, or `nil` where the
    /// list does not let the person pick tracks.
    let picking: PickedTrackActions?
    /// Play the track, or `nil` for the track that is playing, whose menu has
    /// no Play.
    let onPlay: (() -> Void)?
    let onAddNext: (String) -> Void
    let onAddToQueue: (String) -> Void
    let onExportTrack: (String) -> Void
    /// Open the track's Credits.
    let onShowCredits: () -> Void
    /// The track's rating under the library's rating system, which the
    /// row's pending heart can replace: the menu offers Rate under stars,
    /// Add heart or Remove heart under heart, and neither under none.
    let rating: BridgeTrackRating
    /// Rate the track with these stars, or clear its rating with none.
    let onRate: (BridgeStars?) -> Void
    /// Turn the person's heart on the track on or off.
    let onSetHearted: (Bool) -> Void
    /// The playlists the menu can add the tracks to.
    let playlists: TrackPlaylistChoices
    /// Open the track's album at the track; `nil` on the album page, which
    /// shows it.
    var onGoToAlbum: (() -> Void)?
    /// What takes the track out of the list it is in; `nil` where the list
    /// lets the person take none out.
    var removal: TrackRemoval?

    public init(
        trackId: String,
        targets: [String],
        picking: PickedTrackActions?,
        onPlay: (() -> Void)?,
        onAddNext: @escaping (String) -> Void,
        onAddToQueue: @escaping (String) -> Void,
        onExportTrack: @escaping (String) -> Void,
        onShowCredits: @escaping () -> Void,
        rating: BridgeTrackRating,
        onRate: @escaping (BridgeStars?) -> Void,
        onSetHearted: @escaping (Bool) -> Void,
        playlists: TrackPlaylistChoices,
        onGoToAlbum: (() -> Void)? = nil,
        removal: TrackRemoval? = nil
    ) {
        self.trackId = trackId
        self.targets = targets
        self.picking = picking
        self.onPlay = onPlay
        self.onAddNext = onAddNext
        self.onAddToQueue = onAddToQueue
        self.onExportTrack = onExportTrack
        self.onShowCredits = onShowCredits
        self.rating = rating
        self.onRate = onRate
        self.onSetHearted = onSetHearted
        self.playlists = playlists
        self.onGoToAlbum = onGoToAlbum
        self.removal = removal
    }

    @MacMenuBuilder
    public var entries: [MacMenuEntry] {
        let playlistMenu = MacPlaylistsAddToPlaylist(
            targets: playlists.targets,
            targetsEmpty: playlists.targetsEmpty,
            canCreate: playlists.canCreate,
            onAdd: { playlists.onAdd(targets, $0) },
            onNewPlaylist: { playlists.onNewPlaylist(targets) }
        )
        if let picking, targets.count > 1 {
            MacMenuItem("Play \(targets.count) tracks") {
                picking.onPlay(targets)
            }
            MacMenuItem("Play next") { picking.onAddNext(targets) }
            MacMenuItem("Add to queue") { picking.onAddToQueue(targets) }
            MacMenuItem.divider
            playlistMenu
        }
        else {
            if let onPlay {
                MacMenuItem("Play") { onPlay() }
            }
            MacMenuItem("Play next") { onAddNext(trackId) }
            MacMenuItem("Add to queue") { onAddToQueue(trackId) }
            MacMenuItem.divider
            if case .stars(let mine) = rating {
                RateMenu(stars: mine, onRate: onRate)
            }
            else if case .heart(let hearted) = rating {
                HeartMenuItem(hearted: hearted, onSetHearted: onSetHearted)
            }
            playlistMenu
            MacMenuItem("Credits") { onShowCredits() }
            MacMenuItem("Save as…") { onExportTrack(trackId) }
            if let onGoToAlbum {
                MacMenuItem.divider
                MacMenuItem("Go to album") { onGoToAlbum() }
            }
            if case .fromPlaylist(let remove) = removal {
                MacMenuItem.divider
                MacMenuItem("Remove from playlist") { remove() }
            }
            else if case .fromQueue(let remove) = removal {
                MacMenuItem.divider
                MacMenuItem("Remove from queue") { remove() }
            }
        }
    }
}
