package fm.bae.app.core

import android.content.Intent
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.data.TestImages
import fm.bae.app.session.AppSessionHolder
import fm.bae.app.session.OpenLibrary
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.robolectric.Shadows.shadowOf
import uniffi.bae_bridge_people.BridgeBioEdit
import uniffi.bae_bridge_people.BridgeLanguageTextEdit
import uniffi.bae_bridge_people.BridgeLinksEdit
import uniffi.bae_bridge_people.BridgePeopleList
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePersonEdit
import uniffi.bae_bridge_people.BridgePersonSource
import uniffi.bae_bridge_shared.BridgeLookupCatalog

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

/** Opens the page's ⋮ menu and chooses [item]. */
internal fun InAppRule.chooseOnPerson(item: String) {
    onNodeWithContentDescription("More").performClick()
    waitForIdle()
    onNodeWithText(item).performClick()
    waitForIdle()
}

private fun openSession(): OpenLibrary = checkNotNull(AppSessionHolder.currentSession()) { "the app has opened no library" }

/** The id of the artist named [name]. */
private fun artistId(name: String): String =
    runBlocking {
        openSession().appHandle.peopleArea.subscribeListView(BridgePeopleList.ArtistSearch(name), 0u, 0u).use {
            (it.next().rows as BridgePeopleListRows.ArtistSearch)
                .rows
                .single()
                .artist.personId
        }
    }

/**
 * Gives the artist [name] the other names [otherNames], the English bio [bio] and the English links [links] by the
 * editor's own write, then waits until the app has settled. A run's fixture can state none of these.
 */
internal fun InAppRule.describeArtist(
    name: String,
    otherNames: List<String> = emptyList(),
    bio: String? = null,
    links: List<String> = emptyList(),
) {
    val id = artistId(name)
    val text =
        BridgeLanguageTextEdit(
            language = "en",
            bio = bio?.let { BridgeBioEdit(text = it, picked = BridgePersonSource.WIKIPEDIA) },
            links = links.takeIf { it.isNotEmpty() }?.let { BridgeLinksEdit(urls = it, source = null) },
        )
    val edit =
        BridgePersonEdit(
            name = null,
            nameChanges = emptyMap(),
            addedNames = otherNames,
            texts = if (bio == null && links.isEmpty()) emptyList() else listOf(text),
        )
    runBlocking { openSession().appHandle.peopleArea.editPerson(id, edit) }
    awaitSync()
}

/** Keeps [count] pictures of the artist [name], the first of which is the main one, then waits until the app has settled. */
internal fun InAppRule.keepPictures(
    name: String,
    count: Int,
) {
    val id = artistId(name)
    runBlocking {
        repeat(count) { openSession().appHandle.peopleArea.keepPersonPicture(id, TestImages.jpeg(64, seed = it + 1), null) }
    }
    awaitSync()
}

/** Links the artist [name] to the MusicBrainz record [recordId] by the editor's own write, then waits until the app has settled. */
internal fun InAppRule.linkArtist(
    name: String,
    recordId: String,
) {
    val id = artistId(name)
    runBlocking {
        openSession().appHandle.peopleArea.linkPersonCatalogRecord(id, BridgeLookupCatalog.MUSIC_BRAINZ, recordId)
    }
    awaitSync()
}

/** The address of the page the app last asked another app to show, if it asked. */
internal fun InAppRule.openedAddress(): String? {
    val started = shadowOf(activity).nextStartedActivity ?: return null
    assertEquals(Intent.ACTION_VIEW, started.action)
    return started.dataString
}

/** Makes [tags] the library's languages, then waits until the app has settled. */
internal fun InAppRule.setLibraryLanguages(vararg tags: String) {
    runBlocking { openSession().appHandle.settings().setLibraryLanguages(tags.toList()) }
    awaitSync()
}
