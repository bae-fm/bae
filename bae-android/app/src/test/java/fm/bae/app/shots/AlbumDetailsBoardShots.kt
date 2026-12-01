package fm.bae.app.shots

import android.net.Uri
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.ui.albumdetail.AndroidReleaseDetails
import fm.bae.app.ui.albumdetail.AndroidTrackCredits
import fm.bae.app.ui.albumdetail.DetailsOpens
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.library.AndroidDetailScreen
import org.junit.Test
import uniffi.bae_bridge.BridgeAudioFormat
import uniffi.bae_bridge.BridgeCatalog
import uniffi.bae_bridge.BridgeCreditRole
import uniffi.bae_bridge.BridgeDetailsCredit
import uniffi.bae_bridge.BridgeDetailsWork
import uniffi.bae_bridge.BridgeFileKind
import uniffi.bae_bridge.BridgeNameLink
import uniffi.bae_bridge.BridgePersonLink
import uniffi.bae_bridge.BridgeReleaseDetails
import uniffi.bae_bridge.BridgeReleaseRecord
import uniffi.bae_bridge.BridgeSourceAudioDescriptor
import uniffi.bae_bridge.BridgeSourceAudioLayout
import uniffi.bae_bridge.BridgeSourceAudioSummary
import uniffi.bae_bridge.BridgeTermLabel
import uniffi.bae_bridge.BridgeTrackCredits
import uniffi.bae_bridge.BridgeTrackCreditsWork
import uniffi.bae_bridge.BridgeTrackRun

/** The shots of the Details page and of a track's Credits, which draw the rows core gives, as the boards do. */
class AlbumDetailsBoardShots : BaeBoardShot() {
    @Test
    fun androidAlbumCredits() = shot("android.album.credits", TALL_BOARD) { DetailsPage(creditedDetails()) }

    @Test
    fun androidAlbumCreditsNone() = shot("android.album.credits.none", TALL_BOARD) { DetailsPage(releaseDetails()) }

    @Test
    fun androidAlbumTrackCredits() =
        shot("android.album.track-credits", TALL_BOARD) {
            val detail = boardAlbum()
            val track = detail.shownRelease.tracks[3]
            val credits =
                BridgeTrackCredits(
                    trackId = track.id,
                    title = track.title,
                    works =
                        listOf(
                            BridgeTrackCreditsWork("work-ebb", "Low Tide Suite: I. Ebb", listOf(person("Ada Lindqvist"))),
                        ),
                    musicians =
                        listOf(
                            credit("Piano", "Juno Vale"),
                            credit("Double bass", "Tomas Reye"),
                            credit("Strings", "Northlight String Quartet"),
                        ),
                    production =
                        listOf(
                            credit("Producer", "Ines Varga"),
                            credit("Engineer", "Pell Marsh"),
                            credit("Mixer", "Pell Marsh"),
                            credit("Mastering", "Leo Brandt"),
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

private val opens = DetailsOpens(person = {}, work = {}, catalog = {})

private fun person(name: String) = BridgeNameLink(name, BridgePersonLink.Artist("art-$name"))

private fun run(
    first: Int,
    last: Int = first,
) = BridgeTrackRun(first.toString(), last.toString(), (last - first + 1).toUInt())

private fun credit(
    role: String,
    names: String,
    vararg tracks: BridgeTrackRun,
) = BridgeDetailsCredit(
    role = BridgeCreditRole(BridgeTermLabel.Verbatim(role), emptyList()),
    people = names.split(" and ").map(::person),
    tracks = tracks.toList(),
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
    composers = composers.split(" and ").filter { it.isNotEmpty() }.map(::person),
    tracks = tracks.toList(),
)

private fun file(
    name: String,
    kind: BridgeFileKind,
    bytes: ULong,
) = boardFile(name, kind).copy(fileSize = bytes)

/** Low Tide Hours' Details with its facts, catalogs and files, and no credits. */
private fun releaseDetails(): BridgeReleaseDetails {
    val release = boardAlbum().shownRelease
    val flac = BridgeAudioFormat(codec = "FLAC", sampleRateHz = 44_100, bitsPerSample = 16, bitrateKbps = null, channels = 2)
    return BridgeReleaseDetails(
        id = release.id,
        albumId = release.albumId,
        distinctYear = null,
        labels = release.labels,
        facts = release.facts,
        areaTerms = release.areaTerms,
        mediaTerms = release.mediaTerms,
        pressingDetails = emptyList(),
        totalDuration = release.totalDuration,
        sourceAudio = BridgeSourceAudioSummary.Uniform(BridgeSourceAudioDescriptor(BridgeSourceAudioLayout.FILE, flac)),
        records =
            listOf(
                BridgeReleaseRecord(BridgeCatalog.DISCOGS, Uri.parse("https://example.com/discogs")),
                BridgeReleaseRecord(BridgeCatalog.MUSIC_BRAINZ, Uri.parse("https://example.com/musicbrainz")),
            ),
        otherFiles =
            listOf(
                file("Low Tide Hours.log", BridgeFileKind.RipLog, 4_000uL),
                file("Low Tide Hours.cue", BridgeFileKind.CueSheet, 2_000uL),
                file("booklet.pdf", BridgeFileKind.Pdf, 3_400_000uL),
            ),
        musicians = emptyList(),
        works = emptyList(),
        production = emptyList(),
        other = emptyList(),
    )
}

/** The same Details with the credits the board lists. */
private fun creditedDetails(): BridgeReleaseDetails =
    releaseDetails().copy(
        musicians =
            listOf(
                credit("Piano", "Juno Vale"),
                credit("Double bass", "Tomas Reye", run(1), run(3), run(4), run(7), run(9)),
                credit("Drums", "Oren Lusk", run(1), run(3), run(7)),
                credit("Strings", "Northlight String Quartet", run(4), run(9), run(10)),
            ),
        works =
            listOf(
                work("Low Tide Suite", "Ada Lindqvist"),
                work("I. Ebb", "", 1u, run(4)),
                work("II. Slack Water", "", 1u, run(5)),
                work("III. Flood", "", 1u, run(6)),
                work("Harbor Waltz", "Ada Lindqvist", 0u, run(9)),
                work("Slow Morning", "Juno Vale and Leo Brandt", 0u, run(10)),
            ),
        production =
            listOf(
                credit("Producer", "Ines Varga"),
                credit("Engineer", "Pell Marsh"),
                credit("Mixer", "Pell Marsh", run(1, 6)),
                credit("Arranger", "Ada Lindqvist", run(2), run(5)),
                credit("Mastering", "Leo Brandt"),
            ),
        other =
            listOf(
                credit("Liner notes", "Ines Hart"),
                credit("Photography", "Mara Quill"),
                credit("Design", "Ada Morrow"),
            ),
    )

@Composable
private fun DetailsPage(details: BridgeReleaseDetails) {
    val album = boardAlbum().album
    ScreenScene {
        Covers {
            AndroidDetailScreen(
                onBack = {},
                backLabel = stringResource(R.string.back_to_album, album.title),
                nowPlayingBar = { Bar(playingLowTideHours) },
            ) {
                Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
                    AndroidReleaseDetails(
                        album,
                        details,
                        opens,
                        catalogName = { if (it == BridgeCatalog.DISCOGS) "Discogs" else "MusicBrainz" },
                        audioChannelsKey = { "core.audio.channels.stereo" },
                    )
                }
            }
        }
    }
}
