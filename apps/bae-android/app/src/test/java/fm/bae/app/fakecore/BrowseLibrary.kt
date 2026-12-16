package fm.bae.app.fakecore

import fm.bae.app.BROWSE_ALBUMS
import fm.bae.app.BROWSE_WORKS
import fm.bae.app.BridgeFixtures
import fm.bae.app.BrowseAlbum
import fm.bae.app.COLD_ARTIST
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.HARBOR_COMPOSER
import fm.bae.app.HARBOR_TRACK
import fm.bae.app.HARBOR_WORK
import fm.bae.app.MARA_ARTIST
import fm.bae.app.VALE_COMPOSER
import fm.bae.app.creditLineNamed
import fm.bae.app.plainCreditText
import fm.bae.app.ui.PreviewData
import uniffi.bae_bridge_albums.BridgeAlbumsList
import uniffi.bae_bridge_albums.BridgeArtistSortField
import uniffi.bae_bridge_albums.BridgeComposerSortField
import uniffi.bae_bridge_albums.BridgeLibraryBrowseSection
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgeWorkSections
import uniffi.bae_bridge_search.BridgeSearchResults
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeArtistSummary
import uniffi.bae_bridge_shared.BridgeComposerSummary
import uniffi.bae_bridge_shared.BridgeCountLabel
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.BridgeSortCriterion
import uniffi.bae_bridge_shared.BridgeSortDirection
import uniffi.bae_bridge_shared.BridgeSortField
import uniffi.bae_bridge_shared.BridgeWorkSummary

/**
 * The library of the browse and search tests, as a fake core answers for it: twelve albums by three artists, enough for
 * the grid to scroll, and three works by two composers, with the lists of each way the library is sorted and grouped.
 * "harbor" finds one of each kind: an album, an artist, a track, a composer and a work.
 */
internal object BrowseLibrary {
    /** The query whose results hold one of each kind. */
    const val SEARCH_QUERY = "harbor"

    /** The albums in the order they were added, the oldest first, as the bridge sends them. */
    val albums: List<BridgeAlbum> =
        BROWSE_ALBUMS.mapIndexed { index, album ->
            BridgeFixtures
                .album(albumId(index), album.title)
                .copy(artistLine = creditLineNamed(album.artist))
        }

    /** The id of the artist or composer named [name]. */
    fun personId(name: String): String = "person-$name"

    /** The id of the album titled [title]. */
    fun albumId(title: String): String =
        albumId(BROWSE_ALBUMS.indexOfFirst { it.title == title }.also { check(it >= 0) { "no browse album is titled $title" } })

    private fun albumId(index: Int): String = "album-%02d".format(index)

    /** The id of the first track of the album titled [title]. */
    fun trackId(title: String): String = "track-${albumId(title)}-1"

    /** The id of the release of the album titled [title]. */
    fun releaseId(title: String): String = "rel-${albumId(title)}"

    private val albumsByArtist: Map<String, List<BrowseAlbum>> = BROWSE_ALBUMS.groupBy { it.artist }

    /** A handle over the library: each album's page, and the lists, search and pages the tests open, with no start values. */
    fun handle(
        line: AnswerLine,
        bandMembers: Boolean = false,
    ): FakeAppHandle {
        val details = albums.mapIndexed { index, album -> index to album }.associate { (index, album) -> album.id to page(index, album) }
        return FakeAppHandle(
            line,
            albumList = FakeAlbumList(albums.reversed(), line = line),
            albumDetails = details,
            searchResults = ::searchResults,
            albumLists = { listFor(line, it) },
            albumSections = ::sections,
            workHeads = BROWSE_WORKS.associate { workId(it.title) to workSummary(it.title, it.composer) },
            workTracks =
                BROWSE_WORKS.associate {
                    workId(
                        it.title,
                    ) to listOf(searchTrack(it.album, albumOf(it.album).artist, it.track))
                },
            workSections =
                BROWSE_WORKS.associate {
                    workId(it.title) to
                        BridgeWorkSections(childWorkCount = 0uL, releaseCount = 1uL, trackCount = 1uL)
                },
            workReleases =
                BROWSE_WORKS.associate {
                    workId(it.title) to
                        listOf(
                            BridgeFixtures.workRelease(releaseId(it.album), albumId(it.album), it.album),
                        )
                },
        ).also { it.people().providePersonPages { PeopleLibrary.pages(line, bandMembers) } }
    }

    /** The id of the work titled [title]. */
    fun workId(title: String): String = "work-$title"

    private fun albumOf(title: String): BrowseAlbum = BROWSE_ALBUMS.first { it.title == title }

    private val artistNames = listOf(HARBOR_ARTIST, MARA_ARTIST, COLD_ARTIST)
    private val composerNames = listOf(HARBOR_COMPOSER, VALE_COMPOSER)

    private fun page(
        index: Int,
        album: BridgeAlbum,
    ) = BridgeFixtures.albumDetail(
        album,
        trackGroups =
            listOf(
                PreviewData.trackGroup(
                    BROWSE_ALBUMS[index].tracks.mapIndexed { place, title ->
                        PreviewData.track(
                            "track-${album.id}-${place + 1}",
                            title,
                            place + 1,
                        )
                    },
                ),
            ),
    )

