import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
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
        -> @Sendable ([BridgeSortCriterion], Bool) -> BridgeListQueries<
            BridgeAlbumAppearance
        >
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
                    extra: .albumGrid(
                        canShuffle: true,
                        grouped: false,
                        everyCardShowsArtistLine: true
                    )
                )
            }
            return .fixed(
                boardOrder(grouped, by: criteria),
                answers: UnansweredCount(),
                sections: sections,
                extra: .albumGrid(
                    canShuffle: true,
                    grouped: true,
                    everyCardShowsArtistLine: false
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
            setQuery: { _ in },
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
    /// answered.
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
        otherDetails: [PreviewAlbum] = [],
        releaseStorage: BridgeReleaseStorageBand = .resting,
        releaseFiles: [BridgeFile] = PreviewData.previewReleaseFiles,
        playlists: [BridgePlaylistSummary] = [],
        playlistHeads: [String: BridgePlaylistHead] = [:],
        playlistEntries: [String: [BridgePlaylistEntryRow]] = [:],
        history: [BridgeHistoryPlay] = [],
        historyPeople: [(id: String, name: String)] = [],
        artists: [BridgeArtistSummary] = [],
        composers: [BridgeComposerSummary] = [],
        personReads: PersonReads = PersonReads(),
        personEditorReads: PersonEditorReads = PersonEditorReads(),
        personSources: PersonSources = PersonSources(),
        librarySearch: @escaping @Sendable () -> LibrarySearch =
            unansweringSearch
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
            historyList: { person in
                .fixed(
                    history.filter {
                        person == nil || $0.member.member == person
                    },
                    answers: UnansweredCount(),
                    extra: boardHistoryMenu(historyPeople, person: person)
                )
            },
            playlistReads: PlaylistReads(
                playlists: { .fixed(boardPlaylistList(playlists)) },
                playlistAddTargets: { .fixed(boardAddTargets(playlists)) },
                canCreatePlaylist: { .fixed(true) },
                playlistHead: boardPlaylistRead(playlistHeads),
                playlistEntries: boardPlaylistRead(playlistEntries)
            ),
            albumPageReads: AlbumPageReads(
                albumHead: boardAlbumHead(readDelay, shown, detailAnswered),
                albumReleaseChoices: boardAlbumChoices(readDelay, shown),
                albumRelease: boardAlbumRelease(readDelay, shown),
                albumTrackList: boardAlbumTrackList(readDelay, shown)
            ),
            personReads: personReads
        )
        let session = LibraryBrowseSession(library: library, uiStore: uiStore)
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

    /// The release choices' read over `details`.
    @MainActor
    static func boardAlbumChoices(
        _ delay: Duration?,
        _ details: [PreviewAlbum]
    )
        -> @Sendable () -> KeyedDetailQuery<
            BridgeAlbumReleaseChoices, BridgeAlbumDetailRequest
        >
    {
        {
            boardRead(
                delay: delay,
                .fixed(answers: UnansweredCount()) { request in
                    boardAlbum(request, in: details)?.choices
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
        _ details: [PreviewAlbum]
    )
        -> @Sendable () -> KeyedDetailQuery<
            BridgeAlbumTrackList, BridgeAlbumDetailRequest
        >
    {
        {
            boardRead(
                delay: delay,
                .fixed(answers: UnansweredCount()) { request in
                    boardAlbum(request, in: details)?.trackList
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

    private nonisolated static func boardPlaylistCard(
        _ playlist: BridgePlaylistSummary
    ) -> BridgePlaylistCard {
        BridgePlaylistCard(
            id: playlist.id,
            name: playlist.name,
            sharing: playlist.sharing,
            trackCount: playlist.trackCount,
            cover: playlist.cover
        )
    }

    /// The playlist rows the board draws.
    nonisolated static func boardPlaylistList(
        _ playlists: [BridgePlaylistSummary]
    ) -> BridgePlaylistList {
        let rows = playlists.map {
            BridgePlaylistListRow(
                playlist: boardPlaylistCard($0),
                yours: $0.yours
            )
        }
        return BridgePlaylistList(playlists: rows, count: UInt64(rows.count))
    }

    /// The board's rows for Add to playlist.
    nonisolated static func boardAddTargets(
        _ playlists: [BridgePlaylistSummary]
    ) -> BridgePlaylistAddTargets {
        let targets = playlists.filter(\.yours)
            .map {
                BridgePlaylistAddTarget(playlist: boardPlaylistCard($0))
            }
        return BridgePlaylistAddTargets(
            playlists: targets,
            count: UInt64(targets.count)
        )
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

    /// "Low Tide Hours" by Mara Quill playing: 1:42 into 5:03, the slider at
    /// 34 percent, and 60 percent of the track held. With `removedFromLibrary`, the
    /// library no longer holds the track. With `waitsOnStorage`, the track is
    /// loading and waits on a download, so the bar draws the waiting arc. The
    /// track's line stands, so each shot draws the same place.
    @MainActor
    /// The id of "Low Tide Hours" in `PreviewData.boardAlbumDetail`'s track
    /// list, so the open album marks it as the track that plays.
    static let boardTrackId = "t-d1-4"

    static func boardPlayback(
        removedFromLibrary: Bool = false,
        waitsOnStorage: Bool = false,
        hasCover: Bool = true,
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
                holding: [
                    boardTrackId: BridgeTrackBuffered(
                        ranges: held
                    )
                ]
            )
        )
        store.applyTimeline(
            BridgePlaybackTimeline(
                library: BridgeTimelinePoint(
                    trackId: boardTrackId,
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
        let track = BridgeNowPlayingTrack(
            track: BridgePlayingTrack(
                trackId: boardTrackId,
                durationMs: playing.durationMs
            ),
            display: removedFromLibrary
                ? .removed
                : .library(
                    track: BridgeListedTrack(
                        trackId: boardTrackId,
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
        store.apply(
            waitsOnStorage
                ? .loading(
                    track: .prepared(track: track),
                    waitsOnStorage: true
                )
                : .playing(track: track)
        )
        return store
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
