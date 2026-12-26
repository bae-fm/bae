import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import ScratchDefaults
import SwiftUI

@testable import AlbumGrid
@testable import Fixtures
@testable import LibraryKit
@testable import LibraryScreen
@testable import MacServices
@testable import ShotsHarness

/// The track a board's bar plays and how far into it.
struct BoardNowPlaying {
    let title: String
    let artist: String
    let positionMs: Int64
    let durationMs: UInt64
}

/// The track a board's playback names and what playback does with it, which
/// the board's album track list marks as core's read does.
struct BoardCurrentTrack: Sendable {
    let trackId: String
    let state: BridgeCurrentTrackState

    /// Low Tide Hours playing, as `boardPlayback()` plays it.
    static let playing = BoardCurrentTrack(
        trackId: ShotScene.boardTrackId,
        state: .playing
    )

    init(trackId: String, state: BridgeCurrentTrackState) {
        self.trackId = trackId
        self.state = state
    }

    /// The track `playback` names, or none while it is stopped.
    @MainActor
    init?(_ playback: PlaybackStore) {
        guard let trackId = playback.nowPlaying.trackId,
            let state = playback.nowPlaying.currentTrackState
        else { return nil }
        self.init(trackId: trackId, state: state)
    }
}

extension BridgeAlbumTrackList {
    /// The list with the row of `current`'s track marked, as core's read
    /// marks it.
    func marked(_ current: BoardCurrentTrack?) -> BridgeAlbumTrackList {
        var list = self
        list.trackGroups = trackGroups.map { group in
            var group = group
            group.tracks = group.tracks.map { track in
                var track = track
                track.current =
                    track.id == current?.trackId ? current?.state : nil
                return track
            }
            return group
        }
        return list
    }
}

extension PreviewAlbum {
    /// The release choices with the release that holds `current`'s track
    /// marked, as core's read marks it.
    func choices(
        marking current: BoardCurrentTrack?
    ) -> BridgeAlbumReleaseChoices {
        var choices = choices
        for (index, groups) in releaseTrackGroups.enumerated() {
            choices.releases[index].holdsCurrentTrack = groups.contains {
                $0.tracks.contains { $0.id == current?.trackId }
            }
        }
        return choices
    }
}

/// Whether the fixture has answered the open album's detail read.
@MainActor
@Observable
final class AlbumDetailAnswered {
    var answered = false
}

extension ShotScene {
    /// The albums the boards' grid lists, in their order, with `first`'s
    /// title and year on the first card when a board opens another album.
    static func boardAlbums(
        first: (title: String, year: Int)? = nil
    ) -> [BridgeAlbumAppearance] {
        [
            (
                first?.title ?? "Low Tide Hours", "Mara Quill",
                first?.year ?? 1992
            ),
            ("Paper Lanterns", "The Cold Assassins", 1971),
            ("Glass Harbor", "Ines Varga Trio", 1959),
            ("Copper Sky", "Odile Fen", 1972),
            ("Long Weekend", "The Cold Assassins", 1976),
            ("Field Recordings", "Mara Quill", 1979),
            ("Winter Kitchen", "Odile Fen", 1971),
            ("Small Hours", "Tomas Brell", 1965),
        ]
        .enumerated()
        .map { index, album in
            BridgeAlbumAppearance(
                album: BridgeAlbum(
                    id: "board-\(index)",
                    title: album.0,
                    year: Int32(album.2),
                    isCompilation: false,
                    artistLine: .named(album.1),
                    primaryReleaseId: "rel-board-\(index)",
                    cover: cover(album.0)
                ),
                primaryReleaseUnplayable: false,
                displayArtistLine: .named(album.1)
            )
        }

    }

    /// The Discogs page the boards' open album took its values from, where a
    /// board draws the Discogs data notice.
    static let boardDiscogsPage = PreviewData.record(.discogs, "discogs-1").url

    /// `boardAlbumDetail` with its release's values read from Discogs, so the
    /// page draws the Discogs data notice.
    static func discogsBoardAlbumDetail() -> PreviewAlbum {
        var detail = boardAlbumDetail()
        detail.shownRelease.discogsPage = boardDiscogsPage
        return detail
    }

