package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.coreString
import fm.bae.app.playback.SidePausePrompt
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.playback.sidePauseParts
import org.junit.Test

/** The component shots of `AndroidSidePause`, one for each row of its preview. */
class AndroidSidePauseShots : BaeBoardShot() {
    @Test
    fun androidComponentSidePauseCountingDown() =
        component(
            "android.component.side-pause.counting-down",
        ) { SidePause(PreviewData.sidePausePrompt(ShotClock.moment(12))) }

    @Test
    fun androidComponentSidePausePaused() = component("android.component.side-pause.paused") { SidePause(side()) }

    @Test
    fun androidComponentSidePauseBoxCleared() =
        component("android.component.side-pause.box-cleared") { SidePause(side(), keepPausing = false) }

    @Test
    fun androidComponentSidePauseDisc() =
        component("android.component.side-pause.disc") { SidePause(PreviewData.discPausePrompt(ShotClock.moment(12))) }
}

private fun side() = PreviewData.sidePausePrompt()

/** The side-pause dialog for [wording], with its title and its countdown, when it has one. */
@Composable
private fun SidePause(
    wording: SidePausePrompt,
    keepPausing: Boolean = true,
) = DialogInCell(sidePauseDialogParts(wording, keepPausing))

/** The parts of the side-pause dialog for [wording]. */
@Composable
internal fun sidePauseDialogParts(
    wording: SidePausePrompt,
    keepPausing: Boolean = true,
): DialogParts {
    val context = LocalContext.current
    return sidePauseParts(
        title = wording.title(context),
        countdown = wording.prompt.countdown,
        keepPausingLabel = context.coreString(wording.keepPausingKey),
        keepPausing = keepPausing,
        onKeepPausingChange = {},
        onPlay = {},
        onClose = {},
    )
}
