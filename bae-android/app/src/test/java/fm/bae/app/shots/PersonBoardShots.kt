package fm.bae.app.shots

import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.creditLineNamed
import fm.bae.app.data.LiveValue
import fm.bae.app.data.PersonRow
import fm.bae.app.playback.NowPlaying
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.components.AndroidDetailScreen
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.BarPicture
import fm.bae.app.ui.components.BarSubject
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.library.ArtistOptionsMenu
import fm.bae.app.ui.library.MergeCandidateRows
import fm.bae.app.ui.library.PersonMergePage
import fm.bae.app.ui.library.PersonOpens
import fm.bae.app.ui.library.PersonPageContent
import fm.bae.app.ui.library.PersonSectionShown
import fm.bae.app.ui.library.openLinkParts
import fm.bae.app.ui.library.personMergeParts
import org.junit.Test
import uniffi.bae_bridge_people.BridgeArtistSearchResult
import uniffi.bae_bridge_people.BridgeKeptName
import uniffi.bae_bridge_people.BridgeMergeCandidate
import uniffi.bae_bridge_people.BridgeMergePerson
import uniffi.bae_bridge_people.BridgeMergePreview
import uniffi.bae_bridge_people.BridgeMergeSection
import uniffi.bae_bridge_people.BridgeMergedPage
import uniffi.bae_bridge_people.BridgePersonBio
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgePersonMember
import uniffi.bae_bridge_people.BridgePersonRoleKey
import uniffi.bae_bridge_people.BridgePersonSection
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_people.BridgePersonShownText
import uniffi.bae_bridge_people.BridgePersonSource
import uniffi.bae_bridge_people.BridgePersonWork
import uniffi.bae_bridge_people.BridgeWebLink
import uniffi.bae_bridge_playback.BridgeNowPlayingDisplay
import uniffi.bae_bridge_playback.BridgeTrackSpan
import uniffi.bae_bridge_shared.BridgeAlbumAppearance
import uniffi.bae_bridge_shared.BridgeCreditRole
import uniffi.bae_bridge_shared.BridgeDurationClock
import uniffi.bae_bridge_shared.BridgeExistingPerson
import uniffi.bae_bridge_shared.BridgeLinkSite
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.BridgeOtherName
import uniffi.bae_bridge_shared.BridgeTermLabel
import uniffi.bae_bridge_shared.BridgeTrackDisplay
import uniffi.bae_bridge_shared.BridgeTrackRating

/** The shots of a person's page, drawn as its boards draw it. */
class PersonBoardShots : BaeBoardShot() {
    /**
     * The page under the bar the boards draw: [back] names the list it opened from and [scrolled] points of the page
     * are gone, so the bar shows the person's picture and name as far as that much of the header is gone.
     */
    @Composable
    private fun Page(
        person: PersonFixture,
        back: Int = R.string.back_to_artists,
        scrolled: Int = 0,
    ) {
        Covers {
            val offset = with(LocalDensity.current) { scrolled.dp.roundToPx() }
            val state = rememberLazyListState(initialFirstVisibleItemIndex = 0, initialFirstVisibleItemScrollOffset = offset)
            AndroidDetailScreen(
                onBack = {},
                backLabel = stringResource(back),
                nowPlayingBar = { Bar(playingGlassWeather) },
                barSubject = rememberUpdatedState(BarSubject(person.head.name, BarPicture.Round(person.head.picture))),
                listState = state,
                actions = { ArtistOptionsMenu(onEdit = {}, onMerge = {}) },
            ) {
                PersonPageContent(
                    head = person.head,
                    text = person.text,
                    sections = person.sections,
                    state = state,
                    opens = PersonOpens(onAlbum = {}, onWork = {}, onPerson = {}),
                    onSeeAll = {},
                    onOpenLink = {},
                )
            }
        }
    }

    /** A person with albums, works and a role, and every site's mark among their links. */
    @Test
    fun androidLibraryPerson() = shot("android.library.person") { ScreenScene { Page(junoVale) } }

    /** A person with long sections: five rows, and See all in the heading. */
    @Test
    fun androidLibraryPersonLong() = shot("android.library.person.long") { ScreenScene { Page(maraQuill) } }

    /** The page scrolled until half of the header is gone, the bar's picture and name half shown. */
    @Test
    fun androidLibraryPersonScrolledHalf() =
        shot("android.library.person.scrolled-half") {
            ScreenScene { Page(junoVale, scrolled = 118) }
        }

    /** The page scrolled until the header is gone, the bar's picture and name fully shown. */
    @Test
    fun androidLibraryPersonScrolled() =
        shot("android.library.person.scrolled") {
            ScreenScene { Page(junoVale, scrolled = 236) }
        }

    /** The page scrolled to the Works section, whose heading stays under the bar. */
    @Test
    fun androidLibraryPersonScrolledPinned() =
        shot("android.library.person.scrolled-pinned") { ScreenScene { Page(junoVale, scrolled = 600) } }