    /// The board's open album, "Low Tide Hours", with the cover its tile
    /// and its page draw.
    static func boardAlbumDetail() -> PreviewAlbum {
        var detail = PreviewData.boardAlbumDetail()
        let image = cover("Low Tide Hours")
        detail.album.cover = image
        detail.shownRelease.cover = image
        return detail
    }

    /// The grid's list of `albums`, grouped under `sections` when the grid
    /// groups by artist and there are any: core then names a card's artists
    /// only when they differ from its group's.
    nonisolated static func boardAlbumList(
        _ albums: [BridgeAlbumAppearance],
        sections: [BridgeLibraryBrowseSection]
    )
        -> @Sendable ([BridgeSortCriterion], Bool) -> AlbumListQueries
    {
        let grouped = albums.map {
            var album = $0
            album.displayArtistLine = nil
            return album
        }
        return { criteria, byArtist in
            guard byArtist, !sections.isEmpty else {
                return .fixed(
                    boardOrder(albums, by: criteria),
                    answers: UnansweredCount(),
                    extra: .albums(
                        .albumGrid(
                            canShuffle: true,
                            grouped: false,
                            everyCardShowsArtistLine: true
                        )
                    )
                )
            }
            return .fixed(
                boardOrder(grouped, by: criteria),
                answers: UnansweredCount(),
                sections: sections,
                extra: .albums(
                    .albumGrid(
                        canShuffle: true,
                        grouped: true,
                        everyCardShowsArtistLine: false
                    )
                )
            )
        }
    }

    /// Where core places each card of `albums`, in the group of `sections`
    /// that holds it when the grid groups by artist.
    nonisolated static func boardAlbumPlaces(
        _ albums: [BridgeAlbumAppearance],
        _ sections: [BridgeLibraryBrowseSection],
        _ delay: Duration? = nil
    )
        -> @Sendable ([BridgeSortCriterion], String, Bool, String?) ->
        PulledValues<BridgeAlbumPlace?>
    {
        { criteria, albumId, byArtist, _ in
            let place = PulledValues<BridgeAlbumPlace?>
                .fixed(
                    boardAlbumPlace(
                        albumId,
                        in: boardOrder(albums, by: criteria),
                        sections: byArtist ? sections : []
                    )
                )
            guard let delay else { return place }
            // A place that core answers some time after it is asked.
            return PulledValues(
                read: {
                    let answer = try await place.next()
                    try await Task.sleep(for: delay)
                    return answer
                },
                cancel: { try await place.cancel() }
            )
        }
    }

    /// The search the title bar opens for typed text; it answers nothing, so
    /// the shot shows the field and no results.
    static let unansweringSearch: @Sendable () -> LibrarySearch = {
        LibrarySearch(
            setQuery: { _ in 1 },
            values: PulledValues(read: {
                try await Task.sleep(for: .seconds(86_400))
                throw StubError.notImplemented
            })
        )
    }

