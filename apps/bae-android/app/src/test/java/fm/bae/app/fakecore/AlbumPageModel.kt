package fm.bae.app.fakecore

import android.net.Uri
import fm.bae.app.ui.albumpage.AlbumPage
import uniffi.bae_bridge_albums.BridgeAlbumDetailRequest
import uniffi.bae_bridge_albums.BridgeAlbumHead
import uniffi.bae_bridge_albums.BridgeAlbumRating
import uniffi.bae_bridge_albums.BridgeAlbumReleaseChoices
import uniffi.bae_bridge_albums.BridgeAlbumTrackList
import uniffi.bae_bridge_albums.BridgeHearter
import uniffi.bae_bridge_albums.BridgeRater
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeReleaseChoice
import uniffi.bae_bridge_albums.BridgeReleaseDetails
import uniffi.bae_bridge_albums.BridgeReleaseGallery
import uniffi.bae_bridge_albums.BridgeTrackCredits
import uniffi.bae_bridge_albums.BridgeTrackGroup
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeCoverKey
import uniffi.bae_bridge_shared.BridgeStars

/**
 * One release of an album as a fake core holds it: the release, its tracks by side, the image files its gallery lists
 * in order, and the details the album page's Details block shows, when a test gives them.
 */
internal class ModelRelease(
    val release: BridgeRelease,
    val trackGroups: List<BridgeTrackGroup>,
    val pictures: List<String> = emptyList(),
    val details: BridgeReleaseDetails? = null,
    val credits: Map<String, BridgeTrackCredits> = emptyMap(),
) {
    val tracks get() = trackGroups.flatMap { it.tracks }
}

/**
 * What a fake core knows of one album's page, as the bridge's own records: the album, its releases, which of them is
 * the primary release and the album's rating. [page] answers the page's four reads for the release a request chooses,
 * so a call that changes the album (a rating, a new primary release) changes what each read answers next.
 */
internal class AlbumPageModel(
    private val album: BridgeAlbum,
    private val releases: List<ModelRelease>,
    rating: BridgeAlbumRating = BridgeAlbumRating.Stars(mine = null, raters = null),
) {
    /** The page on Discogs of the releases' saved covers, when a test says they are Discogs images. */
    @Volatile var discogsCover: Uri? = null

    private val lock = Any()
    private var primaryId = album.primaryReleaseId
    private var rating = rating

    init {
        check(
            releases.any { it.release.id == primaryId },
        ) { "the album's primary release ${album.primaryReleaseId} is none of its releases" }
    }

    val albumId: String get() = album.id

    /** The album as the page's head reads it, with the release that is primary now. */
    fun head(): BridgeAlbumHead = synchronized(lock) { BridgeAlbumHead(album = album.copy(primaryReleaseId = primaryId), rating = rating) }

    /** The page's four reads for the release [chosenReleaseId] names, or the primary release for none. */
    fun page(chosenReleaseId: String?): AlbumPage =
        synchronized(lock) {
            val primary = releases.first { it.release.id == primaryId }
            val shown = releases.firstOrNull { it.release.id == chosenReleaseId } ?: primary
            val ordered = listOf(primary) + releases.filter { it !== primary }
            AlbumPage(
                head = head(),
                choices =
                    BridgeAlbumReleaseChoices(
                        releases =
                            ordered.map {
                                BridgeReleaseChoice(
                                    id = it.release.id,
                                    name = it.release.name,
                                    holdsCurrentTrack = false,
                                )
                            },
                        shownReleaseIndex = ordered.indexOf(shown).toUInt(),
                        shownReleaseCanBecomePrimary = shown !== primary,
                        showsReleaseChoices = releases.size > 1,
                    ),
                release = shown.release,
                trackList =
                    BridgeAlbumTrackList(
                        trackGroups = shown.trackGroups,
                        revealedPlace = null,
                    ),
            )
        }

    /** The request's page. */
    fun page(request: BridgeAlbumDetailRequest): AlbumPage = page(request.chosenReleaseId)

    /** Make [releaseId] the album's primary release, as core's write does. */
    fun makePrimary(releaseId: String) {
        synchronized(lock) {
            check(releases.any { it.release.id == releaseId }) { "$releaseId is no release of $albumId" }
            primaryId = releaseId
        }
    }

    /** Give the album the person's [stars], or none, as core's write does. */
    fun rate(stars: BridgeStars?) {
        synchronized(lock) {
            rating = BridgeAlbumRating.Stars(mine = stars, raters = if (stars == null) null else listOf(BridgeRater.You))
        }
    }

    /** Heart the album or take the heart off, as core's write does. */
    fun heart(hearted: Boolean) {
        synchronized(lock) {
            rating = BridgeAlbumRating.Heart(hearted = hearted, hearters = if (hearted) listOf(BridgeHearter.You) else null)
        }
    }

    /** The library rates its albums with hearts from now on, as a change of the library's rating system does. */
    fun rateWithHearts() {
        synchronized(lock) { rating = BridgeAlbumRating.Heart(hearted = false, hearters = null) }
    }

    /** Whether [releaseId] is one of the album's releases. */
    fun hasRelease(releaseId: String): Boolean = releases.any { it.release.id == releaseId }

    /** How many tracks the release [releaseId] has, which core's queue writes answer with. */
    fun trackCount(releaseId: String): UInt =
        releases
            .first { it.release.id == releaseId }
            .tracks.size
            .toUInt()

    /** The details of the release [releaseId], when the test gave it any. */
    fun details(releaseId: String): BridgeReleaseDetails? = releases.firstOrNull { it.release.id == releaseId }?.details

    /** The credits of the track [trackId], with no credit but its place, or none when no release has the track. */
    fun credits(trackId: String): BridgeTrackCredits? =
        releases.firstNotNullOfOrNull { it.credits[trackId] } ?: releases.flatMap { it.tracks }.firstOrNull { it.id == trackId }?.let {
            BridgeTrackCredits(trackId = it.id, title = it.title, positionText = it.positionText, sections = emptyList())
        }

    /** The gallery of the release [releaseId] shown on the picture [focus] names, or none for a release of another album. */
    fun gallery(
        releaseId: String,
        focus: BridgeCoverKey?,
    ): BridgeReleaseGallery? =
        releases
            .firstOrNull {
                it.release.id == releaseId
            }?.let { ReleaseGalleryPictures.gallery(releaseId, it.pictures, focus, discogsCover) }
}
