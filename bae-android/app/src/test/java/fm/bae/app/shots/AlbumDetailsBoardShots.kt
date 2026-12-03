package fm.bae.app.shots

import android.net.Uri
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.creditLineNamed
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumdetail.AndroidTrackCredits
import fm.bae.app.ui.components.AndroidSheetHeading
import org.junit.Test
import uniffi.bae_bridge.BridgeAudioFormat
import uniffi.bae_bridge.BridgeCatalog
import uniffi.bae_bridge.BridgeCopyLine
import uniffi.bae_bridge.BridgeCoveredTracks
import uniffi.bae_bridge.BridgeCreditRole
import uniffi.bae_bridge.BridgeCreditsSection
import uniffi.bae_bridge.BridgeDetailsCredit
import uniffi.bae_bridge.BridgeDetailsWork
import uniffi.bae_bridge.BridgeDurationUnits
import uniffi.bae_bridge.BridgeEditionLine
import uniffi.bae_bridge.BridgeFactLine
import uniffi.bae_bridge.BridgeFactTerm
import uniffi.bae_bridge.BridgeNameLink
import uniffi.bae_bridge.BridgePeopleLine
import uniffi.bae_bridge.BridgePersonLink
import uniffi.bae_bridge.BridgeReleaseDetails
import uniffi.bae_bridge.BridgeReleaseHead
import uniffi.bae_bridge.BridgeReleaseRecord
import uniffi.bae_bridge.BridgeSourceAudioDescriptor
import uniffi.bae_bridge.BridgeSourceAudioLayout
import uniffi.bae_bridge.BridgeSourceAudioSummary
import uniffi.bae_bridge.BridgeTermLabel
import uniffi.bae_bridge.BridgeTrackCredits
import uniffi.bae_bridge.BridgeTrackRun
import uniffi.bae_bridge.BridgeWorksHeading

/** The shots of the album page scrolled to its details and of a track's Credits, which draw what core gives, as the boards do. */
class AlbumDetailsBoardShots : BaeBoardShot() {
    @Test
    fun androidAlbumCredits() = shot("android.album.credits", DETAILS_BOARD) { AlbumPageAtDetails(boardAlbum(), creditedDetails()) }

    @Test
    fun androidAlbumCreditsNone() = shot("android.album.credits.none", DETAILS_BOARD) { AlbumPageAtDetails(boardAlbum(), releaseDetails()) }

    @Test
    fun androidAlbumTrackCredits() =
        shot("android.album.track-credits", TALL_BOARD) {
            val detail = boardAlbum()
            val track = detail.shownRelease.tracks[3]
            val credits =
                BridgeTrackCredits(
                    trackId = track.id,
                    title = track.title,
                    positionText = track.positionText,
                    sections =
                        listOf(
                            BridgeCreditsSection.Works(
                                BridgeWorksHeading.WORK,
                                listOf(work("Low Tide Suite: I. Ebb", "Ada Lindqvist")),
                            ),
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

/** The height of the credits boards, which draw the page scrolled to its details. */
private val DETAILS_BOARD = 1560.dp

private fun person(name: String) = BridgeNameLink(name, BridgePersonLink.Artist("art-$name"), null)

private fun run(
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

private fun work(
    title: String,
    composers: String,
    depth: UInt = 0u,
    vararg tracks: BridgeTrackRun,
) = BridgeDetailsWork(
    workId = "work-$title",
    title = title,
    depth = depth,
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
    return BridgeReleaseDetails(
        releaseId = detail.shownRelease.id,
        albumId = detail.album.id,
        title = detail.album.title,
        artistLine = creditLineNamed("Mara Quill"),
        cover = null,
        head =
            BridgeReleaseHead(
                year = 1992,
                edition =
                    BridgeEditionLine(
                        year = null,
                        label = line("core.label.list_separator", "Harbor Records"),
                        catalogNumber = line("core.label.list_separator", "HR-1042"),
                        country = line("core.audio.list_separator", "US"),
                    ),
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
            ),
        releaseSections = emptyList(),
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