    /// A browse session over the first `albumCount` of `albums`, which
    /// is as many cards as the scene's board draws, listed under `sections`
    /// when the grid groups by artist, with the first album open when
    /// `openAlbum` is set; `detailAnswered` learns when its detail is
    /// answered. The album's track list marks the row of `currentTrack`, and
    /// its release choices the release that holds it: Low Tide Hours playing
    /// unless the scene names another or none.
    @MainActor
    static func boardLibraryBacking(
        uiStore: UiStore,
        albumCount: Int? = nil,
        albums listed: [BridgeAlbumAppearance] = boardAlbums(),
        sections: [BridgeLibraryBrowseSection] = [],
        openAlbum: Bool = false,
        detailAnswered: AlbumDetailAnswered? = nil,
        readDelay: Duration? = nil,
        detail: PreviewAlbum = boardAlbumDetail(),
        currentTrack: BoardCurrentTrack? = .playing,
        otherDetails: [PreviewAlbum] = [],
        releaseStorage: BridgeReleaseStorageBand = .resting,
        releaseFiles: [BridgeFile] = PreviewData.previewReleaseFiles,
        playlists: [BridgePlaylistSummary] = [],
        playlistHeads: [String: BridgePlaylistHead] = [:],
        playlistEntries: [String: [BridgePlaylistEntryRow]] = [:],
        history: [BridgeHistoryPlay] = [],
        historyPeople: [(id: String, name: String)] = [],
        artists: [BridgeArtistSummary] = [],
        artistSearch: @escaping ArtistSearchOpener = { _ in
            .fixed([], answers: UnansweredCount())
        },
        composers: [BridgeComposerSummary] = [],
        personReads: PersonReads = PersonReads(),
        personEditorReads: PersonEditorReads = PersonEditorReads(),
        personSources: PersonSources = PersonSources(),
        librarySearch: @escaping @Sendable () -> LibrarySearch =
            unansweringSearch,
        defaults: UserDefaults = ScratchDefaults()
    ) -> LibraryBacking {
        let albums = Array(listed.prefix(albumCount ?? listed.count))
        let shown = [detail] + otherDetails
        let library = Library(
            albumList: boardAlbumList(albums, sections: sections),
            albumPlaceReads: boardAlbumPlaces(albums, sections, readDelay),
            composerList: { _ in
                .fixed(composers, answers: UnansweredCount())
            },
            artistList: { _ in
                .fixed(artists, answers: UnansweredCount())
            },
            librarySearch: librarySearch,
            artistSearch: artistSearch,
            historyList: boardHistoryList(history, people: historyPeople),
            playlistReads: PlaylistReads(
                playlists: { .fixed(boardPlaylistList(playlists)) },
                playlistAddTargets: {
                    .fixed(playlists.filter(\.yours).map(\.card))
                },
                playlistsEmpty: { own in
                    .fixed(!playlists.contains { $0.yours || !own })
                },
                canCreatePlaylist: { .fixed(true) },
                playlistHead: boardPlaylistRead(playlistHeads),
                playlistEntries: boardPlaylistRead(playlistEntries)
            ),
            albumPageReads: boardAlbumPageReads(
                readDelay,
                shown,
                detailAnswered,
                current: currentTrack
            ),
            personReads: personReads
        )
        let session = LibraryBrowseSession(
            library: library,
            uiStore: uiStore,
            defaults: defaults
        )
        session.start()
        if openAlbum {
            uiStore.selectAlbum(detail.album.id)
        }
        return LibraryBacking(
            library: library,
            storageReads: boardStorageReads(releaseStorage, releaseFiles),
            personEditorReads: personEditorReads,
            personSources: personSources,
            session: session
        )
    }

    /// Storage sheet reads that answer every release with `storage` and
    /// `files`.
    nonisolated static func boardStorageReads(
        _ storage: BridgeReleaseStorageBand,
        _ files: [BridgeFile]
    ) -> StorageReads {
        StorageReads(
            releaseStorageBand: {
                .fixed(answers: UnansweredCount()) { _ in storage }
            },
            releaseFiles: {
                .fixed(files, answers: UnansweredCount())
            }
        )
    }

    /// The album head's read over `details`, which learns from `answered`
    /// when it has answered an album.
    @MainActor
    static func boardAlbumHead(
        _ delay: Duration?,
        _ details: [PreviewAlbum],
        _ answered: AlbumDetailAnswered?
    ) -> @Sendable () -> DetailQuery<BridgeAlbumHead> {
        {
            boardRead(
                delay: delay,
                .fixed(answers: UnansweredCount()) { albumId in
                    guard
                        let album = details.first(where: {
                            $0.album.id == albumId
                        })
                    else { return nil }
                    if let answered {
                        Task { @MainActor in answered.answered = true }
                    }
                    return album.head
                }
            )
        }
    }

    /// The album page's four reads over `details`, the rows and releases
    /// marked for `current`'s track.
    @MainActor
    private static func boardAlbumPageReads(
        _ delay: Duration?,
        _ details: [PreviewAlbum],
        _ answered: AlbumDetailAnswered?,
        current: BoardCurrentTrack?
    ) -> AlbumPageReads {
        AlbumPageReads(
            albumHead: boardAlbumHead(delay, details, answered),
            albumReleaseChoices: boardAlbumChoices(
                delay,
                details,
                current: current
            ),
            albumRelease: boardAlbumRelease(delay, details),
            albumTrackList: boardAlbumTrackList(
                delay,
                details,
                current: current
            )
        )
    }

    /// The release choices' read over `details`.
    @MainActor
    static func boardAlbumChoices(
        _ delay: Duration?,
        _ details: [PreviewAlbum],
        current: BoardCurrentTrack?
    )
        -> @Sendable () -> KeyedDetailQuery<
            BridgeAlbumReleaseChoices, BridgeAlbumDetailRequest
        >
    {
        {
            boardRead(
                delay: delay,
                .fixed(answers: UnansweredCount()) { request in
                    boardAlbum(request, in: details)?
                        .choices(marking: current)
                }
            )
        }
    }

