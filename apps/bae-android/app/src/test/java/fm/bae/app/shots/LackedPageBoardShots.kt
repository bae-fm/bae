package fm.bae.app.shots

import android.net.Uri
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.creditLineNamed
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.components.AndroidDetailScreen
import fm.bae.app.ui.components.BarPicture
import fm.bae.app.ui.components.BarSubject
import fm.bae.app.ui.library.LackedAlbumContent
import fm.bae.app.ui.library.LackedWorkContent
import org.junit.Test
import uniffi.bae_bridge_albums.BridgeCreditsSection
import uniffi.bae_bridge_albums.BridgeKeptLackedAlbum
import uniffi.bae_bridge_albums.BridgeLackedAlbum
import uniffi.bae_bridge_albums.BridgeLackedAlbumContent
import uniffi.bae_bridge_albums.BridgeLackedTrack
import uniffi.bae_bridge_albums.BridgeLackedTrackGroup
import uniffi.bae_bridge_albums.BridgeWorksHeading
import uniffi.bae_bridge_people.BridgeKeptLackedWork
import uniffi.bae_bridge_people.BridgeLackedWork
import uniffi.bae_bridge_people.BridgeLackedWorkContent
import uniffi.bae_bridge_people.BridgeLackedWorkPart
import uniffi.bae_bridge_people.BridgeLackedWorkWriter
import uniffi.bae_bridge_shared.BridgeCatalog
import uniffi.bae_bridge_shared.BridgeCreditRole
import uniffi.bae_bridge_shared.BridgeLackedFailure
import uniffi.bae_bridge_shared.BridgePersonLink
import uniffi.bae_bridge_shared.BridgeReleaseRecord
import uniffi.bae_bridge_shared.BridgeTermLabel
import uniffi.bae_bridge_shared.BridgeWorkPage

/** The shots of the pages of an album and of a work that the library lacks, as their boards draw them. */
class LackedPageBoardShots : BaeBoardShot() {
    /** The bar and the now-playing bar of a lacked page, whose bar names its subject once the header scrolls away. */
    @Composable
    private fun Page(
        subject: BarSubject,
        content: @Composable (LazyListState) -> Unit,
    ) {
        Covers {
            ScreenScene {
                val state = rememberLazyListState()
                AndroidDetailScreen(
                    onBack = {},
                    backLabel = stringResource(R.string.back),
                    nowPlayingBar = { Bar(playingGlassWeather) },
                    barSubject = rememberUpdatedState(subject),
                    listState = state,
                ) { content(it) }
            }
        }
    }

    @Composable
    private fun Album(page: BridgeLackedAlbum) {
        Page(BarSubject(page.title, BarPicture.CatalogCover(page.coverUrl))) { state ->
            LackedAlbumContent(page, state, noDetailsOpens, onSelectAlbum = {})
        }
    }

    @Composable
    private fun Work(page: BridgeLackedWork) {
        Page(BarSubject(page.title, BarPicture.Cover(null))) { state ->
            LackedWorkContent(page, state, noDetailsOpens)
        }
    }

    @Test
    fun androidLibraryPersonLackedAlbum() =
        shot("android.library.person.lacked-album") {
            Album(
                lanternYear(
                    BridgeLackedAlbumContent.Kept(keptLanternYear),
                    listOf(musicBrainz, discogs),
                ),
            )
        }

    @Test
    fun androidLibraryPersonLackedAlbumFetching() =
        shot("android.library.person.lacked-album-fetching") {
            Album(lanternYear(BridgeLackedAlbumContent.Fetching("Odile Fen")))
        }

    @Test
    fun androidLibraryPersonLackedAlbumUnreachable() =
        shot("android.library.person.lacked-album-unreachable") {
            Album(
                lanternYear(
                    BridgeLackedAlbumContent.Unread("Odile Fen", "MusicBrainz", BridgeLackedFailure.UNREACHABLE),
                ),
            )
        }

