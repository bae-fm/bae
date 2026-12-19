package fm.bae.app.ui.settings

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import fm.bae.app.BaeLogger
import fm.bae.app.ErrorDisplays
import fm.bae.app.data.LiveValue
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.rememberKept
import fm.bae.app.ui.rememberScreenScope
import fm.bae.screensubscription.ScreenSubscription
import fm.bae.screensubscription.pulled
import kotlinx.coroutines.CoroutineScope
import uniffi.bae_bridge_settings.BridgeDeviceStorage
import uniffi.bae_bridge_settings.BridgeSettingsInterface

private val logger = BaeLogger("bae.DeviceStorageModel")

/**
 * What this phone keeps for the open library, as core measures it: the latest value, or that the last read
 * failed. Null before the first value; a failure replaces the value, and the next value replaces the failure.
 */
class DeviceStorageModel(
    private val settings: BridgeSettingsInterface,
    private val errors: ErrorDisplays,
    private val scope: CoroutineScope,
    private val kept: MutableState<LiveValue<BridgeDeviceStorage>?>,
) {
    val read: LiveValue<BridgeDeviceStorage>? get() = kept.value

    private var subscription: ScreenSubscription<BridgeDeviceStorage>? = null

    /** Follow what the phone keeps, replacing a subscription already running. */
    fun watch() {
        stop()
        subscription =
            ScreenSubscription(
                settings.subscribeDeviceStorage().let { pulled(it::next, it::cancel) },
                scope,
                onValue = { kept.value = LiveValue.Current(it) },
                onError = { error ->
                    logger.error("reading what this phone keeps failed", error)
                    // A cancelled read shows nothing and leaves the value as it was.
                    errors.display(error)?.let { kept.value = LiveValue.Failed(it) }
                },
            )
    }

    fun stop() {
        subscription?.stop()
        subscription = null
    }
}

/** A [DeviceStorageModel] following the library's measurement while the caller shows. */
@Composable
internal fun rememberDeviceStorageModel(session: OpenLibrary): DeviceStorageModel {
    val scope = rememberScreenScope()
    val kept = rememberKept(session) { mutableStateOf<LiveValue<BridgeDeviceStorage>?>(null) }
    val model = remember(session) { DeviceStorageModel(session.appHandle.settingsArea, session.errors, scope, kept) }
    DisposableEffect(model) {
        model.watch()
        onDispose { model.stop() }
    }
    return model
}
