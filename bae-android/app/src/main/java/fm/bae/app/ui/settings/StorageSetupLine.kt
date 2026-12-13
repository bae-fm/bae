package fm.bae.app.ui.settings

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.coreString
import fm.bae.app.ui.components.AndroidProgress
import fm.bae.app.ui.work.countsLayout
import fm.bae.fastvalues.LatestSource
import uniffi.bae_bridge_shared.BridgeStorageSetupProgress

/**
 * The step a storage setup runs over its bar, drawn from [steps] each display
 * frame: counted for loading's steps, moving without a count for a step of
 * one unit. Nothing while the setup runs no step.
 */
@Composable
internal fun StorageSetupLine(steps: LatestSource<BridgeStorageSetupProgress>) {
    val context = LocalContext.current
    AndroidProgress(
        steps = steps,
        stepKey = { it.key },
        title = { context.coreString(it) },
        fraction = { it.fraction },
        modifier = Modifier.countsLayout("StorageSetupLine"),
    ) {}
}
