package fm.bae.app

import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumpage.AlbumPage
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge_albums.BridgeAlbumHead
import uniffi.bae_bridge_albums.BridgeAlbumRating
import uniffi.bae_bridge_albums.BridgeAlbumReleaseChoices
import uniffi.bae_bridge_albums.BridgeAlbumTrackList
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeReleaseChoice
import uniffi.bae_bridge_albums.BridgeReleasePlayability
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_albums.BridgeReleaseStorageState
import uniffi.bae_bridge_albums.BridgeRevealedTrackPlace
import uniffi.bae_bridge_albums.BridgeTrackGroup
import uniffi.bae_bridge_people.BridgeWorkReleaseSummary
import uniffi.bae_bridge_playback.BridgeCastReceiver
import uniffi.bae_bridge_playback.BridgeListedCastReceiver
import uniffi.bae_bridge_playback.BridgeRendererKind
import uniffi.bae_bridge_playlists.BridgePlaylistCard
import uniffi.bae_bridge_playlists.BridgePlaylistCover
import uniffi.bae_bridge_playlists.BridgePlaylistEntryRow
import uniffi.bae_bridge_playlists.BridgePlaylistHead
import uniffi.bae_bridge_playlists.BridgePlaylistListRow
import uniffi.bae_bridge_playlists.BridgePlaylistSummary
import uniffi.bae_bridge_playlists.BridgeSharing
import uniffi.bae_bridge_search.BridgeAlbumSearchResult
import uniffi.bae_bridge_search.BridgeSearchResults
import uniffi.bae_bridge_search.BridgeSearchSectionCounts
import uniffi.bae_bridge_settings.BridgeAlbumHeadDetail
import uniffi.bae_bridge_settings.BridgeCacheLimit
import uniffi.bae_bridge_settings.BridgeCacheLimitChoice
import uniffi.bae_bridge_settings.BridgeCatalogService
import uniffi.bae_bridge_settings.BridgeCatalogSource
import uniffi.bae_bridge_settings.BridgeCatalogSources
import uniffi.bae_bridge_settings.BridgeConfig
import uniffi.bae_bridge_settings.BridgeDeviceStorage
import uniffi.bae_bridge_settings.BridgeDiscogsTokenStatus
import uniffi.bae_bridge_settings.BridgeLoudness
import uniffi.bae_bridge_settings.BridgeMcpConfig
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.BridgeRecordedStorage
import uniffi.bae_bridge_settings.BridgeSaveExtras
import uniffi.bae_bridge_settings.BridgeSourceAvailability
import uniffi.bae_bridge_settings.BridgeStorageKind
import uniffi.bae_bridge_settings.BridgeStoragePart
import uniffi.bae_bridge_settings.BridgeSubsonicConfig
import uniffi.bae_bridge_settings.BridgeSubsonicNetwork
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeArtistSummary
import uniffi.bae_bridge_shared.BridgeCastTranscodeFormat
import uniffi.bae_bridge_shared.BridgeComposerSummary
import uniffi.bae_bridge_shared.BridgeCountLabel
import uniffi.bae_bridge_shared.BridgeCreditLine
import uniffi.bae_bridge_shared.BridgeDurationClock
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeImportDestination
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.BridgeMemberRef
import uniffi.bae_bridge_shared.BridgeQueueWait
import uniffi.bae_bridge_shared.BridgeReleaseName
import uniffi.bae_bridge_shared.BridgeSidePauseCountdown
import uniffi.bae_bridge_shared.BridgeStorageLocation
import uniffi.bae_bridge_shared.BridgeSyncShown
import uniffi.bae_bridge_shared.BridgeSyncTone
import uniffi.bae_bridge_shared.BridgeTrackDisplay
import uniffi.bae_bridge_shared.BridgeTrackRating
import uniffi.bae_bridge_shared.BridgeTrackRow
import uniffi.bae_bridge_shared.BridgeWorkSummary
import uniffi.bae_bridge_sync.BridgeCloudHome
import uniffi.bae_bridge_sync.BridgeSyncStatusSnapshot
import uniffi.bae_bridge_transfers.BridgeDownloadCounts
import uniffi.bae_bridge_transfers.BridgeDownloadProgress

/**
 * Plain `Bridge*` data-class constructors for the JVM unit tests. These build
 * the uniffi types directly — no native lib, no `AppHandle` — so the data layer
 * can be exercised without the Rust runtime.
 */
