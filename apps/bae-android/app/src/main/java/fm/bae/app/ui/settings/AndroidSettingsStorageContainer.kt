package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.LiveValue
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.navigation.LibraryDestination
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_settings.BridgeCacheLimitChoice
import uniffi.bae_bridge_settings.BridgeDeviceStorage

/** The dialog the Storage page has open over it. */
private enum class StorageDialog { KeepUpTo, DeleteBeforeReset }

/**
 * What this phone keeps for the open library, with Clear cache, Keep up to, Releases (which opens the release list),
 * Ask before unpinning and, while a reset's data is here, its deletion. It follows core's measurement while it shows.
 */
@Composable
fun AndroidSettingsStorageContainer(
    session: OpenLibrary,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    onPush: (LibraryDestination) -> Unit,
) {
    val model = rememberDeviceStorageModel(session)
    val title = stringResource(R.string.settings_storage)
    when (val read = model.read) {
        // Nothing has been measured yet.
        null -> {
            AndroidScreen(
                title = title,
                onBack = onBack,
                modifier = modifier.fillMaxSize().countsLayout("AndroidSettingsStorageContainer"),
            ) {}
        }

        is LiveValue.Failed -> {
            AndroidScreen(
                title = title,
                onBack = onBack,
                modifier = modifier.fillMaxSize().countsLayout("AndroidSettingsStorageContainer"),
            ) {
                AndroidNotice(read.error, modifier = Modifier.padding(ThemeSpace.edge))
            }
        }

        is LiveValue.Current -> {
            LoadedStorage(
                session = session,
                storage = read.value,
                onBack = onBack,
                onPush = onPush,
                modifier = modifier.countsLayout("AndroidSettingsStorageContainer"),
            )
        }
    }
}

@Composable
private fun LoadedStorage(
    session: OpenLibrary,
    storage: BridgeDeviceStorage,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    onPush: (LibraryDestination) -> Unit,
) {
    val config by session.configStore.config.collectAsState()
    val dialog = remember { mutableStateOf<StorageDialog?>(null) }
    AndroidSettingsStorage(
        modifier = modifier.countsLayout("LoadedStorage"),
        storage = storage,
        asksBeforeUnpinning = config.askBeforeUnpinning,
        onBack = onBack,
        onClearCache = { session.messages.perform("clear cache") { session.appHandle.settingsArea.clearCache() } },
        onKeepUpTo = { dialog.value = StorageDialog.KeepUpTo },
        onOpenReleases = { onPush(LibraryDestination.StorageReleases) },
        onAskBeforeUnpinning = { asks ->
            session.messages.perform("set ask before unpinning") {
                session.appHandle.settingsArea.setAskBeforeUnpinning(asks)
            }
        },
        onDeleteBeforeReset = { dialog.value = StorageDialog.DeleteBeforeReset },
    )
    StorageDialogs(session, dialog, storage)
}

/** The dialog the Storage page has open over it, if any; the page itself does not run when one opens or closes. */
@Composable
private fun StorageDialogs(
    session: OpenLibrary,
    dialog: MutableState<StorageDialog?>,
    storage: BridgeDeviceStorage,
) {
    val dismiss = { dialog.value = null }
    when (dialog.value) {
        StorageDialog.KeepUpTo -> {
            val choose: (BridgeCacheLimitChoice) -> Unit = { choice ->
                dialog.value = null
                session.messages.perform("set cache limit") { session.appHandle.settingsArea.setCacheLimit(choice) }
            }
            AndroidDialog(
                onDismissRequest = dismiss,
                parts = keepUpToParts(storage.cacheLimits, storage.cacheLimit.choice, choose, dismiss),
            )
        }

        StorageDialog.DeleteBeforeReset -> {
            // The data is gone once it is deleted, and the question with it.
            storage.beforeReset?.let { bytes ->
                val confirm = {
                    dialog.value = null
                    session.messages.perform("delete data from before the reset") {
                        session.appHandle.settingsArea.deleteDataFromBeforeReset()
                    }
                }
                AndroidDialog(
                    onDismissRequest = dismiss,
                    parts = deleteBeforeResetParts(bytes, confirm, dismiss),
                )
            }
        }

        null -> {}
    }
}
