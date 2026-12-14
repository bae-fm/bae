package fm.bae.app

import uniffi.bae_bridge_playback.BridgePlaybackErrorReason
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_sync.BridgeSyncRetryOutcome

/** Error lines for tests without the native catalog: each names the failure it shows. */
internal object NoErrorDisplays : ErrorDisplays {
    override fun display(reason: BridgePlaybackErrorReason) =
        DisplayError("playback failed", (reason as? BridgePlaybackErrorReason.Diagnostic)?.error?.diagnosticDetail)

    override fun display(error: BridgeException) = DisplayError("failed", error.diagnosticDetail)

    override fun display(outcome: BridgeSyncRetryOutcome) =
        when (outcome) {
            is BridgeSyncRetryOutcome.Synced -> null
            is BridgeSyncRetryOutcome.Failed -> display(outcome.error)
            else -> DisplayError("not synced")
        }

    override fun display(outcome: BridgePlayOutcome) =
        when (outcome) {
            BridgePlayOutcome.Playing -> null
            else -> DisplayError("not everything played")
        }
}
