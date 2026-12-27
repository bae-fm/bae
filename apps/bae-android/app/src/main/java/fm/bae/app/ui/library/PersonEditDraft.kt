package fm.bae.app.ui.library

import android.net.Uri
import uniffi.bae_bridge_people.BridgeBioEdit
import uniffi.bae_bridge_people.BridgeLanguageTextEdit
import uniffi.bae_bridge_people.BridgeLinksEdit
import uniffi.bae_bridge_people.BridgeNameChange
import uniffi.bae_bridge_people.BridgeNameEdit
import uniffi.bae_bridge_people.BridgePersonEdit
import uniffi.bae_bridge_people.BridgePersonEditText
import uniffi.bae_bridge_people.BridgePersonSource
import uniffi.bae_bridge_shared.BridgeOtherName

/** The key of the first name the person added in this editor; the key of the next ends in its position. */
private const val ADDED_KEY = "added:"

/** A value the person picked from a source's menu, with the [source] it came from: a name, or a bio. */
class PickedText(
    val text: String,
    val source: BridgePersonSource,
)

/** The addresses the person picked from a source's menu for a language's links, with the [source] they came from. */
class PickedLinks(
    val urls: List<String>,
    val source: BridgePersonSource,
)

/** The source of the name field's value: the one [picked], else the one the library stores with the name. */
internal fun nameSource(
    text: BridgePersonEditText?,
    picked: PickedText?,
): BridgePersonSource? = picked?.source ?: text?.nameSource

/** The source of the bio field's value in the language [text] shows. */
internal fun bioSource(
    text: BridgePersonEditText?,
    picked: PickedText?,
): BridgePersonSource? = picked?.source ?: text?.bio?.source

/** The source of the links field's value in the language [text] shows. */
internal fun linksSource(
    text: BridgePersonEditText?,
    picked: PickedLinks?,
): BridgePersonSource? = picked?.source ?: text?.linksSource

/**
 * What the person changed in the editor so far: the name, bios and links picked from sources (the bio and links of
 * each language by its tag), other names renamed or removed by their key, names added, and the text typed in the field
 * that adds one. Save sends the changes as one edit.
 */
data class PersonEditDraft(
    val renamed: Map<String, String> = emptyMap(),
    val removed: Set<String> = emptySet(),
    val added: List<String?> = emptyList(),
    val adding: String = "",
    val name: PickedText? = null,
    val bios: Map<String, PickedText> = emptyMap(),
    val links: Map<String, PickedLinks> = emptyMap(),
) {
    fun pickName(picked: PickedText): PersonEditDraft = copy(name = picked)

    fun pickBio(
        language: String,
        picked: PickedText,
    ): PersonEditDraft = copy(bios = bios + (language to picked))

    fun pickLinks(
        language: String,
        picked: PickedLinks,
    ): PersonEditDraft = copy(links = links + (language to picked))

    /** The names the editor lists: [original] names the person has not removed, then the names added here. */
    fun names(original: List<BridgeOtherName>): List<BridgeOtherName> =
        original
            .filter { it.key !in removed }
            .map { BridgeOtherName(it.key, renamed[it.key] ?: it.name) } +
            added.mapIndexedNotNull { index, name -> name?.let { BridgeOtherName(ADDED_KEY + index, it) } }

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

    /**
     * The page Discogs' data notice after the fields opens: the linked Discogs record's, while a field of the language
     * [text] shows has a value from Discogs.
     */
    fun discogsPage(text: BridgePersonEditText): Uri? {
        val sources =
            listOf(
                nameSource(text, name),
                bioSource(text, bios[text.language]),
                linksSource(text, links[text.language]),
            )
        return text.discogsPage.takeIf { BridgePersonSource.DISCOGS in sources }
    }

    /** Move the text into the list when the adding field enables Add. */
    fun add(): PersonEditDraft = copy(added = added + adding.trim(), adding = "")

    /** Whether every listed name has words, which core needs to save it. */
    fun savable(original: List<BridgeOtherName>): Boolean = names(original).none { it.name.isBlank() }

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
        val texts =
            (bios.keys + links.keys).map { language ->
                BridgeLanguageTextEdit(
                    language = language,
                    bio = bios[language]?.let { BridgeBioEdit(text = it.text, picked = it.source) },
                    links = links[language]?.let { BridgeLinksEdit(urls = it.urls, source = it.source) },
                )
            }
        val nothingPicked = name == null && texts.isEmpty()
        if (changes.isEmpty() && names.isEmpty() && nothingPicked) return null
        return BridgePersonEdit(
            name = name?.let { BridgeNameEdit(name = it.text, source = it.source) },
            nameChanges = changes,
            addedNames = names,
            texts = texts,
        )
    }
}
