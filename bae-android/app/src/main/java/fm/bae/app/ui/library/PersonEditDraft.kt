package fm.bae.app.ui.library

import uniffi.bae_bridge.BridgeCreditName
import uniffi.bae_bridge.BridgeNameChange
import uniffi.bae_bridge.BridgePersonEdit

/** The key of the first name the person added in this editor; the key of the next ends in its position. */
private const val ADDED_KEY = "added:"

/**
 * What the person changed in the editor's other names so far: names renamed or removed by their key, names added, and
 * the text typed in the field that adds one. Save sends the changes as one edit.
 */
internal data class PersonEditDraft(
    val renamed: Map<String, String> = emptyMap(),
    val removed: Set<String> = emptySet(),
    val added: List<String?> = emptyList(),
    val adding: String = "",
) {
    /** The names the editor lists: [original] names the person has not removed, then the names added here. */
    fun names(original: List<BridgeCreditName>): List<BridgeCreditName> =
        original
            .filter { it.key !in removed }
            .map { BridgeCreditName(it.key, renamed[it.key] ?: it.name) } +
            added.mapIndexedNotNull { index, name -> name?.let { BridgeCreditName(ADDED_KEY + index, it) } }

    fun rename(
        key: String,
        text: String,
    ): PersonEditDraft =
        if (key.startsWith(ADDED_KEY)) {
            val index = key.removePrefix(ADDED_KEY).toInt()
            copy(added = added.mapIndexed { at, name -> if (at == index) text else name })
        } else {
            copy(renamed = renamed + (key to text))
        }

    fun remove(key: String): PersonEditDraft =
        if (key.startsWith(ADDED_KEY)) {
            val index = key.removePrefix(ADDED_KEY).toInt()
            copy(added = added.mapIndexed { at, name -> if (at == index) null else name })
        } else {
            copy(removed = removed + key)
        }

    fun typing(text: String): PersonEditDraft = copy(adding = text)

    /** Move the text typed in the adding field into the list of names. */
    fun add(): PersonEditDraft = if (adding.isBlank()) this else copy(added = added + adding.trim(), adding = "")

    /** Whether every listed name has words, which core needs to save it. */
    fun savable(original: List<BridgeCreditName>): Boolean = names(original).none { it.name.isBlank() }

    /**
     * The edit that saves the draft, or none when the person changed nothing. It names each renamed name as typed;
     * core keeps a name that still equals its stored name as it is.
     */
    fun edit(): BridgePersonEdit? {
        val changes =
            buildMap<String, BridgeNameChange> {
                renamed.forEach { (key, text) -> if (key !in removed) put(key, BridgeNameChange.Rename(text)) }
                removed.forEach { put(it, BridgeNameChange.Remove) }
            }
        val names = (added.filterNotNull() + adding.trim()).filter { it.isNotBlank() }
        if (changes.isEmpty() && names.isEmpty()) return null
        return BridgePersonEdit(
            name = null,
            nameSource = null,
            nameChanges = changes,
            addedNames = names,
            texts = emptyList(),
        )
    }
}
