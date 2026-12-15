package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import fm.bae.app.PARTS_COMPOSER
import fm.bae.app.SUITE

/** Opens the page of [SUITE] from the page of [PARTS_COMPOSER]. */
internal fun InAppRule.openSuite() {
    openComposer(PARTS_COMPOSER)
    clickText(SUITE)
}

/** The person's Back on a page, by the button in its bar. */
internal fun InAppRule.tapBack() {
    onNodeWithContentDescription("Back", substring = true).performClick()
}

/** Fails unless a page's bar offers a way back that names [list]. */
internal fun InAppRule.assertBackTo(list: String) {
    onNode(hasContentDescription("Back to $list")).assertIsDisplayed()
}
