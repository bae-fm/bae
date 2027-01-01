package fm.bae.app

import uniffi.bae_bridge.BridgeDeviceReset
import uniffi.bae_bridge_shared.BridgeResetWords
import uniffi.bae_bridge_shared.BridgeStoredAt

/**
 * A device reset ready to confirm, which loads the library [from] where it is stored and says [words], and the `Core`
 * table key of the warning the person accepts first.
 */
data class PreparedReset(
    val reset: BridgeDeviceReset,
    val from: BridgeStoredAt,
    val words: BridgeResetWords,
    val warningKey: String,
)
