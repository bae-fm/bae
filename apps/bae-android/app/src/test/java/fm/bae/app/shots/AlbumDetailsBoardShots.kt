package fm.bae.app.shots

import android.net.Uri
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.creditLineNamed
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.credits.AndroidTrackCredits
import org.junit.Test
import uniffi.bae_bridge_albums.BridgeCopyLine
import uniffi.bae_bridge_albums.BridgeCoveredTracks
import uniffi.bae_bridge_albums.BridgeCreditsSection
import uniffi.bae_bridge_albums.BridgeDetailsCredit
import uniffi.bae_bridge_albums.BridgeDetailsWork
import uniffi.bae_bridge_albums.BridgeFactLine
import uniffi.bae_bridge_albums.BridgeNameLink
import uniffi.bae_bridge_albums.BridgePeopleLine
import uniffi.bae_bridge_albums.BridgeReleaseDetails
import uniffi.bae_bridge_albums.BridgeReleaseHead
import uniffi.bae_bridge_albums.BridgeTrackCredits
import uniffi.bae_bridge_albums.BridgeTrackRun
import uniffi.bae_bridge_albums.BridgeWorksHeading
import uniffi.bae_bridge_shared.BridgeAudioFormat
import uniffi.bae_bridge_shared.BridgeCatalog
import uniffi.bae_bridge_shared.BridgeCreditRole
import uniffi.bae_bridge_shared.BridgeDurationUnits
import uniffi.bae_bridge_shared.BridgeEditionLabel
import uniffi.bae_bridge_shared.BridgeFactTerm
import uniffi.bae_bridge_shared.BridgePersonLink
import uniffi.bae_bridge_shared.BridgeReleaseRecord
import uniffi.bae_bridge_shared.BridgeSourceAudioDescriptor
import uniffi.bae_bridge_shared.BridgeSourceAudioLayout
import uniffi.bae_bridge_shared.BridgeSourceAudioSummary
import uniffi.bae_bridge_shared.BridgeTermLabel
import uniffi.bae_bridge_shared.BridgeWorkPage

/** The shots of the album page scrolled to its details and of a track's Credits, which draw what core gives, as the boards do. */
class AlbumDetailsBoardShots : BaeBoardShot() {
    @Test
    fun androidAlbumCredits() = shot("android.album.credits") { AlbumPageAtDetails(boardAlbum(), creditedDetails()) }

    @Test
    fun androidAlbumCreditsNone() = shot("android.album.credits.none") { AlbumPageAtDetails(boardAlbum(), releaseDetails()) }

    @Test
    fun androidAlbumTrackCredits() =
        shot("android.album.track-credits") {
            val detail = boardAlbum()
            val track = detail.trackGroups.flatMap { it.tracks }[3]
            val credits = trackCreditsOf(track.id, track.title, track.positionText, withWork = true)
            SheetScene(
                heading = AndroidSheetHeading(track.title, stringResource(R.string.track_one, track.positionText)),
                top = 330.dp,
                behind = { AlbumPage(detail) },
            ) {
                AndroidTrackCredits(credits, opens)
            }
        }
}

private val opens = noDetailsOpens

/** The credits of a track of Low Tide Hours as its board lists them: its work when [withWork], then musicians and production. */
internal fun trackCreditsOf(
    trackId: String,
    title: String,
    positionText: String,
    withWork: Boolean,
) = BridgeTrackCredits(
    trackId = trackId,
    title = title,
    positionText = positionText,
    sections =
        listOfNotNull(
            BridgeCreditsSection
                .Works(
                    BridgeWorksHeading.WORK,
                    listOf(work("Low Tide Suite: I. Ebb", "Ada Lindqvist")),
                ).takeIf { withWork },
            BridgeCreditsSection.Musicians(
                listOf(
                    credit("Piano", "Juno Vale"),
                    credit("Double bass", "Tomas Reye"),
                    credit("Strings", "Northlight String Quartet"),
                ),
            ),
            BridgeCreditsSection.Production(
                listOf(
                    credit("Producer", "Ines Varga"),
                    credit("Engineer", "Pell Marsh"),
                    credit("Mixer", "Pell Marsh"),
                    credit("Mastering", "Leo Brandt"),
                ),
            ),
        ),
)

private fun person(name: String) = BridgeNameLink(name, BridgePersonLink.Artist("art-$name"), null)

internal fun run(
    first: Int,
    last: Int = first,
) = BridgeTrackRun(first.toString(), last.toString(), (last - first + 1).toUInt())

private fun covered(vararg runs: BridgeTrackRun) =
    when {
        runs.isEmpty() -> null
        runs.size == 1 && runs[0].count == 1u -> BridgeCoveredTracks.One(runs[0].first)
        else -> BridgeCoveredTracks.Runs(runs.toList())
    }

