package fm.bae.app.core

import fm.bae.app.HARBOR_ARTIST

/** A person editor whose catalog responses come from the fake core. */
abstract class CatalogInteraction : PersonInteraction() {
    protected fun openEditor(linked: Boolean) {
        openBrowseLibrary()
        if (linked) peoplePages.seedLink(personId(HARBOR_ARTIST))
        compose.openArtistEditor(HARBOR_ARTIST)
    }
}