    /// The shown release's read over `details`.
    @MainActor
    static func boardAlbumRelease(
        _ delay: Duration?,
        _ details: [PreviewAlbum]
    )
        -> @Sendable () -> KeyedDetailQuery<
            BridgeRelease, BridgeAlbumDetailRequest
        >
    {
        {
            boardRead(
                delay: delay,
                .fixed(answers: UnansweredCount()) { request in
                    boardAlbum(request, in: details)?.shownRelease
                }
            )
        }
    }

    /// The track list's read over `details`.
    @MainActor
    static func boardAlbumTrackList(
        _ delay: Duration?,
        _ details: [PreviewAlbum],
        current: BoardCurrentTrack?
    )
        -> @Sendable () -> KeyedDetailQuery<
            BridgeAlbumTrackList, BridgeAlbumDetailRequest
        >
    {
        {
            boardRead(
                delay: delay,
                .fixed(answers: UnansweredCount()) { request in
                    boardAlbum(request, in: details)?.trackList.marked(current)
                }
            )
        }
    }

    /// `query`, answering `delay` after it is asked when a delay is given, as
    /// core answers some time after it is asked.
    nonisolated static func boardRead<
        Value: Sendable,
        Id: Hashable & Sendable
    >(
        delay: Duration?,
        _ query: KeyedDetailQuery<Value, Id>
    ) -> KeyedDetailQuery<Value, Id> {
        guard let delay else { return query }
        return KeyedDetailQuery(
            setId: query.setId,
            values: PulledValues(
                read: {
                    let delivery = try await query.values.next()
                    try await Task.sleep(for: delay)
                    return delivery
                },
                cancel: { try await query.values.cancel() }
            )
        )
    }

    /// The playlist rows the board draws.
    nonisolated static func boardPlaylistList(
        _ playlists: [BridgePlaylistSummary]
    ) -> [BridgePlaylistListRow] {
        playlists.map {
            BridgePlaylistListRow(
                playlist: $0.card,
                yours: $0.yours
            )
        }
    }

    /// The read of the playlist page's head or entries, which answers each
    /// playlist id with its value in `values`, or none.
    nonisolated static func boardPlaylistRead<Value: Sendable>(
        _ values: [String: Value]
    ) -> @Sendable () -> DetailQuery<Value> {
        { .fixed(answers: UnansweredCount()) { values[$0] } }
    }

    /// History's menu of whose plays as core counts it under `person`:
    /// `people` in their order, and whose plays it shows.
    /// History's list read over `history`, showing one person's plays or
    /// everyone's, with a menu of `people`.
    nonisolated static func boardHistoryList(
        _ history: [BridgeHistoryPlay],
        people: [(id: String, name: String)]
    ) -> @Sendable (String?) -> BridgeListQueries<BridgeHistoryPlay> {
        { person in
            .fixed(
                history.filter {
                    person == nil || $0.member.member == person
                },
                answers: UnansweredCount(),
                extra: .library(boardHistoryMenu(people, person: person))
            )
        }
    }

    nonisolated static func boardHistoryMenu(
        _ people: [(id: String, name: String)],
        person: String?
    ) -> BridgeListCountExtra {
        let shown: BridgeHistoryShown =
            if let name = people.first(where: { $0.id == person })?.name {
                .member(name: name)
            }
            else {
                .everyone
            }
        return .history(
            members: people.map {
                BridgeHistoryMember(
                    member: $0.id,
                    name: $0.name,
                    chosen: $0.id == person
                )
            },
            shown: shown
        )
    }

    /// The id of "Low Tide Hours" in `PreviewData.boardAlbumDetail`'s track
    /// list, so the open album marks it as the track that plays.
    nonisolated static let boardTrackId = "t-d1-4"

