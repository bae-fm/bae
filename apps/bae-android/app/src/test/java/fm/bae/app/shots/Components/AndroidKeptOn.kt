package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.settings.AndroidKeptOn
import fm.bae.app.ui.settings.KeptOnRow
import org.junit.Test
import uniffi.bae_bridge_sync.BridgeComputerRoute

/** The component shots of `AndroidKeptOn`, one for each row of its preview that the app shows. */
class AndroidKeptOnShots : BaeBoardShot() {
    @Test
    fun androidComponentKeptOnOnTheLocalNetwork() =
        component("android.component.kept-on.on-the-local-network") { KeptOn(BridgeComputerRoute.LOCAL_NETWORK) }

    @Test
    fun androidComponentKeptOnAwayFromHome() =
        component("android.component.kept-on.away-from-home") { KeptOn(BridgeComputerRoute.INTERNET) }

    @Test
    fun androidComponentKeptOnBareInACard() =
        component("android.component.kept-on.bare-in-a-card") {
            InsideScreenEdges(top = ThemeSpace.related) {
                AndroidCard {
                    AndroidRow(
                        title = stringResource(R.string.sync_status),
                        subtitle = "Synced",
                        tone = StatusTone.SUCCESS,
                    )
                    KeptOnRow(KeptLibrary.COMPUTER)
                }
            }
        }
}

@Composable
private fun KeptOn(route: BridgeComputerRoute) =
    InsideScreenEdges(top = ThemeSpace.related) { AndroidKeptOn(computer = KeptLibrary.COMPUTER, route = route) }