    fun personHead(name: String): BridgePersonHead =
        BridgePersonHead(
            personId = personId(name),
            name = name,
            picture = null,
            alsoKnownAs = null,
            linked = emptyList(),
            unlinked = listOf(BridgeLookupCatalog.MUSIC_BRAINZ, BridgeLookupCatalog.DISCOGS),
        )

    private fun workSummary(
        title: String,
        composer: String,
    ): BridgeWorkSummary = BridgeFixtures.workSummary(workId(title), title).copy(composerNames = composer)

    private fun listFor(
        line: AnswerLine,
        list: BridgeAlbumsList,
    ): FakeList<*> =
        when (list) {
            is BridgeAlbumsList.AlbumGrid -> {
                val rows = if (list.groupByArtist) groupedAlbums(list.sort) else sortedAlbums(list.sort)
                if (list.groupByArtist) FakeAlbumList(rows, grouped = true, line = line) else FakeAlbumList(rows, line = line)
            }

            is BridgeAlbumsList.Artists -> {
                val criterion = list.sort.first()
                val sorted =
                    artistNames.sortedWith(
                        directed(criterion.direction) { name ->
                            if (criterion.field ==
                                BridgeArtistSortField.NAME
                            ) {
                                name
                            } else {
                                albumsByArtist
                                    .getValue(name)
                                    .size
                                    .toString()
                                    .padStart(4, '0')
                            }
                        },
                    )
                FakeArtistList(line, sorted.map(::artistSummary))
            }

            is BridgeAlbumsList.Composers -> {
                val criterion = list.sort.first()
                val sorted =
                    composerNames.sortedWith(
                        directed(criterion.direction) { name ->
                            if (criterion.field == BridgeComposerSortField.NAME) name else workCount(name).toString().padStart(4, '0')
                        },
                    )
                FakeComposerList(line, sorted.map(::composerSummary))
            }
        }

    private fun workCount(composer: String): Int = BROWSE_WORKS.count { it.composer == composer }

    private fun artistSummary(name: String): BridgeArtistSummary =
        BridgeFixtures
            .artistSummary(personId(name), name)
            .copy(countLine = BridgeCountLabel("core.library.album_count", albumsByArtist.getValue(name).size.toULong()))

    private fun composerSummary(name: String): BridgeComposerSummary =
        BridgeFixtures
            .composerSummary(personId(name), name)
            .copy(countLine = BridgeCountLabel("core.library.work_count", workCount(name).toULong()))

    private fun <T> directed(
        direction: BridgeSortDirection,
        key: (T) -> String,
    ): Comparator<T> {
        val ascending = compareBy<T, String>(String.CASE_INSENSITIVE_ORDER, key)
        return if (direction == BridgeSortDirection.ASCENDING) ascending else ascending.reversed()
    }

    /** The albums as the grid lists them under [sort]: by its first criterion, the albums' order of adding the tie. */
    private fun sortedAlbums(sort: List<BridgeSortCriterion>): List<BridgeAlbum> {
        val criterion = sort.first()
        return albums.sortedWith(directed(criterion.direction) { sortKey(criterion.field, it) })
    }

    private fun sortKey(
        field: BridgeSortField,
        album: BridgeAlbum,
    ): String =
        when (field) {
            BridgeSortField.TITLE -> album.title
            BridgeSortField.ARTIST -> plainCreditText(album.artistLine)
            BridgeSortField.YEAR -> ""
            BridgeSortField.DATE_ADDED -> album.id
        }

    private fun groupedAlbums(sort: List<BridgeSortCriterion>): List<BridgeAlbum> {
        val sorted = sortedAlbums(sort)
        return artistNames.sorted().flatMap { name -> sorted.filter { plainCreditText(it.artistLine) == name } }
    }

    private fun sections(sort: List<BridgeSortCriterion>): List<BridgeLibraryBrowseSection> {
        var first = 0uL
        return artistNames.sorted().map { name ->
            val count = albumsByArtist.getValue(name).size.toULong()
            BridgeLibraryBrowseSection(personId(name), name, null, first, count, List(count.toInt()) { false }).also { first += count }
        }
    }

    /** What a search for [query] finds: [SEARCH_QUERY] finds one of each kind, any other text nothing. */
    private fun searchResults(query: String): BridgeSearchResults {
        if (!query.equals(SEARCH_QUERY, ignoreCase = true)) return BridgeFixtures.searchResults()
        val album = BROWSE_ALBUMS.first { it.tracks.contains(HARBOR_TRACK) }
        val albumTitle = album.title
        return BridgeFixtures.searchResults(
            albums =
                listOf(
                    BridgeFixtures.albumSearchResult(albumId(albumTitle), albumTitle).copy(artistLine = creditLineNamed(album.artist)),
                ),
            artists = listOf(artistSummary(HARBOR_ARTIST)),
            tracks = listOf(searchTrack(albumTitle, album.artist, HARBOR_TRACK)),
            composers = listOf(composerSummary(HARBOR_COMPOSER)),
            works = listOf(workSummary(HARBOR_WORK, HARBOR_COMPOSER)),
        )
    }

    /** The track of the album titled [albumTitle] that a search lists. */
    private fun searchTrack(
        albumTitle: String,
        artist: String,
        title: String,
    ): BridgeListedTrack {
        val track = BridgeFixtures.trackSearchResult(trackId(albumTitle), releaseId(albumTitle), albumId(albumTitle))
        return track.copy(
            display = track.display.copy(title = title, artistLine = creditLineNamed(artist), albumTitle = albumTitle),
        )
    }
}
