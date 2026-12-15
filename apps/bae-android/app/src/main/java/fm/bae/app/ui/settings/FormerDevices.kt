package fm.bae.app.ui.settings

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.components.AndroidDisclosure
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_settings.BridgeFormerDevice
import uniffi.bae_bridge_shared.BridgeFormerDeviceState

/**
 * A person's removed and replaced devices behind a card row that expands them
 * into rows of the same card, closed at first. They no longer have access, so
 * they offer no actions. [count] is the number of former devices that the member's query counts.
 */
@Composable
fun FormerDevices(
    devices: List<BridgeFormerDevice>,
    count: UInt,
) {
    var expanded by rememberSaveable { mutableStateOf(false) }
    AndroidDisclosure(
        label = pluralStringResource(R.plurals.members_former_devices, count.toInt(), count.toInt()),
        open = expanded,
        onToggle = { expanded = !expanded },
        modifier = Modifier.countsLayout("FormerDevices"),
    ) {
        devices.forEach { device ->
            AndroidRow(title = device.name, subtitle = stringResource(device.state.labelRes()))
        }
    }
}

private fun BridgeFormerDeviceState.labelRes(): Int =
    when (this) {
        BridgeFormerDeviceState.REMOVED -> R.string.device_state_removed
        BridgeFormerDeviceState.REPLACED -> R.string.device_state_replaced
    }
