package fm.bae.fastvalues

import kotlinx.coroutines.CoroutineScope
import uniffi.bae_bridge.BridgeClosingProgress
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge_shared.BridgeBootstrapStep
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeOpenProgress
import uniffi.bae_bridge_shared.BridgeSetupProgress
import uniffi.bae_bridge_shared.BridgeStorageSetupProgress
import uniffi.bae_bridge_sync.BridgeStorageSetupRun
import uniffi.bae_bridge_sync.BridgeStorageSetupStream

// The feeds of the steps a library's open, close and setup run, which fill a
// LatestStream as LatestValues.kt's feeds do.

internal fun BridgeStorageSetupStream.pulls() = FastPulls({ next().map { it.key to it.value } }, ::cancel)

/** Fill with the steps of the open [opening] is handed to. */
@JvmName("feedOpenProgress")
fun LatestStream<BridgeOpenProgress>.feed(
    opening: BridgeLibraryOpening,
    scope: CoroutineScope,
    reportBug: (BridgeException) -> Unit,
): LatestFeed = fed(scope, reportBug) { opening.feedOpenSteps().pulls() }

/** Fill with the steps of the close [closing] is handed to. */
@JvmName("feedClosingSteps")
fun LatestStream<BridgeClosingProgress>.feed(
    closing: BridgeLibraryClosing,
    scope: CoroutineScope,
    reportBug: (BridgeException) -> Unit,
): LatestFeed = fed(scope, reportBug) { closing.feedClosingSteps().pulls() }

/** Fill with the steps of the setup call [setup] is handed to. */
@JvmName("feedSetupProgress")
fun LatestStream<BridgeSetupProgress>.feed(
    setup: BridgeLibrarySetup,
    scope: CoroutineScope,
    reportBug: (BridgeException) -> Unit,
): LatestFeed = fed(scope, reportBug) { setup.feedSetupSteps().pulls() }

/** Fill with the steps of the storage setup [setup] is handed to. */
@JvmName("feedStorageSetupProgress")
fun LatestStream<BridgeStorageSetupProgress>.feed(
    setup: BridgeStorageSetupRun,
    scope: CoroutineScope,
    reportBug: (BridgeException) -> Unit,
): LatestFeed = fed(scope, reportBug) { setup.feedSetupSteps().pulls() }

/** Fill with the counted steps of the restore, join or reset [setup] is handed to. */
@JvmName("feedBootstrapSteps")
fun LatestStream<BridgeBootstrapStep>.feed(
    setup: BridgeLibrarySetup,
    scope: CoroutineScope,
    reportBug: (BridgeException) -> Unit,
): LatestFeed = fed(scope, reportBug) { setup.feedSetupSteps().pulls() }
