package fm.bae.app.shots

import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumdetail.AlbumMenuActions
import fm.bae.app.ui.albumdetail.AlbumOptionsMenu
import fm.bae.app.ui.albumdetail.AlbumRatingAction
import fm.bae.app.ui.albumdetail.PinMenuItem
import fm.bae.app.ui.albumdetail.PlayMenuActions
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDetailScreen
import fm.bae.app.ui.components.BarPicture
import fm.bae.app.ui.components.BarSubject
import org.junit.Test

/** The component shots of `AndroidDetailScreen`, one for each row of its preview. */
class AndroidDetailScreenShots : BaeBoardShot() {
    @Test
    fun androidComponentDetailScreenResting() = component("android.component.detail-screen.resting") { Detail {} }

    @Test
    fun androidComponentDetailScreenMenu() =
        component("android.component.detail-screen.menu") {
            Detail {
                AlbumOptionsMenu(
                    AlbumMenuActions(
                        play = PlayMenuActions(onShuffle = {}, onPlayNext = {}, onAddToQueue = {}),
                        rating = { AlbumRatingAction.Rate {} },
                        pin = { PinMenuItem(pinned = true) {} },
                        onSetPrimaryRelease = null,
                        onDelete = {},
                    ),
                )
            }
        }

    /** The page scrolled until its header is gone, so the bar shows the person it is about. */
    @Test
    fun androidComponentDetailScreenPersonInTheBar() =
        component("android.component.detail-screen.person-in-the-bar") {
            val state = rememberLazyListState(initialFirstVisibleItemIndex = 1)
            Covers {
                AndroidDetailScreen(
                    onBack = {},
                    backLabel = stringResource(R.string.back_to_library),
                    nowPlayingBar = { Bar(playing) },
                    barSubject = rememberUpdatedState(BarSubject("Juno Vale", BarPicture.Round(PreviewData.imageRef("Juno Vale")))),
                    listState = state,
                    modifier = Modifier.height(520.dp),
                ) {
                    PreviewSlot("The page", style = ThemeText.body.style)
                }
            }
        }

    @Test
    fun androidComponentDetailScreenBackToArtists() =
        component("android.component.detail-screen.back-to-artists") { DetailBack(R.string.back_to_artists) }

    @Test
    fun androidComponentDetailScreenBackToComposers() =
        component("android.component.detail-screen.back-to-composers") { DetailBack(R.string.back_to_composers) }
}

/** The detail screen whose back button is named [back]. */
@Composable
private fun DetailBack(back: Int) =
    Images {
        AndroidDetailScreen(
            onBack = {},
            backLabel = stringResource(back),
            nowPlayingBar = { Bar(playing) },
            barSubject = rememberUpdatedState(null),
            modifier = Modifier.height(520.dp),
        ) {
            PreviewSlot("The page", style = ThemeText.body.style)
        }
    }

/** The detail screen with [actions] in its bar and the preview's dashed stand-in for the page. */
@Composable
private fun Detail(actions: @Composable RowScope.() -> Unit) =
    Images {
        AndroidDetailScreen(
            onBack = {},
            backLabel = stringResource(R.string.back_to_library),
            nowPlayingBar = { Bar(playing) },
            barSubject = rememberUpdatedState(null),
            modifier = Modifier.height(520.dp),
            actions = actions,
        ) {
            PreviewSlot("The page", style = ThemeText.body.style)
        }
    }
