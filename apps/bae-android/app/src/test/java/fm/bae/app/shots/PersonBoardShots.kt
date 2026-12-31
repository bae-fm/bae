package fm.bae.app.shots

import android.net.Uri
import androidx.compose.foundation.layout.Box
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
import fm.bae.app.ui.components.AndroidMenuItemStyle
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.BarPicture
import fm.bae.app.ui.components.BarSubject
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.library.AndroidPersonPage
import fm.bae.app.ui.library.ArtistMenuItems
import fm.bae.app.ui.library.ArtistOptionsMenu
import fm.bae.app.ui.library.MergeCandidateRows
import fm.bae.app.ui.library.PersonMergePage
import fm.bae.app.ui.library.PersonOpens
import fm.bae.app.ui.library.PersonSectionShown
import fm.bae.app.ui.library.openLinkParts
import fm.bae.app.ui.library.personMergeParts
import org.junit.Test
import uniffi.bae_bridge_people.BridgeArtistSearchResult
import uniffi.bae_bridge_people.BridgeKeptName
import uniffi.bae_bridge_people.BridgeLackedItem
import uniffi.bae_bridge_people.BridgeListedSection
import uniffi.bae_bridge_people.BridgeListsNotice
import uniffi.bae_bridge_people.BridgeMergeCandidate
import uniffi.bae_bridge_people.BridgeMergePerson
import uniffi.bae_bridge_people.BridgeMergePreview
import uniffi.bae_bridge_people.BridgeMergeSection
import uniffi.bae_bridge_people.BridgeMergedPage
import uniffi.bae_bridge_people.BridgePersonBio
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgePersonMember
import uniffi.bae_bridge_people.BridgePersonRoleKey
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
     * The page under the bar the boards draw: [back] names the list it opened from. The list starts at its item
     * [firstItem], [scrolled] points into it: item 0 is the header, and item 1 the first section's heading.
     */
    @Composable
    private fun Page(
        person: PersonFixture,
        back: Int = R.string.back_to_artists,
        firstItem: Int = 0,
        scrolled: Float = 0f,
    ) {
        Covers {
            val offset = with(LocalDensity.current) { scrolled.dp.roundToPx() }
            val state = rememberLazyListState(firstItem, offset)
            AndroidDetailScreen(
                onBack = {},
                backLabel = stringResource(back),
                nowPlayingBar = { Bar(playingGlassWeather) },
                barSubject = rememberUpdatedState(BarSubject(person.head.name, BarPicture.Round(person.head.picture))),
                listState = state,
                actions = { ArtistOptionsMenu(onEdit = {}, onMerge = {}) },
            ) {
                AndroidPersonPage(
                    head = person.head,
                    bio = rememberUpdatedState(person.text.bio),
                    discogsPage = rememberUpdatedState(person.text.discogsPage),
                    links = rememberUpdatedState(person.text.links),
                    notice = rememberUpdatedState(person.notice),
                    sections = person.sections,
                    state = state,
                    opens = PersonOpens(onAlbum = {}, onWork = {}, onPerson = {}, onLackedAlbum = {}, onLackedWork = {}),
                    onSeeAll = {},
                    onOpenLink = {},
                    onOpenPictures = {},
                    discogsDataNotice = shotWording.discogsDataNotice,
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

    /** A person with albums and works that the library lacks: each section's after the library's, dimmed. */
    @Test
    fun androidLibraryPersonNotInLibrary() = shot("android.library.person.not-in-library") { ScreenScene { Page(odileFen) } }

    /** A page whose lists the catalogs have not answered in full: a spinner and its line above the sections. */
    @Test
    fun androidLibraryPersonListsFetching() = shot("android.library.person.lists-fetching") { ScreenScene { Page(odileFenFetching) } }

    /** A page whose lists bae could not ask a catalog for. */
    @Test
    fun androidLibraryPersonListsUnreachable() =
        shot("android.library.person.lists-unreachable") { ScreenScene { Page(odileFenUnreachable) } }

    /** A person with no record of any catalog. */
    @Test
    fun androidLibraryPersonNoRecord() = shot("android.library.person.no-record") { ScreenScene { Page(tomasBrell) } }

    /** Discogs' data notice under a section where Discogs named an album that the library lacks. */
    @Test
    fun androidLibraryPersonDiscogsNotice() = shot("android.library.person.discogs-notice") { ScreenScene { Page(odileFenDiscogs) } }

    /** The page scrolled until half of the header is gone, the bar's picture and name half shown. */
    @Test
    fun androidLibraryPersonScrolledHalf() =
        shot("android.library.person.scrolled-half") {
            ScreenScene { Page(junoVale, scrolled = 127f) }
        }

    /** The page scrolled as far, for a name too long for the bar: it shortens and keeps its line. */
    @Test
    fun androidLibraryPersonScrolledLongName() =
        shot("android.library.person.scrolled-long-name") {
            ScreenScene { Page(northlight, scrolled = 146f) }
        }

    /** The page's ⋮ menu open under the bar: Edit artist and Merge artist. */
    @Test
    fun androidLibraryPersonMenu() =
        shot("android.library.person.menu") {
            ScreenScene {
                Box {
                    Page(junoVale)
                    OpenMenu(top = PERSON_MENU_TOP, end = PERSON_MENU_END) {
                        AndroidMenuItemStyle { ArtistMenuItems(onEdit = {}, onMerge = {}, close = {}) }
                    }
                }
            }
        }

    /** The page scrolled until the header is gone, the bar's picture and name fully shown. */
    @Test
    fun androidLibraryPersonScrolled() =
        shot("android.library.person.scrolled") {
            ScreenScene { Page(junoVale, firstItem = 1) }
        }

    /** The page scrolled to the Works section, whose heading stays under the bar: 600 points of the page are gone. */
    @Test
    fun androidLibraryPersonScrolledPinned() =
        shot("android.library.person.scrolled-pinned") {
            ScreenScene { Page(junoValeSinging, firstItem = 1, scrolled = 348f) }
        }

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
                        MergeCandidateRows(found::size, { found.getOrNull(it) }, rememberLazyListState(), onPick = {})
                    }
                }
            }
        }

    /** The merge dialog over the page: the two people, the page they become, and which name the page keeps. */
    @Test
    fun androidLibraryPersonMergeConfirm() =
        shot("android.library.person.merge-confirm") {
            Covers {
                InPlaceDialogScene(behind = { Page(maraBeforeMerge) }) {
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
internal val playingGlassWeather =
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

/** What a person's page draws: its header, the text of its language, its sections and the line above them. */
private class PersonFixture(
    val head: BridgePersonHead,
    val text: BridgePersonShownText,
    val sections: List<PersonSectionShown>,
    val notice: BridgeListsNotice? = null,
)

private val PERSON_MENU_TOP = 112.dp
private val PERSON_MENU_END = 16.dp

/** Every site, in the order the page of Juno Vale lists them. */
private val allSites =
    arrayOf(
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

private fun links(sites: Array<out BridgeLinkSite>): List<BridgeWebLink> =
    sites.mapIndexed { index, site ->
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
    vararg sites: BridgeLinkSite,
    source: BridgePersonSource = BridgePersonSource.WIKIPEDIA,
    discogsPage: Uri? = null,
): BridgePersonShownText =
    BridgePersonShownText(
        bio = BridgePersonBio(text = bio, source = source),
        links = links(sites),
        discogsPage = discogsPage,
    )

private fun albums(
    titles: List<Pair<String, Int>>,
    line: String? = null,
): List<PersonRow?> =
    titles.mapIndexed { index, (title, year) ->
        val album = PreviewData.album(id = "$title-$index", title = title, year = year, cover = PreviewData.imageRef(title))
        PersonRow.Album(BridgeAlbumAppearance(album, false, line?.let(::creditLineNamed)))
    }

/** One work, or a part listed beneath its work, with the album whose cover the row draws. */
private class WorkFixture(
    val title: String,
    val cover: String,
    val part: Boolean = false,
)

private fun works(
    composer: String,
    vararg rows: WorkFixture,
): List<PersonRow?> =
    rows.mapIndexed { index, row ->
        PersonRow.Work(
            BridgePersonWork(
                id = index.toLong(),
                work =
                    PreviewData
                        .workSummary(workId = "${row.title}-$index", title = row.title)
                        .copy(composerNames = composer, representativeCover = PreviewData.imageRef(row.cover)),
                part = row.part,
                pageWorkId = "${row.title}-$index",
            ),
        )
    }

/** Albums that the library lacks, each with the cover that its catalog serves. */
private fun lackedAlbums(
    titles: List<Pair<String, Int>>,
    credit: String? = null,
): List<PersonRow?> =
    titles.map { (title, year) ->
        PersonRow.LackedAlbum(BridgeLackedItem(title, title, year.toUInt(), credit, "https://example.test/$title"))
    }

private fun lackedWorks(
    composer: String,
    vararg titles: String,
): List<PersonRow?> = titles.map { PersonRow.LackedWork(BridgeLackedItem(it, it, null, composer, null)) }

private fun section(
    kind: BridgePersonSectionKind,
    title: String,
    rows: List<PersonRow?>,
    count: Int = rows.size,
    discogsPage: Uri? = null,
    held: Int = count,
) = PersonSectionShown(
    section =
        BridgeListedSection(
            kind = kind,
            count = count.toULong(),
            held = held.toULong(),
            shown = rows.size.toULong(),
            most = rows.size.toULong(),
            showsSeeAll = count > rows.size,
            discogsPage = discogsPage,
        ),
    title = title,
    failure = null,
    rowAt = { rows.getOrNull(it) },
    positions = { rows.size },
    discogsPage = { discogsPage },
)

private val roleAlbums = BridgePersonSectionKind.Albums

private val junoVale =
    PersonFixture(
        head = head("Juno Vale"),
        text =
            text(
                "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano. She made her " +
                    "first record in a borrowed church hall and has worked with the same producer since. Her songs are " +
                    "recorded live in one room, with the singer and the piano close to the microphones, and she has " +
                    "toured the same small halls every autumn for ten years. Her second record sold out its first " +
                    "pressing in a week, and she still answers every letter she gets. She now writes for other singers as " +
                    "well, and teaches a short course on writing for voice each spring.",
                *allSites,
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
                    works("Juno Vale", WorkFixture("Glass Weather", "Glass Weather"), WorkFixture("Weather Song", "Glass Weather")),
                ),
                section(roleAlbums, "Piano", albums(listOf("Low Tide Hours" to 1992), line = "Mara Quill")),
            ),
    )

private val maraQuillText =
    text(
        "Mara Quill is a singer, guitarist and songwriter who has made records for more than forty years, " +
            "alone, with her quartet and with the Northlight String Quartet. She writes most of her songs on a " +
            "guitar she bought second-hand as a student, and records them in a few takes. Her live shows mix new " +
            "songs with old ones, and she is known for rewriting a verse on the night. She has produced records " +
            "for younger singers, and she keeps a small label that releases one album a year, always on vinyl " +
            "first.",
        BridgeLinkSite.WIKIPEDIA,
        BridgeLinkSite.WEBSITE,
        BridgeLinkSite.DISCOGS,
        BridgeLinkSite.MUSIC_BRAINZ,
        BridgeLinkSite.WIKIDATA,
    )

private val maraAlbums =
    listOf(
        "Driftwood" to 1972,
        "Northbound" to 1974,
        "Field Recordings" to 1979,
        "Tide Table" to 1983,
        "Slow Harbor" to 1986,
    )

private val maraWorks =
    arrayOf(
        WorkFixture("Harbor Lights", "Low Tide Hours"),
        WorkFixture("Night Ferry", "Low Tide Hours"),
        WorkFixture("Field Song", "Field Recordings"),
        WorkFixture("Northbound", "Northbound"),
        WorkFixture("Salt Road", "Driftwood"),
    )

private val maraQuill =
    PersonFixture(
        head = head("Mara Quill"),
        text = maraQuillText,
        sections =
            listOf(
                section(BridgePersonSectionKind.Albums, "Albums", albums(maraAlbums), count = 41, held = 24),
                section(
                    BridgePersonSectionKind.MemberOf,
                    "Member of",
                    listOf(
                        member("Mara Quill Quartet", "Guitar and voice", withPicture = true),
                        member("Northlight String Quartet", "First violin", withPicture = true),
                    ),
                ),
                section(BridgePersonSectionKind.Works, "Works", works("Mara Quill", *maraWorks), count = 58, held = 31),
            ),
    )

private val adaLindqvist =
    PersonFixture(
        head = head("Ada Lindqvist"),
        text =
            text(
                "Ada Lindqvist is a composer and arranger who writes for chamber ensembles and records with the " +
                    "Northlight String Quartet. Her scores are known for their long, slow lines and for leaving room for " +
                    "the players to breathe. She wrote her first quartet for a friend's wedding, and the piece has since " +
                    "been played in more than thirty countries. She also arranges folk songs for strings, and spends part " +
                    "of each year as a guest teacher at a small conservatory by the sea.",
                BridgeLinkSite.WIKIPEDIA,
                BridgeLinkSite.DISCOGS,
                BridgeLinkSite.MUSIC_BRAINZ,
                source = BridgePersonSource.DISCOGS,
                discogsPage = Uri.parse("https://example.test/discogs"),
            ),
        sections =
            listOf(
                section(
                    BridgePersonSectionKind.Works,
                    "Works",
                    works(
                        "Ada Lindqvist",
                        WorkFixture("Low Tide Suite", "Blue Room Sessions"),
                        WorkFixture("I. Ebb", "Blue Room Sessions", part = true),
                        WorkFixture("II. Slack Water", "Blue Room Sessions", part = true),
                        WorkFixture("III. Flood", "Blue Room Sessions", part = true),
                        WorkFixture("Harbor Waltz", "Glass Harbor"),
                        WorkFixture("Nocturne for Two Pianos", "Small Hours"),
                    ),
                    // The section counts works, and the rows also list the parts beneath them.
                    count = 3,
                ),
                section(roleAlbums, "Arranger", albums(listOf("Paper Lanterns" to 1971), line = "The Cold Assassins")),
                section(roleAlbums, "Orchestrator", albums(listOf("Late Arrivals" to 1974), line = "The Cold Assassins")),
            ),
    )

private val roleVocals =
    BridgePersonSectionKind.Role(
        heading = BridgeCreditRole(BridgeTermLabel.Verbatim("Vocals"), emptyList()),
        role = BridgePersonRoleKey(role = "vocals", roleWords = null),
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

/** The sections of Mara Quill as the boards draw them behind the merge dialog and after the merge. */
private fun maraSections(
    guitarCount: Int,
    guitarHeld: Int,
    vararg guitar: List<PersonRow?>,
) = listOf(
    section(BridgePersonSectionKind.Albums, "Albums", albums(maraAlbums.take(3)), count = 41, held = 24),
    section(BridgePersonSectionKind.Works, "Works", works("Mara Quill", *maraWorks.copyOfRange(0, 2)), count = 58, held = 31),
    section(roleGuitar, "Guitar", guitar.flatMap { it }, count = guitarCount, held = guitarHeld),
)

private val copperSky = albums(listOf("Copper Sky" to 1972), line = "Odile Fen")

private val glassHarbor = albums(listOf("Glass Harbor" to 1959), line = "Ines Varga Trio")

private val harborBells = albums(listOf("Harbor Bells" to 1988), line = "Ines Varga Trio")

/** Mara Quill before the merge, behind the dialog that asks about it. */
private val maraBeforeMerge =
    PersonFixture(
        head = head("Mara Quill"),
        text = maraQuillText,
        sections = maraSections(22, 14, copperSky, glassHarbor),
    )

/** Mara Quill after the merge: the sections of both people. */
private val maraMerged =
    PersonFixture(
        head = head("Mara Quill", otherNames = listOf("Mara Quil")),
        text = maraQuillText,
        sections =
            maraSections(23, 15, harborBells, copperSky, glassHarbor) +
                section(roleProducer, "Producer", harborBells),
    )

private val odileFenText =
    text(
        "Odile Fen is a singer and pedal steel player who has made nine albums of slow country songs, most of them " +
            "recorded at home. She sings on records by other bands, writes for radio plays, and tours each summer " +
            "with a borrowed van.",
        BridgeLinkSite.WIKIPEDIA,
        BridgeLinkSite.WEBSITE,
        BridgeLinkSite.DISCOGS,
        BridgeLinkSite.MUSIC_BRAINZ,
    )

private val odileHeld = listOf("Winter Kitchen" to 1971, "Copper Sky" to 1972)

private val odileLacked = listOf("Lantern Year" to 1968, "Quiet Machinery" to 1975)

private val odileWorks =
    works(
        "Odile Fen",
        WorkFixture("Copper Sky", "Copper Sky"),
        WorkFixture("Copper Wire", "Copper Sky"),
        WorkFixture("Margins", "Winter Kitchen"),
    )

/** Odile Fen's page with the albums and works the library lacks, and Discogs' notice at [discogsPage]. */
private fun odileFenWithLacked(discogsPage: Uri? = null) =
    PersonFixture(
        head = head("Odile Fen"),
        text = odileFenText,
        sections =
            listOf(
                section(
                    BridgePersonSectionKind.Albums,
                    "Albums",
                    albums(odileHeld) + lackedAlbums(odileLacked + ("North Window" to 1978)),
                    count = 9,
                    held = 2,
                    discogsPage = discogsPage,
                ),
                section(
                    BridgePersonSectionKind.Works,
                    "Works",
                    odileWorks + lackedWorks("Odile Fen", "Paper Weather", "Second Harbor"),
                    count = 12,
                    held = 3,
                ),
                section(
                    roleVocals,
                    "Vocals",
                    albums(listOf("Glass Harbor" to 1959), line = "Ines Varga Trio") +
                        lackedAlbums(listOf("Wire Songs" to 1980), credit = "Tomas Brell") +
                        lackedAlbums(listOf("Glass Orchard" to 1991), credit = "Ines Varga Trio"),
                    held = 1,
                ),
            ),
    )

private val odileFen = odileFenWithLacked()

private val odileFenDiscogs = odileFenWithLacked(discogsPage = Uri.parse("https://example.test/discogs"))

/** Odile Fen's page while bae fetches the catalogs' lists, which so far hold two albums the library lacks. */
private val odileFenFetching =
    PersonFixture(
        head = head("Odile Fen"),
        text = odileFenText,
        sections =
            listOf(
                section(
                    BridgePersonSectionKind.Albums,
                    "Albums",
                    albums(odileHeld) + lackedAlbums(odileLacked),
                    held = 2,
                ),
                section(BridgePersonSectionKind.Works, "Works", odileWorks),
            ),
        notice = BridgeListsNotice.Fetching(share = 0.4),
    )

private val odileFenUnreachable =
    PersonFixture(
        head = head("Odile Fen"),
        text = odileFenText,
        sections =
            listOf(
                section(BridgePersonSectionKind.Albums, "Albums", albums(odileHeld)),
                section(BridgePersonSectionKind.Works, "Works", odileWorks),
            ),
        notice = BridgeListsNotice.Unreachable,
    )

private val tomasBrell =
    PersonFixture(
        head = head("Tomas Brell").copy(picture = null),
        text = BridgePersonShownText(bio = null, links = null, discogsPage = null),
        sections =
            listOf(
                section(
                    BridgePersonSectionKind.Albums,
                    "Albums",
                    albums(listOf("Night Crossing" to 1982, "Tin Roof" to 1985)),
                ),
            ),
        notice = BridgeListsNotice.NoRecord,
    )

/** Juno Vale with a second role, whose rows make the page long enough to scroll Works under the bar. */
private val junoValeSinging =
    PersonFixture(
        head = junoVale.head,
        text = junoVale.text,
        sections = junoVale.sections + section(roleVocals, "Vocals", harborBells + copperSky),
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
                "Northlight String Quartet is a string quartet that plays new music and records with singers. Its " +
                    "members met as students and have kept the same line-up since their first concert. They rehearse four " +
                    "days a week in a converted schoolroom, and they play from memory whenever the music allows it. Their " +
                    "records of new music have been commissioned by festivals across the country, and they give one open " +
                    "rehearsal each month. They also teach young quartets, and several of their students now play in " +
                    "orchestras and chamber groups of their own.",
                BridgeLinkSite.WIKIPEDIA,
                BridgeLinkSite.WEBSITE,
                BridgeLinkSite.DISCOGS,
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
                    discogsPage = Uri.parse("https://example.test/discogs"),
                ),
                section(BridgePersonSectionKind.Albums, "Albums", albums(listOf("Bowed Light" to 2001))),
                section(roleGuitar, "Strings", albums(listOf("Glass Weather" to 2003), line = "Juno Vale")),
            ),
    )

// What the person page's component shots draw, from this file's fixtures.

/** Juno Vale's bio, as the page of Juno Vale draws it. */
internal val previewPersonBio = junoVale.text.bio

/** Juno Vale's header, with [otherNames] and, unless [withPicture] is false, his picture. */
internal fun previewPersonHead(
    otherNames: List<String>? = null,
    withPicture: Boolean = true,
): BridgePersonHead = head("Juno Vale", otherNames).let { if (withPicture) it else it.copy(picture = null) }

/** The links of Juno Vale's page that the component's preview lists: Wikipedia, Website and Discogs. */
internal val previewPersonLinks: List<BridgeWebLink> =
    links(arrayOf(BridgeLinkSite.WIKIPEDIA, BridgeLinkSite.WEBSITE, BridgeLinkSite.DISCOGS))

/** A section of [kind] titled [title], showing [rows] of its [count]. */
internal fun previewPersonSection(
    kind: BridgePersonSectionKind,
    title: String,
    rows: List<PersonRow?>,
    count: Int = rows.size,
    discogsPage: Uri? = null,
) = section(kind, title, rows, count, discogsPage)

internal fun previewPersonAlbums(
    titles: List<Pair<String, Int>>,
    line: String? = null,
) = albums(titles, line)

internal fun previewPersonWorks(vararg titles: String) = works("Juno Vale", *titles.map { WorkFixture(it, "Glass Weather") }.toTypedArray())

internal fun previewPersonMember(
    name: String,
    plays: String,
    withPicture: Boolean,
) = member(name, plays, withPicture)
