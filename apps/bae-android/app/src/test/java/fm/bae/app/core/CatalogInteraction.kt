package fm.bae.app.core

import androidx.compose.ui.test.SemanticsMatcher
import fm.bae.app.BAND_RECORD
import fm.bae.app.CatalogTestApp
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.TestCatalogs

/**
 * An interaction test over [CatalogTestApp], whose catalogs the test answers. A catalog's answer arrives after the app
 * has settled on the wait for it, so an interaction that asks a catalog runs in [asks].
 */
abstract class CatalogInteraction : InteractionOnCore() {
    private val catalogs: TestCatalogs get() = (compose.activity.application as CatalogTestApp).catalogs

    /**
     * Does [action] while the catalogs answer nothing, waits until the app has settled on the wait, then has them
     * answer and waits until the screen shows [answer]. So the app does the same work in every run.
     */
    protected fun asks(
        answer: SemanticsMatcher,
        action: () -> Unit,
    ) {
        catalogs.hold()
        action()
        compose.waitForIdle()
        catalogs.release()
        compose.waitUntilShows(answer)
    }

    /** Opens the editor of [HARBOR_ARTIST], whom it first links to the record [BAND_RECORD] when [linked]. */
    protected fun openEditor(linked: Boolean) {
        compose.startOnTheBrowser()
        if (linked) compose.linkArtist(HARBOR_ARTIST, BAND_RECORD)
        compose.openArtistEditor(HARBOR_ARTIST)
    }
}
