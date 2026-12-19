package fm.bae.app.core

import android.app.Application
import android.content.Intent
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasClickAction
import androidx.test.core.app.ApplicationProvider
import fm.bae.app.fakecore.BrowseLibrary
import org.junit.Assert.assertEquals
import org.robolectric.Shadows.shadowOf

/** An interaction with a person page over the state the test supplies. */
abstract class PersonInteraction : InteractionOnFake() {
    internal val people get() = handle.people()
    internal val peoplePages get() = checkNotNull(people.personPages)

    internal fun openBrowseLibrary() = openLibrary(fm.bae.app.NEWEST_ALBUM)

    internal fun personId(name: String) = BrowseLibrary.personId(name)
}

/** Shows the artists, from the albums the library opens on. */
internal fun InAppRule.showArtists() = chooseView("Albums", "Artists")

/** Opens the page of [name] from the artists list. */
internal fun InAppRule.openArtist(name: String) {
    showArtists()
    clickText(name)
}

/** Opens the page of [name] from the composers list. */
internal fun InAppRule.openComposer(name: String) {
    chooseView("Albums", "Composers")
    clickText(name)
}

/** A picture's tile: a control with a tap and no role. */
internal val pictureTile = hasClickAction() and SemanticsMatcher.keyNotDefined(SemanticsProperties.Role)

/** Opens the editor of the artist [name] from their page. */
internal fun InAppRule.openArtistEditor(name: String) {
    openArtist(name)
    chooseOnPerson("Edit…")
}

/** Opens the person page's More menu and chooses [item]. */
internal fun InAppRule.chooseOnPerson(item: String) = chooseFromMoreMenu(item)

/** What the app says where a person tapped a link that no app opens. */
internal const val NO_APP = "No app on this device opened the page."

/** From now on no app on the device opens a web address: starting one throws, as on a device with no browser. */
internal fun InAppRule.refuseToOpenPages() {
    shadowOf(ApplicationProvider.getApplicationContext<Application>()).checkActivities(true)
}

/** The address of the page the app last asked another app to show, if it asked. */
internal fun InAppRule.openedAddress(): String? {
    val started = shadowOf(activity).nextStartedActivity ?: return null
    assertEquals(Intent.ACTION_VIEW, started.action)
    return started.dataString
}