object BridgeFixtures {
    /** The person who owns the playlists and whose plays History lists. */
    val person1 = BridgeMemberRef(member = "person-1", name = "Mara", initials = "M", avatarVersion = null)

    /** A cloud home recorded on an S3 bucket. */
    val recordedCloudHome =
        BridgeCloudHome.Recorded(BridgeStorageLocation.S3("music", "us-east-1", null, null))

    fun album(
        id: String,
        title: String = "Album Title",
        primaryReleaseId: String = "rel-$id",
    ): BridgeAlbum =
        BridgeAlbum(
            id = id,
            title = title,
            year = null,
            isCompilation = false,
            artistLine = creditLineNamed("Artist Name"),
            primaryReleaseId = primaryReleaseId,
            cover = null,
        )

    fun release(
        id: String,
        albumId: String,
        galleryItemCount: UInt = 0u,
    ): BridgeRelease =
        BridgeRelease(
            id = id,
            albumId = albumId,
            name = BridgeReleaseName.Numbered(1),
            editionTerms = emptyList(),
            mediaTerms = emptyList(),
            pressingDetails = emptyList(),
            galleryItemCount = galleryItemCount,
            playability = BridgeReleasePlayability.Playable,
            offersPlayback = true,
            totalDuration = null,
            cover = null,
            discogsPage = null,
        )

    /** A release on this phone with nothing under way. */
    fun releaseStorage(showsTransferLines: Boolean = false): BridgeReleaseStorageBand =
        BridgeReleaseStorageBand(
            storageState = BridgeReleaseStorageState.OnOneDevice,
            storageActions = emptyList(),
            change = null,
            transitioning = false,
            unplayableLine = null,
            showsTransferLines = showsTransferLines,
            downloadStatus = null,
            moveToThisDeviceError = null,
            moveFailure = null,
        )

    internal fun albumDetail(
        album: BridgeAlbum,
        releases: List<BridgeRelease> = listOf(release(id = album.primaryReleaseId, albumId = album.id)),
        trackGroups: List<BridgeTrackGroup> = emptyList(),
        revealedPlace: BridgeRevealedTrackPlace? = null,
    ): AlbumPage =
        AlbumPage(
            head = BridgeAlbumHead(album = album, rating = BridgeAlbumRating.Stars(mine = null, raters = null)),
            choices =
                BridgeAlbumReleaseChoices(
                    releases = releases.map { BridgeReleaseChoice(id = it.id, name = it.name, holdsCurrentTrack = false) },
                    shownReleaseIndex = 0u,
                    shownReleaseCanBecomePrimary = false,
                    showsReleaseChoices = releases.size > 1,
                ),
            release = releases.first(),
            trackList =
                BridgeAlbumTrackList(
                    trackGroups = trackGroups,
                    revealedPlace = revealedPlace,
                ),
        )

    fun albumSearchResult(
        id: String = "alb-1",
        title: String = "Album Title",
    ): BridgeAlbumSearchResult =
        BridgeAlbumSearchResult(
            id = id,
            title = title,
            year = null,
            artistLine = creditLineNamed("Artist Name"),
            cover = null,
        )

    fun trackSearchResult(
        id: String = "trk-1",
        releaseId: String = "rel-1",
        albumId: String = "alb-1",
    ): BridgeListedTrack =
        BridgeListedTrack(
            trackId = id,
            display =
                BridgeTrackDisplay(
                    title = "Track Title",
                    artistLine = creditLineNamed("Artist Name"),
                    albumId = albumId,
                    releaseId = releaseId,
                    albumTitle = "Album Title",
                    coverImage = null,
                ),
            durationClock = BridgeDurationClock(negative = false, hours = null, minutes = 3u, seconds = 0u),
            durationMs = 180_000uL,
            rating = BridgeTrackRating.Hidden,
        )

    fun artistSummary(
        personId: String = "artist-1",
        name: String = "Artist Name",
    ): BridgeArtistSummary =
        BridgeArtistSummary(
            personId = personId,
            name = name,
            countLine = BridgeCountLabel(key = "core.library.album_count", count = 1uL),
            image = null,
        )

    fun playlistSummary(
        id: String = "playlist-1",
        name: String = "Late night",
        sharing: BridgeSharing = BridgeSharing.PRIVATE,
        cover: BridgePlaylistCover = BridgePlaylistCover.Single(cover = null),
        trackCount: ULong = 12uL,
    ): BridgePlaylistSummary =
        BridgePlaylistSummary(
            card = playlistCard(id, name, sharing, cover, trackCount),
            owner = person1,
            yours = true,
            headerSharing = sharing,
            totalDuration = null,
        )

