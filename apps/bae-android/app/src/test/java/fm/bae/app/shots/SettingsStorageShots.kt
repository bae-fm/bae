package fm.bae.app.shots

import androidx.compose.runtime.Composable
import fm.bae.app.BridgeFixtures
import fm.bae.app.data.RunningDeletion
import fm.bae.app.ui.settings.AndroidSettingsStorage
import fm.bae.app.ui.settings.deleteBeforeResetParts
import fm.bae.fastvalues.LatestStream
import fm.bae.fastvalues.only
import org.junit.Test
import uniffi.bae_bridge_settings.BridgeDeviceStorage

/** The shots of the ready android.settings.storage.* boards: what the phone keeps, and what a reset left. */
class SettingsStorageShots : BaeBoardShot() {
    /** The Storage page with pinned releases, cache and the library's records. */
    @Test
    fun androidSettingsStorage() = shot("android.settings.storage") { ScreenScene { Storage(BridgeFixtures.deviceStorage()) } }

    /** The Storage page while a reset's data is still here, with its deletion under its own heading. */
    @Test
    fun androidSettingsStorageFromBeforeReset() = shot("android.settings.storage.from-before-reset") { ScreenScene { Storage(afterReset) } }

    /** The Storage page while the deletion of a reset's data runs: its row is off, with a ring 60 percent full. */
    @Test
    fun androidSettingsStorageDeletingBeforeReset() =
        shot("android.settings.storage.deleting-before-reset") {
            ScreenScene {
                Storage(
                    BridgeFixtures.deviceStorage(),
                    deleting = { RunningDeletion(540_000_000uL, LatestStream.beforeResetDeletion(0.6).only) },
                )
            }
        }

    /** The question before deleting what the reset left, over the page. */
    @Test
    fun androidSettingsStorageDeleteFromBeforeReset() =
        shot("android.settings.storage.delete-from-before-reset") {
            InPlaceDialogScene(
                behind = { Storage(afterReset) },
                dialog = { deleteBeforeResetParts(checkNotNull(afterReset.beforeReset), onConfirm = {}, onDismiss = {}) },
            )
        }
}

private val afterReset = BridgeFixtures.deviceStorage(beforeReset = 540_000_000uL)

@Composable
private fun Storage(
    storage: BridgeDeviceStorage,
    deleting: () -> RunningDeletion? = { null },
) = AndroidSettingsStorage(
    storage = storage,
    deleting = deleting,
    asksBeforeUnpinning = true,
    onBack = {},
    onClearCache = {},
    onKeepUpTo = {},
    onOpenReleases = {},
    onAskBeforeUnpinning = {},
    onDeleteBeforeReset = {},
)