    /** A composer's page: the Works section with its parts indented, then the other roles. */
    @Test
    fun androidLibraryPersonComposer() =
        shot("android.library.person.composer") {
            ScreenScene { Page(adaLindqvist, back = R.string.back_to_composers) }
        }

    /** The question a link to another site asks before it opens. */
    @Test
    fun androidLibraryPersonLinkAsk() =
        shot("android.library.person.link-ask") {
            InPlaceDialogScene(behind = { Page(junoVale) }) {
                openLinkParts(url = "https://junovale.example/", onOpen = {}, onDismiss = {})
            }
        }

    /** A band's page: its members first, each with what they play, then its albums and role. */
    @Test
    fun androidLibraryPersonBand() = shot("android.library.person.band") { ScreenScene { Page(northlight) } }

    /** The merge screen with "Mara" typed: the people it finds, each with the sections its page has. */
    @Test
    fun androidLibraryPersonMerge() =
        shot("android.library.person.merge") {
            Covers {
                KeyboardScene {
                    PersonMergePage(personName = "Mara Quill", text = "Mara", onTextChange = {}, onBack = {}) {
                        val found =
                            listOf(
                                mergeCandidate("Mara Quil", listOf(roleGuitar, roleProducer), withPicture = false),
                                mergeCandidate("Mara Quill Quartet", listOf(BridgePersonSectionKind.Albums)),
                            )
                        MergeCandidateRows(found.size, { found.getOrNull(it) }, rememberLazyListState(), onPick = {})
                    }
                }
            }
        }

    /** The merge dialog over the page: the two people, the page they become, and which name the page keeps. */
    @Test
    fun androidLibraryPersonMergeConfirm() =
        shot("android.library.person.merge-confirm") {
            Covers {
                InPlaceDialogScene(behind = { Page(maraQuill) }) {
                    personMergeParts(
                        personName = "Mara Quill",
                        otherName = "Mara Quil",
                        read = { LiveValue.Current(mergePreview()) },
                        onRetry = {},
                        kept = BridgeKeptName.THIS,
                        onKeep = {},
                        onMerge = {},
                        onDismiss = {},
                    )
                }
            }
        }

    /** The page after the merge: the merged person, with the sections of both. */
    @Test
    fun androidLibraryPersonMerged() = shot("android.library.person.merged") { ScreenScene { Page(maraMerged) } }

    /** The page when bae cannot read the person: the centred notice with its details and Retry. */
    @Test
    fun androidLibraryPersonFailed() =
        shot("android.library.person.failed") {
            ScreenScene {
                AndroidDetailScreen(
                    onBack = {},
                    backLabel = stringResource(R.string.back_to_artists),
                    nowPlayingBar = { Bar(playingGlassWeather) },
                    barSubject = rememberUpdatedState(null),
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
                        BridgeListedTrack(
                            trackId = "glass-weather",
                            display =
                                BridgeTrackDisplay(
                                    title = "Glass Weather",
                                    artistLine = creditLineNamed("Juno Vale"),
                                    albumId = "glass-weather",
                                    releaseId = "glass-weather-release",
                                    albumTitle = "Glass Weather",
                                    coverImage = PreviewData.imageRef("Glass Weather"),
                                ),
                            durationClock = BridgeDurationClock(negative = false, hours = null, minutes = 0u, seconds = 0u),
                            durationMs = 0uL,
                            rating = BridgeTrackRating.Hidden,
                        ),
                    ),
                sidePausePrompt = null,
            ),
    )

/** What a person's page draws: its header, the text of its language and its sections. */
private class PersonFixture(
    val head: BridgePersonHead,
    val text: BridgePersonShownText,
    val sections: List<PersonSectionShown>,
)

private val allSites =
    listOf(
        BridgeLinkSite.WIKIPEDIA,
        BridgeLinkSite.WEBSITE,
        BridgeLinkSite.BANDCAMP,
        BridgeLinkSite.DISCOGS,
        BridgeLinkSite.MUSIC_BRAINZ,
        BridgeLinkSite.YOU_TUBE,
        BridgeLinkSite.INSTAGRAM,
        BridgeLinkSite.SOUND_CLOUD,
        BridgeLinkSite.ALL_MUSIC,
        BridgeLinkSite.WIKIDATA,
        BridgeLinkSite.FACEBOOK,
    )

private fun links(count: Int): List<BridgeWebLink> =
    allSites.take(count).mapIndexed { index, site ->
        BridgeWebLink(url = "https://example.test/$index", site = site, opensAtOnce = site != BridgeLinkSite.WEBSITE)
    }

private fun head(
    name: String,
    otherNames: List<String>? = null,
): BridgePersonHead =
    BridgePersonHead(
        personId = name,
        name = name,
        picture = PreviewData.imageRef(name),
        alsoKnownAs = otherNames?.map { BridgeOtherName(key = it.lowercase(), name = it) },
        linked = emptyList(),
        unlinked = listOf(BridgeLookupCatalog.MUSIC_BRAINZ, BridgeLookupCatalog.DISCOGS),
    )

private fun text(
    bio: String,
    linkCount: Int,
): BridgePersonShownText =
    BridgePersonShownText(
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
            BridgePersonWork(
                id = index.toLong(),
                work =
                    PreviewData
                        .workSummary(workId = "$title-$index", title = title)
                        .copy(composerNames = composer, representativeCover = PreviewData.imageRef(cover)),
                part = part,
                pageWorkId = "$title-$index",
            ),
        )
    }

