package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.BridgeFixtures
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.data.LiveQueryState
import fm.bae.app.heartersText
import fm.bae.app.playback.NowPlaying
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumdetail.AlbumDetailCallbacks
import fm.bae.app.ui.albumdetail.AlbumDetailPage
import fm.bae.app.ui.albumdetail.AlbumMenuActions
import fm.bae.app.ui.albumdetail.AlbumMenuItems
import fm.bae.app.ui.albumdetail.AlbumOptionsMenu
import fm.bae.app.ui.albumdetail.AlbumPage
import fm.bae.app.ui.albumdetail.AlbumRatingAction
import fm.bae.app.ui.albumdetail.AlbumRatingChoices
import fm.bae.app.ui.albumdetail.DetailsRead
import fm.bae.app.ui.albumdetail.DetailsWording
import fm.bae.app.ui.albumdetail.GalleryAccess
import fm.bae.app.ui.albumdetail.PinMenuItem
import fm.bae.app.ui.albumdetail.PlayMenuActions
import fm.bae.app.ui.albumdetail.ReleaseSheetChoices
import fm.bae.app.ui.albumdetail.StorageRead
import fm.bae.app.ui.albumdetail.albumRatingHeading
import fm.bae.app.ui.albumdetail.deleteAlbumParts
import fm.bae.app.ui.albumdetail.releaseSheetHeading
import fm.bae.app.ui.albumdetail.unavailableReleaseHeading
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidDetailScreen
import fm.bae.app.ui.components.AndroidMenuItemStyle
import fm.bae.app.ui.components.BarSubject
import fm.bae.app.ui.components.PageDeletionError
import fm.bae.app.ui.credits.DetailsOpens
import org.junit.Test
import uniffi.bae_bridge_albums.BridgeAlbumRating
import uniffi.bae_bridge_albums.BridgeHearter
import uniffi.bae_bridge_albums.BridgeRater
import uniffi.bae_bridge_albums.BridgeReleaseChoice
import uniffi.bae_bridge_albums.BridgeReleaseDetails
import uniffi.bae_bridge_albums.BridgeReleasePlayability
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_playback.BridgeNowPlayingDisplay
import uniffi.bae_bridge_playback.BridgeTrackSpan
import uniffi.bae_bridge_shared.BridgeCatalog
import uniffi.bae_bridge_shared.BridgeCurrentTrackState
import uniffi.bae_bridge_shared.BridgeDurationClock
import uniffi.bae_bridge_shared.BridgeFile
import uniffi.bae_bridge_shared.BridgeFileKind
import uniffi.bae_bridge_shared.BridgeLinkSite
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeMessage
import uniffi.bae_bridge_shared.BridgeMessageArg
import uniffi.bae_bridge_shared.BridgeOtherDevice
import uniffi.bae_bridge_shared.BridgeReleaseName
import uniffi.bae_bridge_shared.BridgeSideHeading
import uniffi.bae_bridge_shared.BridgeStars
import uniffi.bae_bridge_shared.BridgeTrackDisplay
import uniffi.bae_bridge_shared.BridgeTrackRating

/** The shots of the album page's boards: the page with its rating and its Play and Details buttons. */
class AlbumBoardShots : BaeBoardShot() {
    /** A track's menu open over the page, on the fifth row: Play, Play next, Add to queue, Add to playlist… and Credits. */
    @Test
    fun androidAlbumTrackMenu() =
        shot("android.album.track-menu") {
            ScreenScene {
                Box {
                    AlbumPageContent(boardAlbum(), playingLowTideHours) { AlbumOptionsMenu(boardMenu) }
                    TrackRowMenu(top = ALBUM_TRACK_MENU_BOTTOM, withAlbum = false, above = true)
                }
            }
        }

    @Test
    fun androidAlbumMenu() =
        shot("android.album.menu") {
            AlbumPageWithMenu(boardAlbum(), rating = AlbumRatingAction.Rate {})
        }

