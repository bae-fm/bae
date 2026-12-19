import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The ids a track's menu acts on.
public struct TrackMenuTrack {
    let trackId: String
    let releaseId: String
    let albumId: String

    public init(
        trackId: String,
        releaseId: String,
        albumId: String
    ) {
        self.trackId = trackId
        self.releaseId = releaseId
        self.albumId = albumId
    }
}

extension IosTrackMenuActions {
    /// The menu of `track` in a list: Play plays its release from the track
    /// (`playsRelease` false leaves Play out, for the track the full player
    /// plays), and Go to album opens its album unless the list is the album
    /// page's (`onAlbumPage`). `remove` is the list's own removal.
    @MainActor
    public init(
        _ track: TrackMenuTrack,
        onAlbumPage: Bool = false,
        playsRelease: Bool = true,
        remove: IosTrackRemoval? = nil,
        playback: Playback,
        queue: Queue,
        opener: TrackMenuOpener,
        open: @escaping (LibraryRoute) -> Void
    ) {
        self.init(
            play: playsRelease
                ? { playback.playRelease(track.releaseId, track.trackId, false) } : nil,
            playNext: { queue.addNext([track.trackId]) },
            addToQueue: { queue.addToQueue([track.trackId]) },
            addToPlaylist: opener.addToPlaylist.map { add in { add(track.trackId) } },
            credits: { opener.credits(track.trackId) },
            goToAlbum: onAlbumPage ? nil : { open(.album(id: track.albumId)) },
            remove: remove
        )
    }
}

/// What a tap on a track's row runs.
public enum TrackRowTap {
    /// The list plays: the closure starts playback from the track.
    case plays(() -> Void)
    /// No list plays: the tap opens the track's album at the track.
    case opensAlbum
}

/// A track of any list, as its place shows it: the one track row with the
/// one track menu. The menu's actions and the tap run through the screen's
/// playback, queue, navigation and `opener`, which its track menu host gives.
public struct TrackRow: View {
    @CountsBody(TrackRow.self)
    private var countsBody

    let track: TrackMenuTrack
    let opener: TrackMenuOpener
    var lead: IosTrackRowLead = .none
    let cover: IosLibraryRowArt
    let title: String
    let line: String?
    let duration: String
    var who: BridgeMemberRef?
    /// What playback does with the track, on the row of the current track;
    /// `nil` on every other row, and on each row of a list that marks none.
    let current: BridgeCurrentTrackState?
    /// Whether the row is the one a move is writing: the track draws raised
    /// over the rows, as the boards draw the row being moved.
    var dragging = false
    var onAlbumPage = false
    var remove: IosTrackRemoval?
    let tap: TrackRowTap

    public init(
        track: TrackMenuTrack,
        opener: TrackMenuOpener,
        lead: IosTrackRowLead = .none,
        cover: IosLibraryRowArt,
        title: String,
        line: String?,
        duration: String,
        who: BridgeMemberRef? = nil,
        current: BridgeCurrentTrackState?,
        dragging: Bool = false,
        onAlbumPage: Bool = false,
        remove: IosTrackRemoval? = nil,
        tap: TrackRowTap
    ) {
        self.track = track
        self.opener = opener
        self.lead = lead
        self.cover = cover
        self.title = title
        self.line = line
        self.duration = duration
        self.who = who
        self.current = current
        self.dragging = dragging
        self.onAlbumPage = onAlbumPage
        self.remove = remove
        self.tap = tap
    }

    @Environment(Playback.self)
    private var playback
    @Environment(Queue.self)
    private var queue
    @Environment(\.openLibraryRoute)
    private var open

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        let menu = IosTrackMenuActions(
            track,
            onAlbumPage: onAlbumPage,
            remove: remove,
            playback: playback,
            queue: queue,
            opener: opener,
            open: { open($0) }
        )
        IosTrackRow(
            lead: lead,
            cover: cover,
            title: title,
            line: line,
            duration: duration,
            who: who,
            current: current,
            dragging: dragging,
            menu: menu,
            tap: run
        )
    }

    private func run() {
        switch tap {
        case .plays(let play): play()
        case .opensAlbum:
            open(
                .albumTrack(
                    albumId: track.albumId,
                    releaseId: track.releaseId,
                    trackId: track.trackId
                )
            )
        }
    }
}

extension TrackRow {
    /// A track as core hands it to a list: with its cover before its credit
    /// line and album, and its length.
    public init(
        listed: BridgeListedTrack,
        opener: TrackMenuOpener,
        lead: IosTrackRowLead = .none,
        who: BridgeMemberRef? = nil,
        current: BridgeCurrentTrackState?,
        dragging: Bool = false,
        remove: IosTrackRemoval? = nil,
        tap: TrackRowTap
    ) {
        let display = listed.display
        self.init(
            track: TrackMenuTrack(
                trackId: listed.trackId,
                releaseId: display.releaseId,
                albumId: display.albumId
            ),
            opener: opener,
            lead: lead,
            cover: .cover(display.coverImage.map(ImageContent.libraryImage)),
            title: display.title,
            line: listed.creditAndAlbumLine,
            duration: listed.durationLabel,
            who: who,
            current: current,
            dragging: dragging,
            remove: remove,
            tap: tap
        )
    }
}
