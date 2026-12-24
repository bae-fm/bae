package fm.bae.app.ui.settings

import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import uniffi.bae_bridge_playback.BridgePlaybackErrorReason
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_sync.BridgeSyncRetryOutcome

/** Nothing a scene does fails, so no failure shows. */
object NothingFails : ErrorDisplays {
    override fun display(reason: BridgePlaybackErrorReason): DisplayError = error("no playback failure shows here")

    override fun display(error: BridgeException): DisplayError? = null

    override fun display(outcome: BridgeSyncRetryOutcome): DisplayError? = null

    override fun display(outcome: BridgePlayOutcome): DisplayError? = null
}