    /// "Low Tide Hours" by Mara Quill playing: 1:42 into 5:03, the slider at
    /// 34 percent, and 60 percent of the track held. With
    /// `removedFromLibrary`, the library no longer holds the track. With
    /// `waitsOnStorage`, the track is loading and waits on a download, so the
    /// bar draws the waiting arc. With `pausedBy`, the track is paused for
    /// that reason. The track's line stands, so each shot draws the same
    /// place.
    @MainActor
    static func boardPlayback(
        removedFromLibrary: Bool = false,
        waitsOnStorage: Bool = false,
        pausedBy: BridgePlaybackPauseReason? = nil,
        hasCover: Bool = true,
        trackId: String = boardTrackId,
        held: [BridgeTrackSpan] = [BridgeTrackSpan(start: 0, end: 0.6)],
        playing: BoardNowPlaying = BoardNowPlaying(
            title: "Low Tide Hours",
            artist: "Mara Quill",
            positionMs: 102_000,
            durationMs: 303_000
        )
    ) -> PlaybackStore {
        let store = PlaybackStore(
            trackBuffered: .trackBuffered(
                holding: [trackId: BridgeTrackBuffered(ranges: held)]
            )
        )
        store.applyTimeline(
            BridgePlaybackTimeline(
                library: BridgeTimelinePoint(
                    trackId: trackId,
                    positionMs: playing.positionMs,
                    durationMs: playing.durationMs,
                    moving: false,
                    atMs: 0,
                    seeks: 0
                ),
                preview: nil
            )
        )
        // Set the volume the boards' bar shows (70 percent, not muted) and
        // turn repeat off, so the bar shows its Mute and Repeat buttons.
        store.showSettings(volume: 0.7, isMuted: false, repeatMode: .off)
        let track = boardNowPlayingTrack(
            trackId: trackId,
            playing: playing,
            removedFromLibrary: removedFromLibrary,
            hasCover: hasCover
        )
        if let pausedBy {
            store.apply(.paused(track: track, reason: pausedBy))
        }
        else if waitsOnStorage {
            store.apply(
                .loading(
                    track: .prepared(track: track),
                    waitsOnStorage: true
                )
            )
        }
        else {
            store.apply(.playing(track: track))
        }
        return store
    }

    /// The track `trackId` as the bar shows it playing `playing`.
    private static func boardNowPlayingTrack(
        trackId: String,
        playing: BoardNowPlaying,
        removedFromLibrary: Bool,
        hasCover: Bool
    ) -> BridgeNowPlayingTrack {
        BridgeNowPlayingTrack(
            track: BridgePlayingTrack(
                trackId: trackId,
                durationMs: playing.durationMs
            ),
            display: removedFromLibrary
                ? .removed
                : .library(
                    track: BridgeListedTrack(
                        trackId: trackId,
                        display: BridgeTrackDisplay(
                            title: playing.title,
                            artistLine: .named(playing.artist),
                            albumId: "board-0",
                            releaseId: "rel-board-0",
                            albumTitle: playing.title,
                            coverImage: hasCover ? cover(playing.title) : nil
                        ),
                        durationClock: .length(ms: 0),
                        durationMs: 0,
                        rating: .stars(mine: nil)
                    )
                )
        )
    }

    /// The boards' albums in the order of `criteria`: as listed for a
    /// descending first criterion, which is the default's, and the other way
    /// round for an ascending one.
    nonisolated static func boardOrder(
        _ albums: [BridgeAlbumAppearance],
        by criteria: [BridgeSortCriterion]
    ) -> [BridgeAlbumAppearance] {
        criteria.first?.direction == .ascending ? albums.reversed() : albums
    }

    /// Where core places `albumId`'s card in the grid of `albums`, in the
    /// group of `sections` that holds it.
    nonisolated static func boardAlbumPlace(
        _ albumId: String,
        in albums: [BridgeAlbumAppearance],
        sections: [BridgeLibraryBrowseSection]
    ) -> BridgeAlbumPlace? {
        albums.firstIndex { $0.id == albumId }
            .map { index in
                let section = sections.first {
                    (Int(
                        $0.firstPosition
                    )..<Int(
                        $0.firstPosition + $0.albumCount
                    ))
                    .contains(index)
                }
                return BridgeAlbumPlace(
                    position: UInt64(index),
                    sectionId: section?.id
                )
            }
    }

    /// The album of `details` that `request` names, showing the release the
    /// request chooses; `nil` for an album of no detail.
    nonisolated static func boardAlbum(
        _ request: BridgeAlbumDetailRequest,
        in details: [PreviewAlbum]
    ) -> PreviewAlbum? {
        details.first(where: { $0.album.id == request.albumId })?
            .showing(chosenReleaseId: request.chosenReleaseId)
    }
}
