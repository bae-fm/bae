package fm.bae.app.shots

import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.creditLineNamed
import fm.bae.app.data.PersonRow
import fm.bae.app.playback.NowPlaying
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.library.AndroidDetailScreen
import fm.bae.app.ui.library.PersonBarTitle
import fm.bae.app.ui.library.PersonPageContent
import fm.bae.app.ui.library.PersonSectionShown
import fm.bae.app.ui.library.openLinkParts
import org.junit.Test
import uniffi.bae_bridge.BridgeAlbumAppearance
import uniffi.bae_bridge.BridgeArtistCreditName
import uniffi.bae_bridge.BridgeComposerDetailItem
import uniffi.bae_bridge.BridgeComposerDetailRow
import uniffi.bae_bridge.BridgeCreditName
import uniffi.bae_bridge.BridgeLinkSite
import uniffi.bae_bridge.BridgeNowPlayingDisplay
import uniffi.bae_bridge.BridgePersonBio
import uniffi.bae_bridge.BridgePersonHead
import uniffi.bae_bridge.BridgePersonSectionKind
import uniffi.bae_bridge.BridgePersonSource
import uniffi.bae_bridge.BridgePersonText
import uniffi.bae_bridge.BridgeTrackDisplay
import uniffi.bae_bridge.BridgeTrackSpan
import uniffi.bae_bridge.BridgeWebLink

/** The shots of a person's page, drawn as its boards draw it. */
class PersonBoardShots : BaeBoardShot() {
    /**
     * The page under the bar the boards draw: [back] names the list it opened from, [scrolled] points of the page are
     * gone, and the bar shows the person's picture and name at [strength] when the page is scrolled.
     */
    @Composable
    private fun Page(
        person: PersonFixture,
        back: String = "Artists",
        scrolled: Int = 0,
        strength: Float = 0f,
    ) {
        Covers {
            val offset = with(LocalDensity.current) { scrolled.dp.roundToPx() }
            val state = rememberLazyListState(initialFirstVisibleItemIndex = 0, initialFirstVisibleItemScrollOffset = offset)
            val shown = remember { mutableFloatStateOf(strength) }
            AndroidDetailScreen(
                onBack = {},
                backLabel = "Back to $back",
                nowPlayingBar = { Bar(playingGlassWeather) },
                titleContent = if (scrolled > 0) ({ PersonBarTitle(person.head, shown) }) else null,
                tinted = scrolled > 0,
            ) {
                PersonPageContent(
                    head = person.head,
                    text = person.text,
                    sections = person.sections,
                    state = state,
                    onSelectAlbum = {},
                    onSelectWork = {},
                    onSeeAll = {},
                    onOpenLink = {},
                )
            }
        }
    }

    /** A person with albums, works and a role, and every site's mark among their links. */
    @Test
    fun androidLibraryPerson() = shot("android.library.person", PERSON_BOARD) { ScreenScene { Page(junoVale) } }

    /** A person with long sections: five rows, and See all in the heading. */
    @Test
    fun androidLibraryPersonLong() = shot("android.library.person.long", 1500.dp) { ScreenScene { Page(maraQuill) } }

    /** The page scrolled until half of the header is gone, the bar's picture and name half shown. */
    @Test
    fun androidLibraryPersonScrolledHalf() =
        shot("android.library.person.scrolled-half", SCROLLED_BOARD) { ScreenScene { Page(junoVale, scrolled = 118, strength = 0.5f) } }

    /** The page scrolled until the header is gone, the bar's picture and name fully shown. */
    @Test
    fun androidLibraryPersonScrolled() =
        shot("android.library.person.scrolled", SCROLLED_BOARD) { ScreenScene { Page(junoVale, scrolled = 236, strength = 1f) } }

    /** The page scrolled to the Works section, whose heading stays under the bar. */
    @Test
    fun androidLibraryPersonScrolledPinned() =
        shot("android.library.person.scrolled-pinned", SCROLLED_BOARD) { ScreenScene { Page(junoVale, scrolled = 600, strength = 1f) } }

