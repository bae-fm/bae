package fm.bae.app.shots

import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.albumdetail.AndroidReleaseDetails
import org.junit.Test
import uniffi.bae_bridge.BridgeCatalog
import uniffi.bae_bridge.BridgeCreditsSection
import uniffi.bae_bridge.BridgeLinkSite
import uniffi.bae_bridge.BridgeReleaseDetails

/** The component shots of `AndroidReleaseDetails`, one for each row of its preview. */
class AndroidReleaseDetailsShots : BaeBoardShot() {
    @Test
    fun androidComponentReleaseDetailsResting() = component("android.component.release-details.resting") { Details(creditedDetails()) }

    @Test
    fun androidComponentReleaseDetailsSectionsLeftOut() =
        component("android.component.release-details.sections-left-out") {
            val details = creditedDetails()
            Details(
                details.copy(
                    head = details.head.copy(edition = null, catalogs = emptyList()),
                    creditSections =
                        listOf(
                            BridgeCreditsSection.Musicians(listOf(credit("Piano", "Juno Vale"))),
                            BridgeCreditsSection.Production(listOf(credit("Producer", "Ines Varga"))),
                        ),
                ),
            )
        }

    @Test
    fun androidComponentReleaseDetailsNoCredits() = component("android.component.release-details.no-credits") { Details(releaseDetails()) }
}

/** The block under the album page's last track, as wide as the screen. */
@Composable
private fun Details(details: BridgeReleaseDetails) =
    Covers {
        AndroidReleaseDetails(
            details = details,
            albumYear = 1992,
            positionColumnWidth = 40.dp,
            opens = noDetailsOpens,
            modifier = Modifier.width(412.dp),
            catalogName = { if (it == BridgeCatalog.DISCOGS) "Discogs" else "MusicBrainz" },
            catalogSite = { if (it == BridgeCatalog.DISCOGS) BridgeLinkSite.DISCOGS else BridgeLinkSite.MUSIC_BRAINZ },
            audioChannelsKey = { "core.audio.channels.stereo" },
        )
    }