    @Test
    fun androidAlbumRating() =
        shot("android.album.rating") {
            AlbumPage(
                boardAlbum(
                    rating =
                        BridgeAlbumRating.Stars(
                            mine = BridgeStars.FOUR,
                            raters = listOf(BridgeRater.You, BridgeRater.Member("Ana", BridgeStars.FIVE)),
                        ),
                ),
            )
        }

    @Test
    fun androidAlbumRatingHeart() =
        shot("android.album.rating.heart") {
            val hearters = listOf(BridgeHearter.You, BridgeHearter.Member("Ana"))
            val rating = BridgeAlbumRating.Heart(hearted = true, hearters = hearters)
            val heart = AlbumRatingAction.Heart(LocalContext.current.heartersText(hearters), hearted = true, onChoose = {})
            AlbumPageWithMenu(boardAlbum(rating, trackCount = 5), heart)
        }

    @Test
    fun androidAlbumRatingNone() =
        shot("android.album.rating.none") {
            AlbumPageWithMenu(boardAlbum(BridgeAlbumRating.Hidden, trackCount = 5), rating = null)
        }

    @Test
    fun androidAlbumPage() =
        shot("android.album.page") {
            AlbumPage(boardAlbum().playing(playingLowTideHours.track.trackId))
        }

    @Test
    fun androidAlbumRate() =
        shot("android.album.rate") {
            val rating =
                BridgeAlbumRating.Stars(
                    mine = BridgeStars.FOUR,
                    raters = listOf(BridgeRater.You, BridgeRater.Member("Ana", BridgeStars.FIVE)),
                )
            SheetScene(
                heading = albumRatingHeading(rating),
                behind = { AlbumPage(boardAlbum(rating = rating)) },
            ) {
                AlbumRatingChoices(rating = rating, onRate = {})
            }
        }

    @Test
    fun androidAlbumReleaseSheet() =
        shot("android.album.release-sheet") {
            val whole = boardAlbum()
            val album = whole.copy(release = whole.shownRelease.copy(name = BridgeReleaseName.Named("CD")))
            val detail =
                album.copy(
                    choices =
                        album.choices.copy(
                            releases =
                                listOf(
                                    BridgeReleaseChoice(album.shownRelease.id, album.shownRelease.name, holdsCurrentTrack = false),
                                    BridgeReleaseChoice(
                                        "rel-other",
                                        BridgeReleaseName.Named("LP · 2014 reissue"),
                                        holdsCurrentTrack = false,
                                    ),
                                ),
                            showsReleaseChoices = true,
                        ),
                )
            SheetScene(heading = releaseSheetHeading(), behind = { AlbumPage(detail) }) {
                ReleaseSheetChoices(detail.choices, onSelect = {})
            }
        }

    @Test
    fun androidAlbumPageOnAnotherDevice() =
        shot("android.album.page.on-another-device") {
            ScreenScene { UnavailableAlbumPage() }
        }

    @Test
    fun androidAlbumOnAnotherDeviceSheet() =
        shot("android.album.on-another-device-sheet") {
            val message = BridgeMessage("core.release.on_device", listOf(BridgeMessageArg("device", unavailableDevice.name)))
            SheetScene(heading = unavailableReleaseHeading(message), behind = { UnavailableAlbumPage() }) {}
        }

    @Test
    fun androidAlbumDelete() =
        shot("android.album.delete") {
            InPlaceDialogScene(behind = { PageBehind() }) { deleteAlbumParts(onConfirm = {}, onDismiss = {}) }
        }

    @Test
    fun androidAlbumDeleteFailed() =
        shot("android.album.delete.failed") {
            ScreenScene {
                AlbumPageContent(
                    detail = boardAlbum(),
                    bar = playingLowTideHours,
                    overlays = { PageDeletionError { DisplayError("Could not delete the album.") } },
                ) { AlbumOptionsMenu(boardMenu) }
            }
        }