    fun playlistEntry(
        positionId: String,
        title: String,
        canMoveUp: Boolean = false,
        canMoveDown: Boolean = false,
        artist: String = "Artist Name",
        album: String = "Album Title",
        durationMs: ULong = 180_000uL,
        coverImage: BridgeImageRef? = null,
    ): BridgePlaylistEntryRow =
        BridgePlaylistEntryRow(
            positionId = positionId,
            trackRow =
                BridgeTrackRow(
                    track =
                        BridgeListedTrack(
                            trackId = "track-$positionId",
                            display =
                                BridgeTrackDisplay(
                                    title = title,
                                    artistLine = creditLineNamed(artist),
                                    albumId = "album-1",
                                    releaseId = "rel-1",
                                    albumTitle = album,
                                    coverImage = coverImage,
                                ),
                            durationClock = PreviewData.durationClock(durationMs),
                            durationMs = durationMs,
                            rating = BridgeTrackRating.Hidden,
                        ),
                    current = null,
                ),
            number = 1uL,
            canMoveUp = canMoveUp,
            canMoveDown = canMoveDown,
        )

    fun playlistRow(
        id: String = "playlist-1",
        name: String = "Late night",
        sharing: BridgeSharing = BridgeSharing.PRIVATE,
    ): BridgePlaylistListRow =
        BridgePlaylistListRow(
            playlist = playlistCard(id, name, sharing),
            yours = true,
        )

    fun playlistCard(
        id: String,
        name: String,
        sharing: BridgeSharing,
        cover: BridgePlaylistCover = BridgePlaylistCover.Single(cover = null),
        trackCount: ULong = 12uL,
    ): BridgePlaylistCard =
        BridgePlaylistCard(
            id = id,
            name = name,
            sharing = sharing,
            trackCount = BridgeCountLabel(key = "core.library.track_count", count = trackCount),
            cover = cover,
        )

    fun playlistHead(
        summary: BridgePlaylistSummary = playlistSummary(),
        empty: Boolean = false,
    ): BridgePlaylistHead = BridgePlaylistHead(summary = summary, empty = empty)

    fun composerSummary(
        personId: String = "artist-1",
        name: String = "Composer Name",
    ): BridgeComposerSummary =
        BridgeComposerSummary(
            personId = personId,
            name = name,
            countLine = BridgeCountLabel(key = "core.library.work_count", count = 1uL),
            image = null,
        )

    fun workSummary(
        workId: String = "work-1",
        title: String = "Work Title",
    ): BridgeWorkSummary =
        BridgeWorkSummary(
            workId = workId,
            title = title,
            composerNames = "Composer Name",
            representativeCover = null,
        )

    fun browseTrack(
        id: String = "trk-1",
        releaseId: String = "rel-1",
        title: String = "Track Title",
        cover: BridgeImageRef? = null,
    ): BridgeListedTrack {
        val track = trackSearchResult(id = id, releaseId = releaseId)
        return track.copy(display = track.display.copy(title = title, coverImage = cover))
    }

    fun workRelease(
        releaseId: String = "rel-1",
        albumId: String = "album-1",
        albumTitle: String = "Album Title",
    ): BridgeWorkReleaseSummary =
        BridgeWorkReleaseSummary(
            releaseId = releaseId,
            albumId = albumId,
            albumTitle = albumTitle,
            name = BridgeReleaseName.Numbered(1L),
            media = emptyList(),
            cover = null,
        )

    fun searchResults(
        albums: List<BridgeAlbumSearchResult> = emptyList(),
        artists: List<BridgeArtistSummary> = emptyList(),
        tracks: List<BridgeListedTrack> = emptyList(),
        composers: List<BridgeComposerSummary> = emptyList(),
        works: List<BridgeWorkSummary> = emptyList(),
    ): BridgeSearchResults =
        BridgeSearchResults(
            albums = albums,
            artists = artists,
            tracks = tracks.map { BridgeTrackRow(track = it, current = null) },
            composers = composers,
            works = works,
            found =
                albums.isNotEmpty() || artists.isNotEmpty() || tracks.isNotEmpty() ||
                    composers.isNotEmpty() || works.isNotEmpty(),
            sectionCounts =
                BridgeSearchSectionCounts(
                    albums = albums.size.toULong(),
                    artists = artists.size.toULong(),
                    tracks = tracks.size.toULong(),
                    composers = composers.size.toULong(),
                    works = works.size.toULong(),
                ),
        )

