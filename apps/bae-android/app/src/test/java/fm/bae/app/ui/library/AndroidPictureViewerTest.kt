package fm.bae.app.ui.library

import android.app.Application
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.dp
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.DisplayError
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LiveValue
import fm.bae.app.data.LocalImageStore
import fm.bae.app.ui.TestTheme
import kotlinx.coroutines.Dispatchers
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_people.BridgeFetchedSource
import java.io.IOException

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class, qualifiers = "en-rUS")
class AndroidPictureViewerTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun aShortWindowLetsThePersonReachThePictureCaptionAndRetry() {
        val images =
            ImageStore(
                fetchSourcePictureBytes = { throw IOException("The source picture did not arrive") },
                dispatcher = Dispatchers.Unconfined,
            )
        val picture = ViewedPicture.Source(BridgeFetchedSource.COMMONS, "https://example.test/picture.jpg", discogsPage = null)
        val failure = LiveValue.Failed(DisplayError("Could not check whether your library keeps this picture."))
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalImageStore provides images) {
                    Box(Modifier.size(width = 280.dp, height = 180.dp)) {
                        AndroidPictureViewer(
                            viewed = picture,
                            kept = { failure },
                            onRetryKept = {},
                            onClose = {},
                            onAct = {},
                        )
                    }
                }
            }
        }

        compose.onNodeWithContentDescription("Could not load image").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("From Wikimedia Commons, not kept").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("Retry").performScrollTo().assertIsDisplayed()
    }
}