    @Test
    fun androidAlbumRecordSides() =
        shot("android.album.record-sides") {
            val detail = boardAlbum()
            val sides =
                detail.trackList.trackGroups
                    .single()
                    .tracks
                    .chunked(SIDE_LENGTH)
                    .mapIndexed { side, tracks ->
                        PreviewData
                            .trackGroup(
                                tracks.mapIndexed {
                                    index,
                                    track,
                                    ->
                                    track.copy(positionText = (index + 1).toString())
                                },
                            ).copy(
                                heading = BridgeSideHeading.Sided(('A' + side).toString()),
                            )
                    }
            ScreenScene {
                AlbumPageContent(
                    detail =
                        detail
                            .copy(trackList = detail.trackList.copy(trackGroups = sides))
                            .playing(playingLowTideHours.track.trackId),
                    bar = playingLowTideHours,
                ) { AlbumOptionsMenu(boardMenu) }
            }
        }

    @Test
    fun androidAlbumSetPrimaryRelease() =
        shot("android.album.set-primary-release") {
            val detail = twoReleases(boardAlbum(), shownIsPrimary = false)
            AlbumPageWithMenu(detail, rating = AlbumRatingAction.Rate {}, onSetPrimaryRelease = {})
        }
}

@Composable
private fun PageBehind() = AlbumPageContent(boardAlbum(), playingLowTideHours) { AlbumOptionsMenu(boardMenu) }

private const val SIDE_LENGTH = 5

/** [detail] as an album of two releases, the shown one a CD and the other an LP, primary or not. */
internal fun twoReleases(
    detail: AlbumPage,
    shownIsPrimary: Boolean = true,
): AlbumPage {
    val shown = detail.shownRelease.copy(name = BridgeReleaseName.Named("CD"))
    return detail.copy(
        release = shown,
        choices =
            detail.choices.copy(
                releases =
                    listOf(
                        BridgeReleaseChoice(shown.id, shown.name, holdsCurrentTrack = false),
                        BridgeReleaseChoice("rel-other", BridgeReleaseName.Named("LP · 2014 reissue"), holdsCurrentTrack = false),
                    ),
                showsReleaseChoices = true,
                shownReleaseCanBecomePrimary = !shownIsPrimary,
            ),
    )
}

private val ALBUM_MENU_TOP = 48.dp

/** A file of the release's folder, without audio or image content. */
internal fun boardFile(
    name: String,
    kind: BridgeFileKind,
) = BridgeFile(
    id = name,
    originalFilename = name,
    name = name,
    folder = null,
    kind = kind,
    fileSize = 1_000UL,
    contentType = "application/octet-stream",
    isImage = false,
    audioFormat = null,
)

/**
 * "Low Tide Hours" by Mara Quill, a CD on Harbor Records with the first [trackCount] tracks the boards list, one disc,
 * with [rating] as its rating.
 */
internal fun boardAlbum(
    rating: BridgeAlbumRating = BridgeAlbumRating.Stars(mine = null, raters = null),
    trackCount: Int = 10,
    title: String = "Low Tide Hours",
): AlbumPage {
    val tracks =
        listOf(
            "Harbor Lights" to 272,
            "The Long Way Home" to 312,
            "Second Floor" to 225,
            "Low Tide Hours" to 303,
            "Tin Roof" to 341,
            "Margins" to 295,
            "Weather Report Card" to 276,
            "Old Dog" to 177,
            "Night Ferry" to 276,
            "Slow Morning" to 622,
        ).take(trackCount).mapIndexed { index, (title, seconds) ->
            val durationMs = seconds.toULong() * 1_000uL
            PreviewData.track("trk-${index + 1}", title, index + 1).copy(
                durationClock = PreviewData.durationClock(durationMs),
            )
        }
    val album = PreviewData.album(title = title, year = 1992, artistNames = "Mara Quill")
    val release =
        harborRelease.copy(
            id = "rel-alb-1",
            albumId = album.id,
            cover = PreviewData.imageRef(album.title),
        )
    return BridgeFixtures.albumDetail(album, listOf(release), listOf(PreviewData.trackGroup(tracks))).let {
        it.copy(head = it.head.copy(rating = rating))
    }
}

