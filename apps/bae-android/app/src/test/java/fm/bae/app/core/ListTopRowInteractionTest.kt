package fm.bae.app.core

import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performSemanticsAction
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.SettingsFakeApp
import fm.bae.app.creditLineNamed
import fm.bae.app.fakecore.FakeArtistList
import fm.bae.app.fakecore.FakeCoreState
import fm.bae.app.fakecore.FakePhoneReleases
import fm.bae.app.fakecore.FakePlayer
import fm.bae.app.fakecore.RunLibrary
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_albums.BridgeAlbumsList
import uniffi.bae_bridge_playback.BridgePlaybackSourceKind
import uniffi.bae_bridge_shared.BridgeArtistSummary
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_transfers.BridgePhoneReleasePlace
import uniffi.bae_bridge_transfers.BridgePhoneReleaseRow

/** The artist [number] of [ManyArtistsApp]'s library, whose names sort by their numbers. */
private fun numberedArtist(number: Int): BridgeArtistSummary =
    BridgeFixtures.artistSummary("artist-%04d".format(number), "Artist %04d".format(number))

/** The run library with three hundred artists, numbered from 200, whose list a test changes. */
class ManyArtistsApp : FakeCoreTestApp() {
    internal var artists: FakeArtistList? = null

    override val core get() =
        FakeCoreState(listOf(FakeCoreState.deviceLibrary("run-library", "Run Library"))) { _, line ->
            RunLibrary.handle(line, albumLists = { list ->
                FakeArtistList(line, (200..499).map(::numberedArtist))
                    .takeIf { list is BridgeAlbumsList.Artists }
                    ?.also { artists = it }
            })
        }
}

/** The track [number] of a numbered context, whose entry the fake queue keys by the order it was added. */
private fun numberedTrack(number: Int): BridgeListedTrack {
    val track = RunLibrary.track(1, 1)
    return track.copy(
        trackId = "numbered-track-$number",
        display = track.display.copy(title = "Queue track %03d".format(number)),
    )
}

/** More rows than fit on the screen. */
private const val ROWS_PAST_A_SCREEN = 40

/** The release [number] of a numbered list of releases, whose titles sort by their numbers. */
private fun numberedRelease(number: Int): BridgePhoneReleaseRow =
    BridgePhoneReleaseRow(
        releaseId = "numbered-release-$number",
        title = "Release %03d".format(number),
        artistLine = creditLineNamed("Artist"),
        totalSize = 1_000_000uL,
        place = BridgePhoneReleasePlace.IN_CLOUD,
        cover = null,
    )

/** A sync that adds rows above the rows on screen, in the app's own activity over a fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = ManyArtistsApp::class, qualifiers = "w411dp-h914dp")
class ListTopRowInteractionTest : InteractionOnFake() {
    private val topOfRow = 20f

    /** Scrolls [list] to the middle of the row at item [item]. */
    private fun scrollIntoTheRow(
        item: Int,
        list: SemanticsNodeInteraction = compose.list(),
    ) {
        list.performScrollToIndex(item)
        compose.waitForIdle()
        list.performSemanticsAction(SemanticsActions.ScrollBy) { it(0f, topOfRow) }
        compose.waitForIdle()
    }

    private fun topOf(row: String) = compose.onNodeWithText(row).getUnclippedBoundsInRoot().top

    /** The list of [ManyArtistsApp]'s artists, once the library shows it. */
    private fun openArtists(): FakeArtistList {
        openLibrary()
        compose.chooseView("Albums", "Artists")
        return checkNotNull((compose.activity.application as ManyArtistsApp).artists)
    }

    /** No range the list reported holds more rows than fit on the screen. */
    private fun assertReportsOneScreen(artists: FakeArtistList) {
        val reported = artists.views.single().reported
        assertTrue("reported $reported", reported.all { it.count() < ROWS_PAST_A_SCREEN })
    }

    @Test
    fun anOpeningListReportsTheRowsThatFitTheScreen() {
        assertReportsOneScreen(openArtists())
    }

    @Test
    fun aScrollPastTheReadRowsReachesItsRow() {
        val artists = openArtists()
        compose.list().performScrollToIndex(250)
        compose.waitForIdle()
        compose.onNodeWithText("Artist 0450").assertIsDisplayed()
        assertReportsOneScreen(artists)
    }

    @Test
    fun aSyncThatAddsTwoHundredRowsAboveLeavesTheTopRowInPlace() {
        openLibrary()
        compose.chooseView("Albums", "Artists")
        scrollIntoTheRow(40)
        val top = topOf("Artist 0240")
        val artists = checkNotNull((compose.activity.application as ManyArtistsApp).artists)

        perform(
            Interaction.SYNC_ROWS_ABOVE_THE_ARTISTS,
            action = {
                artists.rows = (0..499).map(::numberedArtist)
                artists.changed()
            },
            shows = {
                compose.onNodeWithText("Artist 0240").assertIsDisplayed()
                assertEquals(top, topOf("Artist 0240"))
                compose.onNodeWithText("Artist 0040").assertDoesNotExist()
                // The rows on screen are reported where they are now.
                assertEquals(
                    240,
                    artists.views
                        .single()
                        .reported
                        .last()
                        .first,
                )
            },
        )
    }

    @Test
    @Config(application = SettingsFakeApp::class)
    fun aSyncThatAddsAReleaseAboveLeavesTheTopReleaseInPlace() {
        openLibrary()
        val releases = FakePhoneReleases(answers, (1..60).map(::numberedRelease))
        handle.transfers().phoneReleases = releases
        compose.openSettings()
        compose.clickText("Storage")
        compose.clickText("Releases")
        // The summary line is the first item, so the release 30 is the item after it.
        scrollIntoTheRow(30)
        val top = topOf("Release 030")

        perform(
            Interaction.SYNC_ROW_ABOVE_THE_RELEASES,
            action = {
                releases.releases = (0..60).map(::numberedRelease)
                releases.changed()
            },
            shows = {
                compose.onNodeWithText("Release 030").assertIsDisplayed()
                assertEquals(top, topOf("Release 030"))
            },
        )
    }

    @Test
    @Config(application = FakeCoreTestApp::class)
    fun aSyncThatAddsTwoHundredTracksAboveLeavesTheQueuesTopTrackInPlace() {
        openLibrary()
        val player = handle.playback as FakePlayer
        player.startPlaying(BridgePlaybackSourceKind.LIBRARY, (0..299).map(::numberedTrack), startIndex = 0, shuffled = false)
        compose.waitForIdle()
        compose.onNodeWithContentDescription("Queue").performClick()
        compose.waitForIdle()
        // The queue's sheet is over the library, so its list is the last that scrolls.
        // The playing track and the context's label are the items above the upcoming tracks, the first of which is the
        // track 1.
        scrollIntoTheRow(42, compose.onAllNodes(hasScrollToIndexAction()).onLast())
        val top = topOf("Queue track 041")

        perform(
            Interaction.SYNC_ROWS_ABOVE_THE_QUEUE,
            action = {
                player.syncAddsNext((300..499).map(::numberedTrack))
            },
            shows = {
                compose.onNodeWithText("Queue track 041").assertIsDisplayed()
                assertEquals(top, topOf("Queue track 041"))
            },
        )
    }
}