internal fun credit(
    role: String,
    names: String,
    vararg tracks: BridgeTrackRun,
) = BridgeDetailsCredit(
    role = BridgeCreditRole(BridgeTermLabel.Verbatim(role), emptyList()),
    people = names.split(" and ").map(::person),
    picture = PreviewData.imageRef(names.substringBefore(" and ")),
    tracks = covered(*tracks),
)

internal fun work(
    title: String,
    composers: String,
    depth: UInt = 0u,
    vararg tracks: BridgeTrackRun,
) = BridgeDetailsWork(
    workId = "work-$title",
    title = title,
    depth = depth,
    page = BridgeWorkPage.Held("work-$title"),
    composers = composers.takeIf { it.isNotEmpty() }?.let { BridgePeopleLine(it.split(" and ").map(::person)) },
    tracks = covered(*tracks),
)

private fun line(
    separator: String,
    vararg terms: String,
) = BridgeFactLine(
    BridgeTermLabel.Localized(separator),
    terms.map { BridgeFactTerm.Worded(BridgeTermLabel.Verbatim(it)) },
)

/** Low Tide Hours' details with its release lines and catalogs, and no credits. */
internal fun releaseDetails(): BridgeReleaseDetails {
    val detail = boardAlbum()
    val flac = BridgeAudioFormat(codec = "FLAC", sampleRateHz = 44_100, bitsPerSample = 16, bitrateKbps = null, channels = 2)
    val edition =
        BridgeFactLine(
            BridgeTermLabel.Localized("core.audio.list_separator"),
            listOf(
                BridgeFactTerm.Labels(listOf(BridgeEditionLabel("Harbor Records", listOf("HR-1042")))),
                BridgeFactTerm.Worded(BridgeTermLabel.Localized("core.pressing.country.us")),
            ),
        )
    return BridgeReleaseDetails(
        albumId = detail.album.id,
        title = detail.album.title,
        artistLine = creditLineNamed("Mara Quill"),
        cover = null,
        head =
            BridgeReleaseHead(
                year = 1992,
                edition = edition,
                phoneEdition = edition,
                copy =
                    BridgeCopyLine(
                        medium = line("core.audio.list_separator", "CD"),
                        length = BridgeDurationUnits.MinutesOnly(52u),
                    ),
                audio =
                    BridgeSourceAudioSummary.Uniform(BridgeSourceAudioDescriptor(BridgeSourceAudioLayout.FILE, flac)),
                catalogs =
                    listOf(
                        BridgeReleaseRecord(BridgeCatalog.MUSIC_BRAINZ, Uri.parse("https://example.com/musicbrainz")),
                        BridgeReleaseRecord(BridgeCatalog.DISCOGS, Uri.parse("https://example.com/discogs")),
                    ),
                discogsPage = Uri.parse("https://example.com/discogs"),
            ),
        creditSections = emptyList(),
    )
}

/** The same Details with the credits the board lists. */
internal fun creditedDetails(): BridgeReleaseDetails =
    releaseDetails().let { details ->
        details.copy(
            creditSections =
                listOf(
                    BridgeCreditsSection.Musicians(
                        listOf(
                            credit("Piano", "Juno Vale"),
                            credit("Double bass", "Tomas Reye", run(1), run(3), run(4), run(7), run(9)),
                            credit("Drums", "Oren Lusk", run(1), run(3), run(7)),
                            credit("Strings", "Northlight String Quartet", run(4), run(9), run(10)),
                        ),
                    ),
                    BridgeCreditsSection.Works(
                        BridgeWorksHeading.WORKS,
                        listOf(
                            work("Low Tide Suite", "Ada Lindqvist"),
                            work("I. Ebb", "", 1u, run(4)),
                            work("II. Slack Water", "", 1u, run(5)),
                            work("III. Flood", "", 1u, run(6)),
                            work("Harbor Waltz", "Ada Lindqvist", 0u, run(9)),
                            work("Slow Morning", "Juno Vale and Leo Brandt", 0u, run(10)),
                        ),
                    ),
                    BridgeCreditsSection.Production(
                        listOf(
                            credit("Producer", "Ines Varga"),
                            credit("Engineer", "Pell Marsh"),
                            credit("Mixer", "Pell Marsh", run(1, 6)),
                            credit("Arranger", "Ada Lindqvist", run(2), run(5)),
                            credit("Mastering", "Leo Brandt"),
                        ),
                    ),
                    BridgeCreditsSection.Other(
                        listOf(
                            credit("Liner notes", "Ines Hart"),
                            credit("Photography", "Mara Quill"),
                            credit("Design", "Ada Morrow"),
                        ),
                    ),
                ),
        )
    }
