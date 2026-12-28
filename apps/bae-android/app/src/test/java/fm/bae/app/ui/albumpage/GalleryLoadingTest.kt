package fm.bae.app.ui.albumpage

import android.app.Application
import android.graphics.Bitmap
import android.view.View
import android.view.ViewGroup
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.core.view.children
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BugReports
import fm.bae.app.LocalBugReports
import fm.bae.app.LocalErrorDisplays
import fm.bae.app.NoErrorDisplays
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LiveValue
import fm.bae.app.data.LocalImageStore
import fm.bae.app.data.LocalPictureTileStore
import fm.bae.app.data.PictureTileStore
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.shots.boardGallery
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.components.AndroidProgressRingView
import fm.bae.fastvalues.feed
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.awaitCancellation
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgePictureSlot
import uniffi.bae_bridge_shared.ShareChange

/** A gallery image can come from the release's storage, so while it loads the gallery says so. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class GalleryLoadingTest {
    @get:Rule
    val compose = createComposeRule()

    private var host: View? = null

    @Test
    fun anImageStillLoadingIsNamed() {
        // Bytes that never arrive keep the gallery on its load.
        val store =
            ImageStore(fetchLibraryImageBytes = {
                _,
                _,
                ->
                awaitCancellation()
            }, fetchReleaseImageBytes = { _, _, _ -> awaitCancellation() })
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(
                    LocalImageStore provides store,
                    LocalBugReports provides BugReports(),
                    LocalErrorDisplays provides NoErrorDisplays,
                ) {
                    AndroidAlbumLightbox(
                        releaseId = "rel-1",
                        cover = PreviewData.imageRef(),
                        gallery = GalleryAccess(read = { LiveValue.Current(boardGallery("Your files:front.jpg")) }, focus = {}),
                        onDismiss = {},
                    )
                }
            }
        }

        compose.onNodeWithText("Loading the image…").assertIsDisplayed()
    }

    @Test
    fun theLightboxRingFollowsThePicturesReadAndRetryStartsWithNone() {
        val handle = FakeAppHandle()
        val reads = mutableListOf<Pair<BridgePictureSlot, CompletableDeferred<ByteArray>>>()
        val store =
            ImageStore(
                fetchLibraryImageBytes = { _, _ -> awaitCancellation() },
                fetchReleaseImageBytes = { _, _, slot ->
                    val answer = CompletableDeferred<ByteArray>()
                    reads += slot to answer
                    answer.await()
                },
                feedPictureRead = { source, slot, share, scope, reportBug -> share.feed(handle, source, slot, scope, reportBug) },
                dispatcher = Dispatchers.Unconfined,
                decode = { _, _ -> Bitmap.createBitmap(16, 16, Bitmap.Config.ARGB_8888) },
            )
        compose.setContent {
            host = LocalView.current
            TestTheme {
                CompositionLocalProvider(
                    LocalImageStore provides store,
                    LocalPictureTileStore provides PictureTileStore(handle, Dispatchers.Unconfined),
                    LocalBugReports provides BugReports(),
                    LocalErrorDisplays provides NoErrorDisplays,
                ) {
                    AndroidLightbox(
                        releaseId = "rel-1",
                        cover = PreviewData.imageRef(),
                        gallery = GalleryAccess(read = { LiveValue.Current(boardGallery("Your files:front.jpg")) }, focus = {}),
                        onDismiss = {},
                    )
                }
            }
        }
        compose.waitForIdle()

        fun deliver(share: Double) {
            handle.pictureReads
                .last()
                .shares
                .deliver(listOf(ShareChange(ByteArray(0), share)))
            compose.waitForIdle()
            assertEquals(share, checkNotNull(ring()).share)
        }

        // The stage asks for the picture in the slot whose read it follows.
        fun answerRead(answer: CompletableDeferred<ByteArray>.() -> Unit) {
            reads.last { it.first == handle.pictureReads.last().slot }.second.answer()
            compose.waitForIdle()
        }

        assertTrue(checkNotNull(ring()).isTurning)
        deliver(0.4)
        answerRead { completeExceptionally(BridgeException.Diagnostic(BridgeErrorCategory.DatabaseBusy, "busy")) }

        compose.onNodeWithText("Retry").performClick()
        compose.waitForIdle()
        assertTrue(checkNotNull(ring()).isTurning)
        deliver(0.6)
        answerRead { complete(ByteArray(1)) }
        assertNull(ring())

        // Each load of the picture followed its read.
        assertEquals(2, handle.pictureReads.size)
        assertEquals(handle.pictureReads[0].source, handle.pictureReads[1].source)
    }

    /** The stage's ring, while it shows one. */
    private fun ring(): AndroidProgressRingView? =
        generateSequence(listOf(checkNotNull(host).rootView)) { level ->
            level.flatMap { (it as? ViewGroup)?.children?.toList() ?: emptyList() }.ifEmpty { null }
        }.flatten().filterIsInstance<AndroidProgressRingView>().singleOrNull()
}
