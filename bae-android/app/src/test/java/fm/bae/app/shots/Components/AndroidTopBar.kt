package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumdetail.AlbumMenuActions
import fm.bae.app.ui.albumdetail.AlbumOptionsMenu
import fm.bae.app.ui.albumdetail.AlbumRatingAction
import fm.bae.app.ui.albumdetail.PlayMenuActions
import fm.bae.app.ui.components.AndroidTopBar
import fm.bae.app.ui.components.BarPicture
import fm.bae.app.ui.components.BarSubject
import fm.bae.app.ui.components.BarSubjectTitle
import fm.bae.app.ui.library.WhoseMenu
import org.junit.Test
import uniffi.bae_bridge.BridgeHistoryShown
import uniffi.bae_bridge_playlists.BridgePlaylistCover

/** The component shots of `AndroidTopBar`, one for each row of its preview. */
class AndroidTopBarShots : BaeBoardShot() {
    @Test
    fun androidComponentTopBarPerson() =
        component("android.component.top-bar.person") {
            ScrolledBar(BarSubject("Juno Vale", BarPicture.Round(PreviewData.imageRef("Juno Vale"))))
        }

    @Test
    fun androidComponentTopBarAlbum() =
        component("android.component.top-bar.album") {
            ScrolledBar(BarSubject("Juno Vale", BarPicture.Cover(PreviewData.imageRef("Juno Vale"))))
        }

    @Test
    fun androidComponentTopBarPlaylist() =
        component("android.component.top-bar.playlist") {
            val covers = listOf("Low Tide Hours", "Copper Sky", "Small Hours", "Paper Lanterns")
            ScrolledBar(BarSubject("Juno Vale", BarPicture.Playlist(BridgePlaylistCover.Grid(covers.map { PreviewData.imageRef(it) }))))
        }

    @Test
    fun androidComponentTopBarNoPicture() = component("android.component.top-bar.no-picture") { ScrolledBar(BarSubject("Juno Vale", null)) }

    @Test
    fun androidComponentTopBarBack() = component("android.component.top-bar.back") { AndroidTopBar(onBack = {}, title = "Storage") }

    @Test
    fun androidComponentTopBarMenu() =
        component("android.component.top-bar.menu") {
            AndroidTopBar(
                onBack = {},
                title = "Storage",
                actions = {
                    WhoseMenu(
                        menu = historyChoice(BridgeHistoryShown.Everyone),
                        open = remember { mutableStateOf(false) },
                        onOpen = {},
                        onChoose = {},
                    )
                },
            )
        }

    @Test
    fun androidComponentTopBarLongTitle() =
        component("android.component.top-bar.long-title") {
            AndroidTopBar(onBack = {}, title = "Ines Varga Trio and friends")
        }

    @Test
    fun androidComponentTopBarNoTitle() =
        component("android.component.top-bar.no-title") { AndroidTopBar(onBack = {}, backLabel = "Back to library") }

    @Test
    fun androidComponentTopBarNoTitleWithMenu() =
        component("android.component.top-bar.no-title-with-menu") {
            AndroidTopBar(onBack = {}, backLabel = "Back to library") {
                AlbumOptionsMenu(
                    AlbumMenuActions(
                        play = PlayMenuActions(onShuffle = {}, onPlayNext = {}, onAddToQueue = {}),
                        rating = { AlbumRatingAction.Rate {} },
                        pin = { null },
                        onSetPrimaryRelease = null,
                        onDelete = {},
                    ),
                )
            }
        }
}

/** A bar over a page scrolled until its header is gone: the [subject] at full strength, on the tinted bar. */
@Composable
private fun ScrolledBar(subject: BarSubject) =
    Covers {
        val strength = remember { mutableFloatStateOf(1f) }
        AndroidTopBar(onBack = {}, titleContent = { BarSubjectTitle(subject, strength) }, tinted = { true })
    }
