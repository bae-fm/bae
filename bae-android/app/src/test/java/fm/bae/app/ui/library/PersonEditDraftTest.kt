package fm.bae.app.ui.library

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.bae_bridge.BridgeCreditName
import uniffi.bae_bridge.BridgeNameChange

class PersonEditDraftTest {
    private val original = listOf(BridgeCreditName("a", "J. Vale"), BridgeCreditName("b", "Juno V."))

    @Test
    fun untouchedDraftSavesNothing() {
        assertNull(PersonEditDraft().edit(original))
    }

    @Test
    fun renameRemoveAndAddMakeOneEdit() {
        val draft =
            PersonEditDraft()
                .rename("a", "J. V.")
                .remove("b")
                .typing("Juno")
                .add()
        val edit = draft.edit(original)!!
        assertEquals(1, edit.nameChanges.filterValues { it is BridgeNameChange.Rename }.size)
        assertTrue(edit.nameChanges["b"] is BridgeNameChange.Remove)
        assertEquals(listOf("Juno"), edit.addedNames)
        assertEquals(listOf("J. V."), draft.names(original).map { it.text }.take(1))
    }

    @Test
    fun renamingBackToTheOriginalChangesNothing() {
        assertNull(PersonEditDraft().rename("a", "J. V.").rename("a", "J. Vale").edit(original))
    }

    @Test
    fun anAddedNameCanBeRemovedAgain() {
        val draft = PersonEditDraft().typing("Juno").add()
        val key = draft.names(original).last().key
        assertNull(draft.remove(key).edit(original))
    }

    @Test
    fun aBlankNameCannotBeSaved() {
        assertTrue(!PersonEditDraft().rename("a", " ").savable(original))
    }
}
