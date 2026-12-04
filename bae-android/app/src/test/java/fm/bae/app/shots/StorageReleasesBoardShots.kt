package fm.bae.app.shots

import fm.bae.app.creditLineNamed
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.settings.AndroidStorageReleases
import fm.bae.app.ui.settings.ReleasesShown
import org.junit.Test
import uniffi.bae_bridge.BridgePhoneReleaseCounts
import uniffi.bae_bridge.BridgePhoneReleasePlace
import uniffi.bae_bridge.BridgePhoneReleaseRow

/** The shot of the android.storage.releases board: the Releases page under Storage, with every release listed. */
class StorageReleasesBoardShots : BaeBoardShot() {
    @Test
    fun androidStorageReleases() =
        shot("android.storage.releases") {
            ScreenScene {
                AndroidStorageReleases(
                    selected = 0,
                    onSelect = {},
                    onBack = {},
                    shown =
                        ReleasesShown.Loaded(
                            releases,
                            BridgePhoneReleaseCounts(
                                releases = 8UL,
                                totalSize =
                                    releases
                                        .sumOf {
                                            it.totalSize.toLong()
                                        }.toULong(),
                            ),
                        ),
                )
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
