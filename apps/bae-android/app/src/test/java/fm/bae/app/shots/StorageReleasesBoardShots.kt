package fm.bae.app.shots

import androidx.compose.foundation.lazy.rememberLazyListState
import fm.bae.app.creditLineNamed
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.settings.AndroidReleaseList
import fm.bae.app.ui.settings.AndroidStorageReleases
import org.junit.Test
import uniffi.bae_bridge_transfers.BridgePhoneReleasePlace
import uniffi.bae_bridge_transfers.BridgePhoneReleaseRow

/** The shot of the android.storage.releases board: the Releases page under Storage, with every release listed. */
class StorageReleasesBoardShots : BaeBoardShot() {
    @Test
    fun androidStorageReleases() =
        shot("android.storage.releases") {
            ScreenScene {
                Covers {
                    AndroidStorageReleases(selected = 0, onSelect = {}, onBack = {}) {
                        AndroidReleaseList(
                            count = releases.size,
                            positions = releases::size,
                            totalSize = releases.sumOf { it.totalSize.toLong() }.toULong(),
                            row = releases::getOrNull,
                            listState = rememberLazyListState(),
                        )
                    }
                }
            }
        }
}

private val releases =
    listOf(
        release("Copper Sky", "Odile Fen", 388, BridgePhoneReleasePlace.PINNED),
        release("Driftwood", "Mara Quill", 301, BridgePhoneReleasePlace.PINNED),
        release("Ember Fields", "Mara Quill", 453, BridgePhoneReleasePlace.PINNED),
        release("Glass Harbor", "Ines Varga Trio", 356, BridgePhoneReleasePlace.IN_CLOUD),
        release("Late Arrivals", "The Cold Assassins", 344, BridgePhoneReleasePlace.PINNED),
        release("Low Tide Hours", "Mara Quill", 402, BridgePhoneReleasePlace.PINNED),
        release("Salt Meridian", "Odile Fen", 512, BridgePhoneReleasePlace.PINNED),
        release("Winter Kitchen", "Odile Fen", 331, BridgePhoneReleasePlace.ON_ANOTHER_DEVICE),
    )

private fun release(
    title: String,
    artist: String,
    megabytes: Long,
    place: BridgePhoneReleasePlace,
) = BridgePhoneReleaseRow(
    releaseId = title.lowercase().replace(' ', '-'),
    title = title,
    artistLine = creditLineNamed(artist),
    totalSize = (megabytes * 1_000_000L).toULong(),
    place = place,
    cover = PreviewData.imageRef(title),
)
