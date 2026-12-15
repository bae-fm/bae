package fm.bae.app.shots

import androidx.compose.ui.unit.dp
import fm.bae.app.ui.components.AndroidTrackLead
import fm.bae.app.ui.components.TrackLead
import fm.bae.app.ui.components.TrackMark
import org.junit.Test

/** The component shots of `AndroidTrackLead`, one for each row of its preview. */
class AndroidTrackLeadShots : BaeBoardShot() {
    @Test
    fun androidComponentTrackLeadNumber() =
        component("android.component.track-lead.number") {
            AndroidTrackLead(TrackLead.Position("4", 24.dp), mark = TrackMark.NONE)
        }

    @Test
    fun androidComponentTrackLeadCurrent() =
        component("android.component.track-lead.current") {
            AndroidTrackLead(TrackLead.Position("4", 24.dp), mark = TrackMark.CURRENT)
        }

    @Test
    fun androidComponentTrackLeadPlaying() =
        component("android.component.track-lead.playing") {
            AndroidTrackLead(TrackLead.Position("4", 24.dp), mark = TrackMark.PLAYING)
        }

    @Test
    fun androidComponentTrackLeadTime() =
        component("android.component.track-lead.time") {
            AndroidTrackLead(TrackLead.Time("9:41 PM"), mark = TrackMark.NONE)
        }
}