    @Test
    fun androidLibraryPersonLackedWork() =
        shot("android.library.person.lacked-work") {
            Work(
                secondHarbor(
                    BridgeLackedWorkContent.Kept(
                        BridgeKeptLackedWork(
                            workType = "Suite",
                            writers =
                                listOf(
                                    writer("Odile Fen", "Composer", picture = true),
                                    writer("Tomas Brell", "Lyricist", picture = false),
                                ),
                            parts =
                                listOf("I. Outbound", "II. Breakwater").map {
                                    BridgeLackedWorkPart(BridgeWorkPage.Lacked(it), it, "Odile Fen")
                                },
                        ),
                    ),
                ),
            )
        }

    @Test
    fun androidLibraryPersonLackedWorkFetching() =
        shot("android.library.person.lacked-work-fetching") { Work(secondHarbor(BridgeLackedWorkContent.Fetching)) }

    @Test
    fun androidLibraryPersonLackedWorkUnreachable() =
        shot("android.library.person.lacked-work-unreachable") {
            Work(secondHarbor(BridgeLackedWorkContent.Unread(BridgeLackedFailure.UNREACHABLE)))
        }
}

private val musicBrainz =
    BridgeReleaseRecord(BridgeCatalog.MUSIC_BRAINZ, Uri.parse("https://example.com/musicbrainz"))

private val discogs = BridgeReleaseRecord(BridgeCatalog.DISCOGS, Uri.parse("https://example.com/discogs"))

private fun lanternYear(
    content: BridgeLackedAlbumContent,
    catalogs: List<BridgeReleaseRecord> = listOf(musicBrainz),
) = BridgeLackedAlbum(
    title = "Lantern Year",
    year = 1968,
    coverUrl = "https://example.test/Lantern Year",
    catalogs = catalogs,
    heldAlbumId = null,
    content = content,
)

private val keptLanternYear: BridgeKeptLackedAlbum
    get() =
        BridgeKeptLackedAlbum(
            artistLine = creditLineNamed("Odile Fen"),
            discogsPage = null,
            trackGroups =
                listOf(
                    BridgeLackedTrackGroup(
                        heading = null,
                        tracks =
                            listOf(
                                "Paper Weather" to 238,
                                "Second Harbor" to 281,
                                "Lantern Year" to 312,
                                "Salt Road" to 207,
                                "Low Fires" to 245,
                                "The Borrowed Van" to 172,
                                "Ferry Lights" to 273,
                                "Winter Radio" to 229,
                                "Slow Orchard" to 370,
                            ).mapIndexed { index, (title, seconds) ->
                                BridgeLackedTrack(
                                    position = (index + 1).toString(),
                                    title = title,
                                    artistLine = null,
                                    duration = PreviewData.durationClock(seconds.toULong() * 1_000uL),
                                )
                            },
                        secondColumnStart = null,
                    ),
                ),
            sections =
                listOf(
                    BridgeCreditsSection.Musicians(
                        listOf(
                            credit("Vocals and pedal steel", "Odile Fen"),
                            credit("Piano", "Juno Vale", run(2), run(7)),
                            credit("Double bass", "Tomas Reye"),
                        ),
                    ),
                    BridgeCreditsSection.Works(
                        BridgeWorksHeading.WORKS,
                        listOf(
                            work("Paper Weather", "Odile Fen", 0u, run(1)),
                            work("Second Harbor", "Odile Fen", 0u, run(2)),
                        ),
                    ),
                    BridgeCreditsSection.Production(
                        listOf(credit("Producer", "Ines Varga"), credit("Engineer", "Pell Marsh")),
                    ),
                ),
        )

private fun secondHarbor(content: BridgeLackedWorkContent) =
    BridgeLackedWork(
        title = "Second Harbor",
        musicbrainzUrl = musicBrainz.url,
        heldWorkId = null,
        content = content,
    )

private fun writer(
    name: String,
    role: String,
    picture: Boolean,
) = BridgeLackedWorkWriter(
    name = name,
    link = BridgePersonLink.Composer("composer-$name"),
    picture = if (picture) PreviewData.imageRef(name) else null,
    role = BridgeCreditRole(BridgeTermLabel.Verbatim(role), emptyList()),
)
