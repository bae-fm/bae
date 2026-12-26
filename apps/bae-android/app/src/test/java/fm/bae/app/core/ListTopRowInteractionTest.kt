package fm.bae.app.core

import androidx.compose.ui.geometry.Offset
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
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.Dp
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.SettingsFakeApp
import fm.bae.app.creditLineNamed
import fm.bae.app.fakecore.FakeAlbumList
import fm.bae.app.fakecore.FakeArtistList
import fm.bae.app.fakecore.FakeCoreState
import fm.bae.app.fakecore.FakePhoneReleases
import fm.bae.app.fakecore.FakePlayer
import fm.bae.app.fakecore.RunLibrary
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.QueueInteraction
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_albums.BridgeAlbumsList
import uniffi.bae_bridge_playback.BridgePlaybackSourceKind
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeArtistSummary
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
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

/** The album [number] of [ManyAlbumsApp]'s library, whose ids sort by their numbers. */
private fun numberedAlbum(number: Int): BridgeAlbum = BridgeFixtures.album("album-%04d".format(number), "Album %04d".format(number))

/** The run library with three hundred albums, numbered from 200, whose grid a test changes. */
class ManyAlbumsApp : FakeCoreTestApp() {
    internal var albums: FakeAlbumList? = null

    override val core get() =
        FakeCoreState(listOf(FakeCoreState.deviceLibrary("run-library", "Run Library"))) { _, line ->
            RunLibrary.handle(line, albumLists = { list ->
                FakeAlbumList((200..499).map(::numberedAlbum), line = line)
                    .takeIf { list is BridgeAlbumsList.AlbumGrid }
                    ?.also { albums = it }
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

/** Two frames of the test's clock. */
private const val TWO_FRAMES_MS = 32L

/** More rows than fit on the screen. */
private const val ROWS_PAST_A_SCREEN = 40

/** No range the list reported holds more rows than fit on the screen. */
internal fun assertReportsOneScreen(artists: FakeArtistList) {
    val reported = artists.views.single().reported
    assertTrue("reported $reported", reported.all { it.count() < ROWS_PAST_A_SCREEN })
}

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

    @Test
    fun aScrollPastTheReadArtistsReachesItsArtist() {
        val artists = openArtists()

        perform(
            Interaction.SCROLL_ARTISTS,
            action = { compose.list().performScrollToIndex(250) },
            shows = {
                compose.onNodeWithText("Artist 0450").assertIsDisplayed()
                assertReportsOneScreen(artists)
            },
        )
    }

    @Test
    fun aSyncThatAddsTwoHundredRowsAboveLeavesTheTopRowInPlace() {
        openLibrary()
        compose.chooseView("Albums", "Artists")
        scrollIntoTheRow(40)
        val top = topOf("Artist 0240")
        val artists = checkNotNull((compose.activity.application as ManyArtistsApp).artists)
        val reported =
            artists.views
                .single()
                .reported
                .toList()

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
                // Core moved the rows on screen itself, so the list reports none where they were.
                assertEquals(reported, artists.views.single().reported)
            },
        )
    }

    @Test
    @Config(application = ManyAlbumsApp::class)
    fun aSyncThatAddsTwoHundredAlbumsAboveLeavesTheTopLineInPlace() {
        openLibrary("Album 0200")
        scrollIntoTheRow(40)
        val top = topOf("Album 0240")
        val albums = checkNotNull((compose.activity.application as ManyAlbumsApp).albums)
        val reportedBefore =
            albums.views
                .single()
                .reported.size

        perform(
            Interaction.SYNC_ALBUMS_ABOVE_THE_GRID,
            action = {
                albums.albums = (0..499).map(::numberedAlbum)
                albums.changed()
            },
            shows = {
                compose.onNodeWithText("Album 0240").assertIsDisplayed()
                assertEquals(top, topOf("Album 0240"))
                compose.onNodeWithText("Album 0040").assertDoesNotExist()
                // Core moves its own record of the rows on screen with the row, so no report names another place.
                assertEquals(
                    emptyList<IntRange>(),
                    albums.views
                        .single()
                        .reported
                        .drop(reportedBefore)
                        .filter { it.first != 240 },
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
            QueueInteraction.SYNC_ROWS_ABOVE_THE_QUEUE,
            action = {
                player.syncAddsNext((300..499).map(::numberedTrack))
            },
            shows = {
                compose.onNodeWithText("Queue track 041").assertIsDisplayed()
                assertEquals(top, topOf("Queue track 041"))
            },
        )
    }

    /** Starts a context of three hundred numbered tracks and opens the queue's sheet. */
    private fun openQueue(): FakePlayer {
        openLibrary()
        val player = handle.playback as FakePlayer
        player.startPlaying(BridgePlaybackSourceKind.LIBRARY, (0..299).map(::numberedTrack), startIndex = 0, shuffled = false)
        compose.waitForIdle()
        compose.onNodeWithContentDescription("Queue").performClick()
        compose.waitForIdle()
        return player
    }

    /** The queue's list: the sheet is over the library, so it is the last that scrolls. */
    private fun queueList() = compose.onAllNodes(hasScrollToIndexAction()).onLast()

    private fun pixelsFromTop(row: String) =
        compose
            .onNodeWithText(row)
            .fetchSemanticsNode()
            .positionInRoot.y

    @Test
    @Config(application = FakeCoreTestApp::class)
    fun aScrollDuringADragStandsOnceTheDragEnds() {
        val player = openQueue()
        scrollIntoTheRow(42, queueList())
        val rowHeight = pixelsFromTop("Queue track 042") - pixelsFromTop("Queue track 041")
        var top = topOf("Queue track 041")

        perform(
            QueueInteraction.SCROLL_THE_QUEUE_DURING_A_DRAG,
            action = {
                val held = compose.onNodeWithText("Queue track 046")
                compose.lift(held)
                // Far enough to start the drag, which closes the row's menu, and short of the next row.
                compose.drag(held, rowHeight / 3)
                player.syncAddsNext((300..499).map(::numberedTrack))
                compose.waitForIdle()
                queueList().performSemanticsAction(SemanticsActions.ScrollBy) { it(0f, -3 * rowHeight) }
                compose.waitForIdle()
                top = topOf("Queue track 038")
                compose.release(queueList())
            },
            shows = {
                compose.onNodeWithText("Queue track 038").assertIsDisplayed()
                assertEquals(top, topOf("Queue track 038"))
                // The track 038 is 37th after the playing track 000, and 200 tracks came above it.
                assertEquals(237uL, player.reportedUpcoming?.first)
            },
        )
        assertEquals(emptyList<String>(), player.transportCalls)
    }

    @Test
    @Config(application = FakeCoreTestApp::class)
    fun aTrackDroppedAtTheTopOfAScrolledQueueShowsThere() {
        val player = openQueue()
        // The track 041 is the first item on screen, at the list's top edge.
        queueList().performScrollToIndex(42)
        compose.waitForIdle()
        val top = topOf("Queue track 041")
        val above = pixelsFromTop("Queue track 041") - pixelsFromTop("Queue track 044")

        perform(
            QueueInteraction.DROP_A_QUEUE_TRACK_AT_THE_TOP,
            action = {
                compose.lift(compose.onNodeWithText("Queue track 044"))
                // The list scrolls for as long as the finger is near its top, so the finger lifts two frames after it
                // gets there.
                compose.mainClock.autoAdvance = false
                queueList().performTouchInput { moveBy(Offset(0f, above)) }
                compose.mainClock.advanceTimeBy(TWO_FRAMES_MS)
                queueList().performTouchInput { up() }
                compose.mainClock.autoAdvance = true
                compose.waitForIdle()
            },
            shows = {
                compose.onNodeWithText("Queue track 044").assertIsDisplayed()
                assertEquals(top, topOf("Queue track 044"))
            },
        )
        assertEquals(listOf("reorderEntry entry-45"), player.transportCalls)
    }

    @Test
    @Config(application = FakeCoreTestApp::class)
    fun aFailedDropAtTheTopLeavesTheOtherRowsInPlace() {
        val player = openQueue()
        player.reorderFailure = BridgeException.Diagnostic(BridgeErrorCategory.Database, "database is locked")
        queueList().performScrollToIndex(42)
        compose.waitForIdle()
        val others = listOf("Queue track 041", "Queue track 042", "Queue track 043")
        // The drop puts the track 044 above these, each a row further down.
        val dropped = others.map { it to topOf(it) + (topOf("Queue track 042") - topOf("Queue track 041")) }
        val above = pixelsFromTop("Queue track 041") - pixelsFromTop("Queue track 044")

        perform(
            QueueInteraction.DROP_A_QUEUE_TRACK_THAT_FAILS_TO_MOVE,
            action = {
                compose.lift(compose.onNodeWithText("Queue track 044"))
                compose.mainClock.autoAdvance = false
                queueList().performTouchInput { moveBy(Offset(0f, above)) }
                compose.mainClock.advanceTimeBy(TWO_FRAMES_MS)
                queueList().performTouchInput { up() }
                compose.mainClock.autoAdvance = true
                compose.waitForIdle()
            },
            shows = { assertEquals(dropped, others.map { it to topOf(it) }) },
        )
        assertEquals(listOf("reorderEntry entry-45"), player.transportCalls)
    }

    @Test
    @Config(application = FakeCoreTestApp::class)
    fun aTrackDraggedDownFromTheTopLeavesTheRowsWhereTheDropLeftThem() {
        val player = openQueue()
        scrollIntoTheRow(42, queueList())
        val down = pixelsFromTop("Queue track 044") - pixelsFromTop("Queue track 041")
        var below = topOf("Queue track 045")

        perform(
            QueueInteraction.DRAG_THE_TOP_QUEUE_TRACK_DOWN,
            action = {
                compose.lift(compose.onNodeWithText("Queue track 041"))
                compose.drag(queueList(), down)
                below = topOf("Queue track 045")
                compose.release(queueList())
            },
            shows = {
                compose.onNodeWithText("Queue track 041").assertIsDisplayed()
                assertEquals(below, topOf("Queue track 045"))
                assertTrue(topOf("Queue track 042") < topOf("Queue track 041"))
            },
        )
        assertEquals(listOf("reorderEntry entry-42"), player.transportCalls)
    }

    @Test
    @Config(application = FakeCoreTestApp::class)
    fun tracksAddedAroundADragsFirstStepLeaveTheRowsWhereTheDropLeftThem() {
        val player = openQueue()
        scrollIntoTheRow(42, queueList())
        val rowHeight = pixelsFromTop("Queue track 042") - pixelsFromTop("Queue track 041")
        var top = topOf("Queue track 041")

        perform(
            QueueInteraction.DRAG_A_QUEUE_TRACK_AS_TRACKS_COME_ABOVE,
            action = {
                compose.lift(compose.onNodeWithText("Queue track 046"))
                compose.drag(queueList(), rowHeight / 3)
                player.syncAddsNext((300..304).map(::numberedTrack))
                compose.waitForIdle()
                compose.drag(queueList(), rowHeight)
                player.syncAddsNext((305..504).map(::numberedTrack))
                compose.waitForIdle()
                top = topOf("Queue track 041")
                compose.release(queueList())
            },
            shows = {
                compose.onNodeWithText("Queue track 041").assertIsDisplayed()
                assertEquals(top, topOf("Queue track 041"))
                assertTrue(topOf("Queue track 047") < topOf("Queue track 046"))
            },
        )
        assertEquals(listOf("reorderEntry entry-47"), player.transportCalls)
    }

    @Test
    @Config(application = FakeCoreTestApp::class)
    fun aSyncAboveAQueueWithUpNextLeavesTheTopTrackInPlace() {
        val player = openQueue()
        runBlocking { player.addToQueue(listOf(RunLibrary.track(1, 2).trackId, RunLibrary.track(1, 3).trackId)) }
        compose.waitForIdle()
        player.clearUpNextFailure = BridgeException.Diagnostic(BridgeErrorCategory.Database, "database is locked")
        compose.onNodeWithContentDescription("Clear up next").performClick()
        compose.waitForIdle()
        // The playing track, the notice, Up next's label and its two rows, and the context's label are above the
        // upcoming tracks.
        scrollIntoTheRow(46, queueList())
        val top = topOf("Queue track 041")

        perform(
            QueueInteraction.SYNC_ROWS_ABOVE_THE_QUEUE,
            action = { player.syncAddsNext((300..499).map(::numberedTrack)) },
            shows = {
                compose.onNodeWithText("Queue track 041").assertIsDisplayed()
                assertEquals(top, topOf("Queue track 041"))
            },
        )
    }

    /**
     * Scrolls the queue to the track 040 and drops the track 043 above it, with the move's return held: core moves
     * the track 040 a row down, and the app has read that.
     */
    private fun dropATrackAboveTheTopOne(): FakePlayer {
        val player = openQueue()
        // The playing track and the context's label are the items above the upcoming tracks.
        queueList().performScrollToIndex(41)
        compose.waitForIdle()
        dropWithTheReturnHeld("Queue track 043", onto = "Queue track 040")
        assertEquals(listOf("reorderEntry entry-44"), player.transportCalls)
        return player
    }

    /**
     * Drags the track [dragged] up onto the place of the track [onto] and drops it, with the move's return held.
     * [whileLifted] runs between the lift and the drag's first step.
     */
    private fun dropWithTheReturnHeld(
        dragged: String,
        onto: String,
        whileLifted: () -> Unit = {},
    ) {
        answers.hold("reorderEntry")
        val up = pixelsFromTop(onto) - pixelsFromTop(dragged)
        compose.lift(compose.onNodeWithText(dragged))
        whileLifted()
        compose.waitForIdle()
        compose.mainClock.autoAdvance = false
        queueList().performTouchInput { moveBy(Offset(0f, up)) }
        compose.mainClock.advanceTimeBy(TWO_FRAMES_MS)
        queueList().performTouchInput { up() }
        compose.mainClock.autoAdvance = true
        compose.waitForIdle()
    }

    private fun returnTheMove() {
        assertTrue(answers.handOnHeld("reorderEntry"))
        compose.waitForIdle()
    }

    @Test
    @Config(application = FakeCoreTestApp::class)
    fun aScrollUpDuringAMoveKeepsTheRowsInPlaceAtItsReturn() {
        val player = dropATrackAboveTheTopOne()
        val shown = listOf("Queue track 039", "Queue track 043", "Queue track 040", "Queue track 041")
        var tops = emptyList<Pair<String, Dp>>()
        // The track 040, which the drop did not move.
        assertEquals("entry-41", player.followedUpcoming)

        perform(
            QueueInteraction.SCROLL_UP_A_ROW_DURING_A_QUEUE_MOVE,
            action = {
                queueList().performScrollToIndex(40)
                compose.waitForIdle()
                assertEquals("entry-41", player.followedUpcoming)
                tops = shown.map { it to topOf(it) }
                returnTheMove()
            },
            shows = { assertEquals(tops, shown.map { it to topOf(it) }) },
        )
    }

    @Test
    @Config(application = FakeCoreTestApp::class)
    fun aScrollDownPastTheOldPlaceDuringAMoveKeepsTheRowsInPlaceAtItsReturn() {
        dropATrackAboveTheTopOne()
        val shown = listOf("Queue track 045", "Queue track 046", "Queue track 047")
        var tops = emptyList<Pair<String, Dp>>()

        perform(
            QueueInteraction.SCROLL_DOWN_DURING_A_QUEUE_MOVE,
            action = {
                queueList().performScrollToIndex(46)
                compose.waitForIdle()
                tops = shown.map { it to topOf(it) }
                returnTheMove()
            },
            shows = { assertEquals(tops, shown.map { it to topOf(it) }) },
        )
    }

    @Test
    @Config(application = FakeCoreTestApp::class)
    fun aScrollPastAScreenDuringAMoveKeepsTheRowsInPlaceAtItsReturn() {
        dropATrackAboveTheTopOne()
        val slot = topOf("Queue track 043")
        val rowHeight = pixelsFromTop("Queue track 040") - pixelsFromTop("Queue track 043")
        // A screen and a half of rows.
        val rows = (queueList().fetchSemanticsNode().size.height / rowHeight).toInt() * 3 / 2
        val top = "Queue track %03d".format(40 - rows)

        perform(
            QueueInteraction.SCROLL_PAST_A_SCREEN_DURING_A_QUEUE_MOVE,
            action = {
                queueList().performScrollToIndex(41 - rows)
                compose.waitForIdle()
                // The queue has not read the row on top.
                compose.onNodeWithText(top).assertDoesNotExist()
                returnTheMove()
            },
            shows = { assertEquals(slot, topOf(top)) },
        )
    }

    @Test
    @Config(application = FakeCoreTestApp::class)
    fun aScrollAfterADropUnderThePlayingTrackKeepsTheRowsInPlaceAtItsReturn() {
        val player = openQueue()
        // The playing track is the first item on screen, so the screen keeps no top row as the drag starts.
        dropWithTheReturnHeld("Queue track 003", onto = "Queue track 001")
        assertEquals(listOf("reorderEntry entry-4"), player.transportCalls)
        val shown = listOf("Queue track 010", "Queue track 011", "Queue track 012")
        var tops = emptyList<Pair<String, Dp>>()

        perform(
            QueueInteraction.SCROLL_DOWN_DURING_A_QUEUE_MOVE,
            action = {
                queueList().performScrollToIndex(11)
                compose.waitForIdle()
                // The track 001, which the drop did not move.
                assertEquals("entry-2", player.followedUpcoming)
                tops = shown.map { it to topOf(it) }
                returnTheMove()
            },
            shows = { assertEquals(tops, shown.map { it to topOf(it) }) },
        )
    }

    @Test
    @Config(application = FakeCoreTestApp::class)
    fun tracksAddedUnderThePlayingTrackAtALiftLeaveTheRowsInPlaceAtTheMovesReturn() {
        val player = openQueue()
        // The playing track is the first item on screen, so the screen keeps no top row as the person lifts.
        dropWithTheReturnHeld("Queue track 003", onto = "Queue track 001") {
            player.syncAddsNext((300..499).map(::numberedTrack))
        }
        assertEquals(listOf("reorderEntry entry-4"), player.transportCalls)
        val shown = listOf("Queue track 010", "Queue track 011", "Queue track 012")
        var tops = emptyList<Pair<String, Dp>>()

        perform(
            QueueInteraction.SCROLL_DOWN_DURING_A_QUEUE_MOVE,
            action = {
                queueList().performScrollToIndex(11)
                compose.waitForIdle()
                // The track 001, which neither the sync nor the drop moved among the rows the queue shows.
                assertEquals("entry-2", player.followedUpcoming)
                tops = shown.map { it to topOf(it) }
                returnTheMove()
            },
            shows = { assertEquals(tops, shown.map { it to topOf(it) }) },
        )
    }

    @Test
    @Config(application = FakeCoreTestApp::class)
    fun aLiftWithNoStepKeepsNoRowOnceItEnds() {
        val player = openQueue()

        perform(
            QueueInteraction.LET_GO_OF_A_LIFTED_QUEUE_TRACK,
            action = {
                compose.lift(compose.onNodeWithText("Queue track 003"))
                // The queue keeps the first upcoming track on screen from the lift.
                assertEquals("entry-2", player.followedUpcoming)
                player.syncAddsNext((300..499).map(::numberedTrack))
                compose.waitForIdle()
                compose.release(queueList())
            },
            shows = {
                // The playing track stays on top, with core's read under it.
                compose.onNodeWithText("Queue track 300").assertIsDisplayed()
                assertNull(player.followedUpcoming)
            },
        )
        queueList().performScrollToIndex(11)
        compose.waitForIdle()
        assertEquals("entry-310", player.followedUpcoming)
        assertEquals(emptyList<String>(), player.transportCalls)
    }

    @Test
    @Config(application = FakeCoreTestApp::class)
    fun aRowTouchedBeforeASyncIsTheRowTheDragMoves() {
        val player = openQueue()
        // The track 041 is the first item on screen.
        queueList().performScrollToIndex(42)
        compose.waitForIdle()
        val rowHeight = pixelsFromTop("Queue track 042") - pixelsFromTop("Queue track 041")
        // A finger on the row 046 scrolls the queue by a row, and two tracks come above.
        compose.onNodeWithText("Queue track 046").performTouchInput { swipeUp(startY = centerY, endY = centerY - rowHeight) }
        compose.waitForIdle()
        player.syncAddsNext((300..301).map(::numberedTrack))
        compose.waitForIdle()

        perform(
            QueueInteraction.DRAG_A_QUEUE_TRACK_TOUCHED_BEFORE_A_SYNC,
            action = {
                val held = compose.onNodeWithText("Queue track 046")
                compose.lift(held)
                compose.drag(held, -rowHeight)
                compose.release(queueList())
            },
            shows = {
                val order = listOf("Queue track 044", "Queue track 046", "Queue track 045", "Queue track 047")
                assertEquals(order, order.sortedBy(::pixelsFromTop))
            },
        )
        // The track 046 is entry 47: entry 1 is the playing track 000.
        assertEquals(listOf("reorderEntry entry-47"), player.transportCalls)
    }
}