private val unavailableDevice = BridgeOtherDevice.Active("Ana’s Mac")

/** The album the boards draw as held by Ana's Mac only: ten tracks, none of which this device can play. */
private val onAnotherDevice: AlbumPage =
    boardAlbum().let { detail ->
        val release =
            detail.shownRelease.copy(
                playability = BridgeReleasePlayability.OnOtherDevice(unavailableDevice),
                offersPlayback = false,
            )
        detail.copy(release = release)
    }

/** The track playing in the bar behind the album page, 1:28 into 4:51. */
internal val playingNorthbound =
    PlayerStaging(
        elapsedSeconds = 88,
        held = listOf(BridgeTrackSpan(0.0, 0.3)),
        track = northboundTrack(title = "Northbound", cover = PreviewData.imageRef("Northbound")),
        durationSeconds = 291,
    )

@Composable
private fun UnavailableAlbumPage() {
    AlbumPageContent(onAnotherDevice, playingNorthbound) {
        AlbumOptionsMenu(
            AlbumMenuActions(
                play = null,
                rating = { AlbumRatingAction.Rate {} },
                pin = { null },
                onSetPrimaryRelease = null,
                onDelete = {},
            ),
        )
    }
}

/** The title track of the release shown on both the album and playlist boards. */
internal val playingLowTideHours = playingOn(boardAlbum())

/** The fourth track, Low Tide Hours, as it plays in the bar on [detail]'s album. */
internal fun playingOn(detail: AlbumPage): PlayerStaging =
    detail.let {
        val release = detail.shownRelease
        val track = detail.trackGroups.flatMap { it.tracks }.single { it.title == "Low Tide Hours" }
        PlayerStaging(
            elapsedSeconds = 102,
            held = listOf(BridgeTrackSpan(0.0, 0.6)),
            track =
                NowPlaying(
                    trackId = track.id,
                    display =
                        BridgeNowPlayingDisplay.Library(
                            BridgeListedTrack(
                                trackId = track.id,
                                display =
                                    BridgeTrackDisplay(
                                        title = track.title,
                                        artistLine = detail.album.artistLine,
                                        albumId = detail.album.id,
                                        releaseId = release.id,
                                        albumTitle = detail.album.title,
                                        coverImage = release.cover,
                                    ),
                                durationClock = BridgeDurationClock(negative = false, hours = null, minutes = 0u, seconds = 0u),
                                durationMs = 0uL,
                                rating = BridgeTrackRating.Hidden,
                            ),
                        ),
                    sidePausePrompt = null,
                ),
        )
    }

internal val boardMenu =
    AlbumMenuActions(
        play = PlayMenuActions(onShuffle = {}, onPlayNext = {}, onAddToQueue = {}),
        rating = { AlbumRatingAction.Rate {} },
        pin = { null },
        onSetPrimaryRelease = null,
        onDelete = {},
    )

@Composable
private fun AlbumPageWithMenu(
    detail: AlbumPage,
    rating: AlbumRatingAction?,
    onSetPrimaryRelease: (() -> Unit)? = null,
) {
    val menu =
        AlbumMenuActions(
            play = boardMenu.play,
            rating = { rating },
            pin = { PinMenuItem(pinned = true, onClick = {}) },
            onSetPrimaryRelease = onSetPrimaryRelease,
            onDelete = {},
        )
    ScreenScene {
        Box {
            AlbumPageContent(detail, playingLowTideHours) { AlbumOptionsMenu(menu) }
            OpenMenu(top = ALBUM_MENU_TOP, end = ThemeSpace.related) { AndroidMenuItemStyle { AlbumMenuItems(menu, close = {}) } }
        }
    }
}

/** The album page as the boards draw it: its detail screen, with [bar]'s track playing in its bar. */
@Composable
internal fun AlbumPage(detail: AlbumPage) {
    ScreenScene { AlbumPageContent(detail, playingLowTideHours) { AlbumOptionsMenu(boardMenu) } }
}

