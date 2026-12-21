package fm.bae.app.shots

import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.performTouchInput
import builds.shots.BoardShot
import fm.bae.app.BaeRobolectricTestRunner
import org.junit.runner.RunWith

/** A board's shot of bae: the real composable in [BaeShotLook], which each of bae's shots extends. */
@RunWith(BaeRobolectricTestRunner::class)
abstract class BaeBoardShot : BoardShot(BaeShotLook) {
    protected fun holdTrack(track: SemanticsMatcher) {
        val opensMenu = SemanticsMatcher.keyIsDefined(SemanticsActions.OnLongClick)
        compose.onNode(track and opensMenu).performTouchInput { longClick() }
    }

    protected fun holdTrack(title: String) = holdTrack(hasText(title))
}