    /** A composer's page: the Works section with its parts indented, then the other roles. */
    @Test
    fun androidLibraryPersonComposer() =
        shot("android.library.person.composer", PERSON_BOARD) {
            ScreenScene { Page(adaLindqvist, back = "Composers") }
        }

    /** The question a link to another site asks before it opens. */
    @Test
    fun androidLibraryPersonLinkAsk() =
        shot("android.library.person.link-ask", DIALOG_BOARD) {
            InPlaceDialogScene(behind = { Page(junoVale) }) {
                openLinkParts(url = "https://junovale.example/", onOpen = {}, onDismiss = {})
            }
        }

    /** The page when bae cannot read the person: the centred notice with its details and Retry. */
    @Test
    fun androidLibraryPersonFailed() =
        shot("android.library.person.failed", DIALOG_BOARD) {
            ScreenScene {
                AndroidDetailScreen(
                    onBack = {},
                    backLabel = "Back to Artists",
                    nowPlayingBar = { Bar(playingGlassWeather) },
                ) {
                    val error = DisplayError("Could not load this person", "SqliteFailure(DatabaseBusy)")
                    AndroidNotice(
                        title = stringResource(R.string.person_load_failed),
                        advice = null,
                        error = error,
                        look = NoticeLook.CENTERED,
                        action = error.retryAction(onClick = {}),
                    )
                }
            }
        }
}

private val PERSON_BOARD = 1640.dp
private val SCROLLED_BOARD = 874.dp
private val DIALOG_BOARD = 916.dp

/** The track the boards play in the bar under a person's page, 1:12 into 4:41. */
private val playingGlassWeather =
    PlayerStaging(
        elapsedSeconds = 72,
        held = listOf(BridgeTrackSpan(0.0, 0.4)),
        durationSeconds = 281,
        track =
            NowPlaying(
                trackId = "glass-weather",
                display =
                    BridgeNowPlayingDisplay.Library(
                        BridgeTrackDisplay(
                            title = "Glass Weather",
                            artistLine = creditLineNamed("Juno Vale"),
                            albumId = "glass-weather",
                            releaseId = "glass-weather-release",
                            albumTitle = "Glass Weather",
                            coverImage = PreviewData.imageRef("Glass Weather"),
                        ),
                    ),
                sidePausePrompt = null,
            ),
    )

/** What a person's page draws: its header, the text of its language and its sections. */
private class PersonFixture(
    val head: BridgePersonHead,
    val text: BridgePersonText,
    val sections: List<PersonSectionShown>,
)

private val allSites =
    listOf(
        BridgeLinkSite.Wikipedia to "wikipedia.org",
        BridgeLinkSite.Other("junovale.example") to "junovale.example",
        BridgeLinkSite.Other("junovale.bandcamp.com") to "junovale.bandcamp.com",
        BridgeLinkSite.Discogs to "discogs.com",
        BridgeLinkSite.MusicBrainz to "musicbrainz.org",
        BridgeLinkSite.Other("youtube.com") to "youtube.com",
        BridgeLinkSite.Other("instagram.com") to "instagram.com",
        BridgeLinkSite.Other("soundcloud.com") to "soundcloud.com",
        BridgeLinkSite.Other("allmusic.com") to "allmusic.com",
        BridgeLinkSite.Wikidata to "wikidata.org",
        BridgeLinkSite.Other("facebook.com") to "facebook.com",
    )

private fun links(count: Int): List<BridgeWebLink> =
    allSites.take(count).map { (site, host) ->
        BridgeWebLink(url = "https://$host/", site = site, opensAtOnce = site !is BridgeLinkSite.Other)
    }

private fun head(
    name: String,
    otherNames: List<String> = emptyList(),
): BridgePersonHead =
    BridgePersonHead(
        artistId = name,
        name = name,
        picture = PreviewData.imageRef(name),
        otherNames = otherNames.map { BridgeArtistCreditName(artistId = name, credit = BridgeCreditName(key = it, name = it)) },
        linked = emptyList(),
    )

private fun text(
    bio: String,
    linkCount: Int,
): BridgePersonText =
    BridgePersonText(
        language = "en",
        bio = BridgePersonBio(text = bio, source = BridgePersonSource.WIKIPEDIA),
        links = links(linkCount),
    )