private fun section(
    kind: BridgePersonSectionKind,
    title: String,
    rows: List<PersonRow?>,
    count: Int = rows.size,
) = PersonSectionShown(
    section =
        BridgePersonSection(
            kind = kind,
            count = count.toULong(),
            shown = minOf(rows.size, SHOWN_ROWS).toULong(),
            showsSeeAll = count > SHOWN_ROWS,
        ),
    title = title,
    failure = null,
    rowAt = { rows.getOrNull(it) },
)

/** How many rows a section lists on the page before See all. */
private const val SHOWN_ROWS = 5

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

private val roleGuitar =
    BridgePersonSectionKind.Role(
        heading = BridgeCreditRole(BridgeTermLabel.Verbatim("Guitar"), emptyList()),
        role = BridgePersonRoleKey(role = "guitar", roleWords = null),
    )

private val roleProducer =
    BridgePersonSectionKind.Role(
        heading = BridgeCreditRole(BridgeTermLabel.Verbatim("Producer"), emptyList()),
        role = BridgePersonRoleKey(role = "producer", roleWords = null),
    )

private fun mergeCandidate(
    name: String,
    sections: List<BridgePersonSectionKind>,
    withPicture: Boolean = true,
) = BridgeMergeCandidate(
    found =
        BridgeArtistSearchResult(
            artist =
                BridgeExistingPerson(
                    personId = name,
                    name = name,
                    sortName = null,
                    musicbrainzArtistId = null,
                    discogsArtistId = null,
                ),
            image = if (withPicture) PreviewData.imageRef(name) else null,
            matchedOtherName = null,
            says = null,
        ),
    sections = sections,
)

private fun mergePreview() =
    BridgeMergePreview(
        first =
            BridgeMergePerson(
                head("Mara Quill"),
                listOf(
                    BridgeMergeSection(BridgePersonSectionKind.Albums, 24UL),
                    BridgeMergeSection(BridgePersonSectionKind.Works, 31UL),
                    BridgeMergeSection(roleGuitar, 14UL),
                ),
            ),
        second =
            BridgeMergePerson(
                head("Mara Quil").copy(picture = null),
                listOf(BridgeMergeSection(roleGuitar, 1UL), BridgeMergeSection(roleProducer, 1UL)),
            ),
        merged =
            BridgeMergedPage(
                picture = PreviewData.imageRef("Mara Quill"),
                sections =
                    listOf(
                        BridgeMergeSection(BridgePersonSectionKind.Albums, 24UL),
                        BridgeMergeSection(BridgePersonSectionKind.Works, 31UL),
                        BridgeMergeSection(roleGuitar, 15UL),
                        BridgeMergeSection(roleProducer, 1UL),
                    ),
            ),
    )

/** Mara Quill after the merge: the sections of both people. */
private val maraMerged =
    PersonFixture(
        head = head("Mara Quill"),
        text = maraQuill.text,
        sections =
            maraQuill.sections +
                listOf(
                    section(
                        roleGuitar,
                        "Guitar",
                        albums(listOf("Harbor Bells" to 1988), line = "Ines Varga Trio") +
                            albums(listOf("Copper Sky" to 1972), line = "Odile Fen") +
                            albums(listOf("Glass Harbor" to 1959), line = "Ines Varga Trio"),
                        count = 15,
                    ),
                    section(roleProducer, "Producer", albums(listOf("Harbor Bells" to 1988), line = "Ines Varga Trio")),
                ),
    )

private fun member(
    name: String,
    plays: String,
    withPicture: Boolean,
) = PersonRow.Member(
    BridgePersonMember(
        personId = name,
        name = name,
        picture = if (withPicture) PreviewData.imageRef(name) else null,
        instruments = listOf(plays),
    ),
)

private val northlight =
    PersonFixture(
        head = head("Northlight String Quartet"),
        text =
            text(
                "Northlight String Quartet is a string quartet that plays new music and records with singers. " +
                    "Its members met as students and have kept the same line-up since their first concert.",
                linkCount = 3,
            ),
        sections =
            listOf(
                section(
                    BridgePersonSectionKind.Members,
                    "Members",
                    listOf(
                        member("Mara Quill", "First violin", withPicture = true),
                        member("Elin Sand", "Second violin", withPicture = false),
                        member("Petter Holm", "Viola", withPicture = false),
                        member("Saga Lind", "Cello", withPicture = false),
                    ),
                ),
                section(BridgePersonSectionKind.Albums, "Albums", albums(listOf("Bowed Light" to 2001))),
                section(roleGuitar, "Strings", albums(listOf("Glass Weather" to 2003), line = "Juno Vale")),
            ),
    )
