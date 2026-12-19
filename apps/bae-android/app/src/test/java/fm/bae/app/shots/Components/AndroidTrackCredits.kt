package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.credits.AndroidTrackCredits
import org.junit.Test

/** The component shots of `AndroidTrackCredits`, one for each row of its preview: the sheet of track 4, in a 640-high cell. */
class AndroidTrackCreditsShots : BaeBoardShot() {
    @Test
    fun androidComponentTrackCreditsWorkMusiciansAndProduction() =
        component("android.component.track-credits.work-musicians-and-production") { Credits(withWork = true) }

    @Test
    fun androidComponentTrackCreditsNoWork() = component("android.component.track-credits.no-work") { Credits(withWork = false) }
}

@Composable
private fun Credits(withWork: Boolean) {
    val credits = trackCreditsOf("trk-4", "Low Tide Hours", "4", withWork)
    Covers {
        Box(modifier = Modifier.height(640.dp)) {
            SheetOverScrim(AndroidSheetHeading(credits.title, stringResource(R.string.track_one, credits.positionText)), top = 60.dp) {
                AndroidTrackCredits(credits, noDetailsOpens)
            }
        }
    }
}