/** [this] page with the row of the track [trackId] read as the track playback plays. */
internal fun AlbumPage.playing(trackId: String): AlbumPage =
    copy(
        trackList =
            trackList.copy(
                trackGroups =
                    trackList.trackGroups.map { group ->
                        group.copy(
                            tracks =
                                group.tracks.map { track ->
                                    if (track.id == trackId) track.copy(current = BridgeCurrentTrackState.PLAYING) else track
                                },
                        )
                    },
            ),
    )

/** What a tap on a name, a work or a catalog in the release's details opens in a shot: nothing. */
internal val noDetailsOpens = DetailsOpens(person = {}, work = {})

/** The album page scrolled to the release's [details] under its last track, as the credits boards draw it. */
@Composable
internal fun AlbumPageAtDetails(
    detail: AlbumPage,
    details: BridgeReleaseDetails,
) {
    val state = rememberLazyListState()
    LaunchedEffect(Unit) { state.scrollToItem(Int.MAX_VALUE) }
    ScreenScene {
        AlbumPageContent(
            detail = detail.playing(playingLowTideHours.track.trackId),
            bar = playingLowTideHours,
            details = details,
            state = state,
        ) { AlbumOptionsMenu(boardMenu) }
    }
}

@Composable
internal fun AlbumPageContent(
    detail: AlbumPage,
    bar: PlayerStaging,
    details: BridgeReleaseDetails? = null,
    state: LazyListState = rememberLazyListState(),
    barSubject: BarSubject? = null,
    storage: BridgeReleaseStorageBand = BridgeFixtures.releaseStorage(),
    downloadControl: @Composable (BridgeReleaseStorageBand) -> Unit = {},
    overlays: @Composable () -> Unit = {},
    actions: @Composable RowScope.() -> Unit,
) {
    Covers {
        AndroidDetailScreen(
            onBack = {},
            backLabel = stringResource(R.string.back_to_library),
            nowPlayingBar = { Bar(bar) },
            barSubject = rememberUpdatedState(barSubject),
            listState = state,
            actions = actions,
        ) {
            overlays()
            Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
                AlbumDetailPage(
                    detail = detail,
                    cover = detail.shownRelease.cover,
                    callbacks = noAlbumCallbacks,
                    storage = storageRead(storage),
                    releaseDownloadControl = downloadControl,
                    gallery = { GalleryAccess(read = { null }, focus = {}) },
                    shownRating = { detail.rating },
                    details = detailsRead(details),
                    detailsOpens = noDetailsOpens,
                    state = state,
                    wording = shotWording,
                )
            }
        }
    }
}

/** The album page's commands as a shot draws them: each does nothing. */
internal val noAlbumCallbacks =
    AlbumDetailCallbacks(
        onSelectRelease = {},
        onPause = {},
        onResume = {},
        onPlayTrack = {},
        onPlayRelease = {},
        onShuffleRelease = {},
        onPlayReleaseNext = {},
        onAddReleaseToQueue = {},
        onRateAlbum = {},
        track = noTrackActions,
    )

/** The details read of a shot or a test: it has answered with [details]. */
internal fun storageRead(storage: BridgeReleaseStorageBand) = StorageRead(mutableStateOf(LiveQueryState.Answered(storage)), retry = {})

internal fun detailsRead(details: BridgeReleaseDetails?) = DetailsRead(mutableStateOf(LiveQueryState.Answered(details)), retry = {})

/** What a shot, which has no native library, says for the names the bridge gives Details. */
internal val shotWording =
    DetailsWording(
        catalogName = { if (it == BridgeCatalog.DISCOGS) "Discogs" else "MusicBrainz" },
        catalogSite = { if (it == BridgeCatalog.DISCOGS) BridgeLinkSite.DISCOGS else BridgeLinkSite.MUSIC_BRAINZ },
        audioChannelsKey = { "core.audio.channels.stereo" },
    )

/** Where the board draws the foot of the fifth track's open menu, over its row, from the screen's foot. */
private val ALBUM_TRACK_MENU_BOTTOM = 230.dp
