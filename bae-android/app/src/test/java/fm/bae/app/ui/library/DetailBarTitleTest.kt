package fm.bae.app.ui.library

import android.app.Application
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.shots.Covers
import fm.bae.app.shots.detailsRead
import fm.bae.app.shots.noAlbumCallbacks
import fm.bae.app.shots.noDetailsOpens
import fm.bae.app.shots.noTrackActions
import fm.bae.app.shots.storageRead
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.albumdetail.AlbumDetailPage
import fm.bae.app.ui.albumdetail.AlbumPlaybackState
import fm.bae.app.ui.albumdetail.GalleryAccess
import fm.bae.app.ui.components.AndroidDetailScreen
import fm.bae.app.ui.components.BAR_SUBJECT_TAG
import fm.bae.app.ui.components.BarPicture
import fm.bae.app.ui.components.BarSubject
import fm.bae.app.ui.components.barSubject
import fm.bae.app.ui.work.WorkCounter
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgePlaylistHead
import uniffi.bae_bridge_people.BridgeWorkSections

/**
 * The album, work and playlist pages show their subject in the bar once their header has scrolled under it, and
 * nothing while the header shows.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class DetailBarTitleTest {
    @get:Rule
    val compose = createComposeRule()

    private lateinit var counter: WorkCounter

    /** The bar's title while the header shows: a screen reader skips it. */
    private val readByNoOne = SemanticsMatcher.keyIsDefined(SemanticsProperties.InvisibleToUser)

    @Before
    fun startCounting() {
        counter = WorkCounter.start { compose.mainClock.currentTime }
    }

    @After
    fun stopCounting() {
        WorkCounter.stop()
    }

    /**
     * [page] under a detail screen whose bar names [subject]: the bar shows nothing while the header shows, and once a
     * swipe of the page has moved the header away it shows the subject, with no new composition of the bar's title.
     */
    private fun show(
        subject: BarSubject,
        page: @Composable (LazyListState) -> Unit,
    ) {
        val listState = LazyListState()
        compose.mainClock.autoAdvance = false
        compose.setContent {
            TestTheme {
                Covers {
                    AndroidDetailScreen(
                        onBack = {},
                        backLabel = "Back",
                        nowPlayingBar = {},
                        barSubject = rememberUpdatedState(subject),
                        listState = listState,
                    ) { state ->
                        Box(modifier = Modifier.weight(1f).fillMaxWidth()) { page(state) }
                    }
                }
            }
        }
        compose.mainClock.advanceTimeByFrame()
        compose.onNodeWithTag(BAR_SUBJECT_TAG).assert(readByNoOne)
        val composedAtTop = counter.compositions("BarSubjectTitle")

        compose.onRoot().performTouchInput { swipeUp(startY = height * 0.9f, endY = 0f) }
        compose.mainClock.advanceTimeByFrame()
        compose.mainClock.advanceTimeUntil(HANG_GUARD_MS) { !listState.isScrollInProgress }
        compose.waitForIdle()

        compose.onNodeWithTag(BAR_SUBJECT_TAG).assertIsDisplayed().assert(!readByNoOne)
        // The title composes again once, where its strength first passes zero, and not with each frame of the scroll.
        assertEquals(composedAtTop + 1, counter.compositions("BarSubjectTitle"))
    }

    @Test
    fun anAlbumPageShowsTheAlbumInTheBarOnceItsHeaderIsGone() {
        val tracks = (1..60).map { PreviewData.track("trk-$it", "Track number $it", it) }
        val album = BridgeFixtures.album(id = "alb-1", title = "Bar Album")
        val release = BridgeFixtures.release(id = album.primaryReleaseId, albumId = album.id)
        val detail = BridgeFixtures.albumDetail(album, listOf(release), trackGroups = listOf(PreviewData.trackGroup(tracks)))
        show(BarSubject(album.title, BarPicture.Cover(release.cover))) { state ->
            AlbumDetailPage(
                detail = detail,
                cover = null,
                playback = AlbumPlaybackState(currentTrackId = null, isPlaying = false),
                callbacks = noAlbumCallbacks,
                storage = storageRead(BridgeFixtures.releaseStorage()),
                releaseDownloadControl = {},
                gallery = { GalleryAccess(read = { null }, focus = {}) },
                shownRating = { detail.rating },
                details = detailsRead(null),
                detailsOpens = noDetailsOpens,
                state = state,
            )
        }
    }

    @Test
    fun aWorkPageShowsTheWorkInTheBarOnceItsRowIsGone() {
        val work = BridgeFixtures.workSummary(workId = "work-1", title = "Bar Work")
        val detail =
            WorkPage(
                work = work,
                parts = (1..60).map { BridgeFixtures.workSummary(workId = "part-$it", title = "Part $it") },
                releases = emptyList(),
                tracks = emptyList(),
                sections = BridgeWorkSections(childWorkCount = 60uL, releaseCount = 0uL, trackCount = 0uL),
            )
        show(BarSubject(work.title, BarPicture.Cover(work.representativeCover))) { state ->
            WorkDetailContent(
                detail = detail,
                listState = state,
                track = noTrackActions,
                currentTrackId = { null },
                onSelectWork = {},
                onSelectAlbum = { _, _ -> },
            )
        }
    }

    @Test
    fun aPlaylistPageShowsThePlaylistInTheBarOnceItsHeaderIsGone() {
        val summary = BridgeFixtures.playlistSummary(name = "Bar Playlist")
        val entries = (1..60).map { BridgeFixtures.playlistEntry("position-$it", "Entry $it") }
        show(summary.barSubject()) { state ->
            PlaylistContent(
                head = BridgePlaylistHead(summary = summary, empty = false),
                entries = BridgeFixtures.playlistEntries(entries),
                actions = PlaylistEntryActions(onPlay = {}, track = noTrackActions, onRemove = {}, onMove = { _, _, _ -> }),
                listState = state,
                currentTrackId = { null },
            )
        }
    }
}
