package fm.bae.app.shots

import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import fm.bae.app.creditLineNamed
import fm.bae.app.data.LibraryHome
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.settings.AndroidReleaseList
import fm.bae.app.ui.settings.AndroidStorageReleases
import org.junit.Test
import uniffi.bae_bridge_shared.BridgeOtherDevice
import uniffi.bae_bridge_transfers.BridgePhoneReleasePlace
import uniffi.bae_bridge_transfers.BridgePhoneReleaseRow

/** The shots of the android.storage.releases.* boards: the Releases page under Storage, with every release listed. */
class StorageReleasesBoardShots : BaeBoardShot() {
    @Test
    fun androidStorageReleases() = shot("android.storage.releases") { Releases(LibraryHome.Cloud, releases(onlyOn = "Ana’s Mac")) }

    /** The releases of a library that Ana’s Mac keeps. */
    @Test
    fun androidStorageReleasesKeptOn() =
        shot("android.storage.releases.kept-on") { Releases(KeptLibrary.home, releases(onlyOn = "Ben’s MacBook")) }
}

@Composable
private fun Releases(
    home: LibraryHome,
    releases: List<BridgePhoneReleaseRow>,
) = ScreenScene {
    Covers {
        AndroidStorageReleases(selected = 0, onSelect = {}, onBack = {}) {
            AndroidReleaseList(
                home = home,
                count = releases.size,
                positions = releases::size,
                totalSize = releases.sumOf { it.totalSize.toLong() }.toULong(),
                row = releases::getOrNull,
                listState = rememberLazyListState(),
            )
        }
    }
}

/** The library's releases, one of them only on the device that [onlyOn] names. */
private fun releases(onlyOn: String) =
    listOf(
        release("Copper Sky", "Odile Fen", 388, BridgePhoneReleasePlace.Pinned),
        release("Driftwood", "Mara Quill", 301, BridgePhoneReleasePlace.Pinned),
        release("Ember Fields", "Mara Quill", 453, BridgePhoneReleasePlace.Pinned),
        release("Glass Harbor", "Ines Varga Trio", 356, BridgePhoneReleasePlace.InCloud),
        release("Late Arrivals", "The Cold Assassins", 344, BridgePhoneReleasePlace.Pinned),
        release("Low Tide Hours", "Mara Quill", 402, BridgePhoneReleasePlace.Pinned),
        release("Salt Meridian", "Odile Fen", 512, BridgePhoneReleasePlace.Pinned),
        release("Winter Kitchen", "Odile Fen", 331, BridgePhoneReleasePlace.OnAnotherDevice(BridgeOtherDevice.Active(onlyOn))),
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
