package fm.bae.app.ui.library

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.bae_bridge_people.BridgeNameChange
import uniffi.bae_bridge_shared.BridgeOtherName

class PersonEditDraftTest {
    private val original = listOf(BridgeOtherName("a", "J. Vale"), BridgeOtherName("b", "Juno V."))

    @Test
    fun untouchedDraftSavesNothing() {
        assertNull(PersonEditDraft().edit())
    }

    @Test
    fun renameRemoveAndAddMakeOneEdit() {
        val draft =
            PersonEditDraft()
                .rename("a", "J. V.")
                .remove("b")
                .typing("Juno")
                .add()
        val edit = draft.edit()!!
        assertEquals(1, edit.nameChanges.filterValues { it is BridgeNameChange.Rename }.size)
        assertTrue(edit.nameChanges["b"] is BridgeNameChange.Remove)
        assertEquals(listOf("Juno"), edit.addedNames)
        assertEquals(listOf("J. V."), draft.names(original).map { it.name }.take(1))
    }

    @Test
    fun anAddedNameCanBeRemovedAgain() {
        val draft = PersonEditDraft().typing("Juno").add()
        val key = draft.names(original).last().key
        assertNull(draft.remove(key).edit())
    }

    @Test
    fun aBlankNameCannotBeSaved() {
        assertTrue(!PersonEditDraft().rename("a", " ").savable(original))
    }
}