    /** The sync status of a library whose state core words by [statusKey], drawn in [tone]. */
    fun syncStatus(
        statusKey: String,
        tone: BridgeSyncTone,
    ) = BridgeSyncStatusSnapshot(
        shown =
            BridgeSyncShown(
                statusKey = statusKey,
                shortStatusKey = statusKey,
                tone = tone,
                cause = null,
                fix = null,
                lastSynced = null,
            ),
        setupRunning = false,
        cloudHome = recordedCloudHome,
        undoneSetup = null,
    )

    fun downloadCounts(
        queued: UInt = 0u,
        active: UInt = 0u,
        failed: UInt = 0u,
        wait: BridgeQueueWait? = null,
    ): BridgeDownloadCounts =
        BridgeDownloadCounts(
            total =
                BridgeDownloadProgress(
                    queued = queued,
                    active = active,
                    failed = failed,
                ),
            hasEntries = queued + active + failed > 0u,
            hasFailures = failed > 0u,
            wait = wait,
            paused = wait == BridgeQueueWait.PAUSED,
        )

    fun castReceiver(
        id: String = "cast-1",
        name: String = "Kitchen",
        kind: BridgeRendererKind = BridgeRendererKind.CAST,
    ): BridgeCastReceiver =
        BridgeCastReceiver(id = id, name = name, kind = kind, model = null, address = "192.168.1.40", takesVolume = true)

    /** The picker's rows: [casting] first when there is one, then [found]. */
    fun listedReceivers(
        casting: BridgeCastReceiver? = null,
        found: List<BridgeCastReceiver> = emptyList(),
    ): List<BridgeListedCastReceiver> =
        listOfNotNull(casting?.let { BridgeListedCastReceiver(receiver = it, isCasting = true) }) +
            found.map { BridgeListedCastReceiver(receiver = it, isCasting = false) }

    fun library(
        id: String,
        name: String = "Library $id",
    ): BridgeLibrary =
        BridgeLibrary(
            id = id,
            name = name,
            path = "/tmp/$id",
            state = BridgeLibraryState.Openable(BridgeStorageLocation.S3("music", "us-east-1", null, null)),
            isActive = false,
            offersOpen = true,
        )

    fun recordedStorage(): BridgeRecordedStorage =
        BridgeRecordedStorage(
            location = BridgeStorageLocation.S3("music", "us-east-1", null, null),
            access = BridgeMemberAccess.S3AccessKey("AKIA4EXAMPLEOLD"),
        )

    fun config(libraryId: String = "lib-1"): BridgeConfig =
        BridgeConfig(
            libraryId = libraryId,
            libraryPath = "/tmp/lib",
            pauseBetweenSides = false,
            loudness = BridgeLoudness.ALBUM,
            sidePauseCountdown = BridgeSidePauseCountdown.OFF,
            maxConcurrentUploads = 3u,
            maxConcurrentDownloads = 3u,
            maxConcurrentTransfers = 8u,
            identifyAutomatically = true,
            importWhenIdentified = false,
            importDestination = BridgeImportDestination.CLOUD,
            // Every source in core's order, matching this fixture's Discogs
            // state below: MusicBrainz is asked and, as the only source still
            // being asked, cannot be switched off; Discogs holds no key, so its
            // switch cannot be moved either.
            lookupCatalogs =
                listOf(
                    BridgeCatalogSources(
                        catalog = BridgeLookupCatalog.MUSIC_BRAINZ,
                        sources =
                            listOf(
                                BridgeCatalogSource(
                                    service = BridgeCatalogService.OFFICIAL,
                                    availability = BridgeSourceAvailability.ON,
                                    canChange = false,
                                ),
                            ),
                    ),
                    BridgeCatalogSources(
                        catalog = BridgeLookupCatalog.DISCOGS,
                        sources =
                            listOf(
                                BridgeCatalogSource(
                                    service = BridgeCatalogService.OFFICIAL,
                                    availability = BridgeSourceAvailability.NOT_CONFIGURED,
                                    canChange = false,
                                ),
                            ),
                    ),
                ),
            hasMirrors = false,
            hasSourceToSearch = true,
            discogsKeyNeeded = true,
            showRemainingTime = false,
            libraryFullWidth = false,
            albumHeadDetail = BridgeAlbumHeadDetail.LESS,
            askBeforeUnpinning = true,
            saveExtras =
                BridgeSaveExtras(
                    embedCover = true,
                    coverFile = true,
                    loudnessTags = true,
                ),
            castEnabled = false,
            castTranscodeFormat = BridgeCastTranscodeFormat.MP3,
            mcp = BridgeMcpConfig(enabled = false, port = 47777u),
            discogsTokenStatus = BridgeDiscogsTokenStatus.NOT_CONFIGURED,
            subsonic =
                BridgeSubsonicConfig(
                    enabled = false,
                    port = 4533u,
                    username = "",
                    network = BridgeSubsonicNetwork.ThisMachine,
                ),
        )

