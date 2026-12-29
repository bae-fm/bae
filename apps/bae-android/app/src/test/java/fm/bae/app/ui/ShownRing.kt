package fm.bae.app.ui

import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteractionsProvider
import fm.bae.app.ui.components.RingState
import fm.bae.app.ui.components.RingStateKey

/** What the one progress ring on screen shows, while one is there. */
internal fun SemanticsNodeInteractionsProvider.ring(): RingState? =
    onAllNodes(SemanticsMatcher.keyIsDefined(RingStateKey), useUnmergedTree = true)
        .fetchSemanticsNodes()
        .singleOrNull()
        ?.config
        ?.get(RingStateKey)
