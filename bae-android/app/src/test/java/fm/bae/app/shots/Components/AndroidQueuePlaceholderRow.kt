package fm.bae.app.shots

import androidx.compose.foundation.layout.Column
import androidx.compose.ui.Modifier
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.components.AndroidTrackRow
import fm.bae.app.ui.components.TrackListing
import fm.bae.app.ui.components.TrackRowData
import fm.bae.app.ui.playback.AndroidQueuePlaceholderRow
import org.junit.Test

/** The component shots of `AndroidQueuePlaceholderRow`, one for each row of its preview. */
class AndroidQueuePlaceholderRowShots : BaeBoardShot() {
    @Test
    fun androidComponentQueuePlaceholderRowNotLoaded() =
        component("android.component.queue-placeholder-row.not-loaded") { OnTheSheet { AndroidQueuePlaceholderRow() } }

    @Test
    fun androidComponentQueuePlaceholderRowBesideALoadedRow() =
        component("android.component.queue-placeholder-row.beside-a-loaded-row") {
            OnTheSheet {
                Covers {
                    Column {
                        AndroidTrackRow(
                            data =
                                TrackRowData(
                                    title = "Margins",
                                    line = "Mara Quill, Northbound",
                                    duration = "4:55",
                                    listing = TrackListing(PreviewData.imageRef("Northbound")),
                                ),
                            menu = null,
                            handle = Modifier,
                        )
                        AndroidQueuePlaceholderRow()
                    }
                }
            }
        }
}