    /**
     * What a phone keeps: 2.4 GB pinned, 1.2 GB cached, 260 MB of library, and, when [beforeReset] is given, that
     * many bytes a reset kept. The cache keeps up to 20 GB, and the cache can be cleared while it holds bytes.
     */
    fun deviceStorage(beforeReset: ULong? = null): BridgeDeviceStorage {
        val pinned = 2_400_000_000uL
        val cache = 1_200_000_000uL
        val library = 260_000_000uL
        val total = pinned + cache + library + (beforeReset ?: 0uL)
        return BridgeDeviceStorage(
            total = total,
            parts =
                listOfNotNull(
                    BridgeStoragePart(BridgeStorageKind.PINNED, pinned),
                    BridgeStoragePart(BridgeStorageKind.CACHE, cache),
                    BridgeStoragePart(BridgeStorageKind.LIBRARY, library),
                    beforeReset?.let { BridgeStoragePart(BridgeStorageKind.BEFORE_RESET, it) },
                ),
            cache = cache,
            canClearCache = cache > 0uL,
            cacheLimit = cacheLimit(BridgeCacheLimitChoice.GB20, 20),
            cacheLimits =
                listOf(
                    cacheLimit(BridgeCacheLimitChoice.GB1, 1),
                    cacheLimit(BridgeCacheLimitChoice.GB5, 5),
                    cacheLimit(BridgeCacheLimitChoice.GB10, 10),
                    cacheLimit(BridgeCacheLimitChoice.GB20, 20),
                    cacheLimit(BridgeCacheLimitChoice.GB50, 50),
                ),
            beforeReset = beforeReset,
        )
    }

    private fun cacheLimit(
        choice: BridgeCacheLimitChoice,
        gigabytes: Int,
    ) = BridgeCacheLimit(choice, gigabytes.toULong() * 1_000_000_000uL)
}

/** A credit line as plain text, for a test that does not read it in a language. */
fun plainCreditText(line: BridgeCreditLine): String = line.names.joinToString(", ") { it.name }

/** The name the fake and smoke tests give their fixture library. */
const val RUN_LIBRARY = "Test Library"

/** The name of the second library in a device's list. */
const val SECOND_LIBRARY = "Second Library"

/** The title of the fixture album. */
const val TWELVE_DISC_ALBUM = "Album 00"

/** The title of the fake library's playlist of three tracks of [TWELVE_DISC_ALBUM], in the order of their titles. */
const val LONG_PLAYLIST = "Late night"

/** The title of the fake library's playlist of one track, [TWELVE_DISC_ALBUM]'s first. */
const val SHORT_PLAYLIST = "Kitchen radio"

/** The title of the track on [disc] at [number] in [TWELVE_DISC_ALBUM]. */
fun twelveDiscTrack(
    disc: Int,
    number: Int,
): String = "$TWELVE_DISC_ALBUM Track $disc-%02d".format(number)

/** The titles of the tracks on the fake album's second release. */
val SECOND_RELEASE_TRACKS = (1..3).map { "$TWELVE_DISC_ALBUM Other Track $it" }

/** The file name of the first picture on the fake album's second release. */
const val FIRST_PICTURE = "front.jpg"

/** The file name of the second picture on the fake album's second release. */
const val SECOND_PICTURE = "spine.jpg"

/** The names of the receivers the settings fake reports, in order. */
val RECEIVER_NAMES = listOf("Test Speaker A", "Test Speaker B")

/** The S3 credentials the fake-core tests enter. */
internal const val TEST_ACCESS_KEY = "test-access"
internal const val TEST_SECRET_KEY = "test-secret"