private fun albums(
    titles: List<Pair<String, Int>>,
    line: String? = null,
): List<PersonRow?> =
    titles.mapIndexed { index, (title, year) ->
        val album = PreviewData.album(id = "$title-$index", title = title, year = year, cover = null)
        PersonRow.Album(BridgeAlbumAppearance(album, false, line?.let(::creditLineNamed)))
    }

private fun works(
    titles: List<Pair<String, Boolean>>,
    composer: String,
    cover: String,
): List<PersonRow?> =
    titles.mapIndexed { index, (title, part) ->
        PersonRow.Work(
            BridgeComposerDetailRow(
                id = index.toLong(),
                heading = null,
                item =
                    BridgeComposerDetailItem.Work(
                        work =
                            PreviewData
                                .workSummary(
                                    workId = "$title-$index",
                                    title = title,
                                ).copy(composerNames = composer, representativeCover = PreviewData.imageRef(cover)),
                        part = part,
                    ),
            ),
        )
    }

private fun section(
    kind: BridgePersonSectionKind,
    title: String,
    rows: List<PersonRow?>,
    count: Int = rows.size,
) = PersonSectionShown(kind, title, count) { rows.getOrNull(it) }

private val roleAlbums = BridgePersonSectionKind.Albums

private val junoVale =
    PersonFixture(
        head = head("Juno Vale"),
        text =
            text(
                "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano. She made her first record in a borrowed church hall and has worked with the same producer since.",
                linkCount = 11,
            ),
        sections =
            listOf(
                section(
                    BridgePersonSectionKind.Albums,
                    "Albums",
                    albums(
                        listOf(
                            "Winter Kitchen" to 1998,
                            "Glass Weather" to 2003,
                            "Midnight Circuit" to 2009,
                        ),
                    ),
                ),
                section(
                    BridgePersonSectionKind.Works,
                    "Works",
                    works(listOf("Glass Weather" to false, "Weather Song" to false), "Juno Vale", "Glass Weather"),
                ),
                section(roleAlbums, "Piano", albums(listOf("Low Tide Hours" to 1992), line = "Mara Quill")),
            ),
    )

private val maraQuill =
    PersonFixture(
        head = head("Mara Quill"),
        text =
            text(
                "Mara Quill is a singer, guitarist and songwriter who has made records for more than forty years, alone, with her quartet and with the Northlight String Quartet.",
                linkCount = 5,
            ),
        sections =
            listOf(
                section(
                    BridgePersonSectionKind.Albums,
                    "Albums",
                    albums(
                        listOf(
                            "Driftwood" to 1972,
                            "Northbound" to 1974,
                            "Field Recordings" to 1979,
                            "Tide Table" to 1983,
                            "Slow Harbor" to 1986,
                        ),
                    ),
                    count = 24,
                ),
                section(
                    BridgePersonSectionKind.Works,
                    "Works",
                    works(
                        listOf(
                            "Harbor Lights" to false,
                            "Night Ferry" to false,
                            "Field Song" to false,
                            "Northbound" to false,
                            "Tide Song" to false,
                        ),
                        "Mara Quill",
                        "Low Tide Hours",
                    ),
                    count = 31,
                ),
            ),
    )

private val adaLindqvist =
    PersonFixture(
        head = head("Ada Lindqvist"),
        text =
            text(
                "Ada Lindqvist is a composer and arranger who writes for chamber ensembles and records with the Northlight String Quartet.",
                linkCount = 3,
            ),
        sections =
            listOf(
                section(
                    BridgePersonSectionKind.Works,
                    "Works",
                    works(
                        listOf(
                            "Low Tide Suite" to false,
                            "I. Ebb" to true,
                            "II. Slack Water" to true,
                            "III. Flood" to true,
                            "Harbor Waltz" to false,
                        ),
                        "Ada Lindqvist",
                        "Blue Room Sessions",
                    ),
                    count = 6,
                ),
                section(roleAlbums, "Arranger", albums(listOf("Paper Lanterns" to 1971), line = "The Cold Assassins")),
                section(roleAlbums, "Orchestrator", albums(listOf("Late Arrivals" to 1974), line = "The Cold Assassins")),
            ),
    )
