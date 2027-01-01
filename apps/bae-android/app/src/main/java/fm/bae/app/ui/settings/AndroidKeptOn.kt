package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidSection
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_sync.BridgeComputerRoute

/** The [computer] that keeps the library, by its name, over how this device reaches it. */
@Composable
fun AndroidKeptOn(
    computer: String,
    route: BridgeComputerRoute,
) {
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        modifier = Modifier.countsLayout("AndroidKeptOn"),
    ) {
        AndroidSection(text = stringResource(R.string.kept_on_computer, computer))
        AndroidCard {
            AndroidRow(
                title = stringResource(R.string.sync_connection),
                subtitle =
                    stringResource(
                        when (route) {
                            BridgeComputerRoute.LOCAL_NETWORK -> R.string.sync_connection_local
                            BridgeComputerRoute.INTERNET -> R.string.sync_connection_internet
                        },
                    ),
            )
        }
    }
}

/** The one row that names the [computer] that keeps a library, among the rows of its details. */
@Composable
fun KeptOnRow(computer: String) {
    AndroidRow(
        title = stringResource(R.string.settings_kept_on),
        subtitle = computer,
        modifier = Modifier.countsLayout("KeptOnRow"),
    )
}
