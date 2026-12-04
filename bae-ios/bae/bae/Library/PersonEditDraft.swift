import BaeKit
import SwiftUI

/// The fields of a person's editor a source fills.
enum PersonField: Hashable {
    case name
    case bio
    case links

    /// What a source with nothing for the field says in the field's menu.
    var none: String {
        switch self {
        case .name: String(localized: "No name")
        case .bio: String(localized: "No bio")
        case .links: String(localized: "No links")
        }
    }

    /// The line a field's menu says about the sources core could not reach,
    /// naming them in `sources`.
    func offline(_ sources: String) -> String {
        switch self {
        case .name:
            String(localized: "bae can’t reach \(sources) offline, so the name stays as it is.")
        case .bio:
            String(localized: "bae can’t reach \(sources) offline, so the bio stays as it is.")
        case .links:
            String(localized: "bae can’t reach \(sources) offline, so the links stay as they are.")
        }
    }
}

/// A name the person adds to the person's other names, which the editor's
/// field edits until Save.
struct AddedName: Identifiable, Equatable {
    let id = UUID()
    var text: String
}

/// What the person has changed in a person's editor and not saved yet: the
/// name, bio and links they picked from a source, and the other names they
/// renamed, removed, added or typed and have not added yet. A field the
/// person did not touch has no entry and stays as the library holds it.
struct PersonEditDraft: Equatable {
    /// The name picked from a source.
    var name: BridgeNameEdit?
    /// The bio picked in each language, by language tag.
    var bios: [String: BridgeBioEdit] = [:]
    /// The addresses picked in each language, by language tag, with the
    /// source they came from.
    var links: [String: BridgeLinksEdit] = [:]
    /// The new text of each renamed name, by its key.
    var renamed: [String: String] = [:]
    var removed: Set<String> = []
    var added: [AddedName] = []
    /// The text in the field that adds a name.
    var typed = ""

    /// Whether every name the editor lists has words, which core needs to
    /// save it. `stored` are the names the person's credits print.
    func isSavable(storedNames stored: [BridgeCreditName]) -> Bool {
        let stored = stored.filter { !removed.contains($0.key) }
            .map { renamed[$0.key] ?? $0.name }
        return (stored + added.map(\.text))
            .allSatisfy {
                !$0.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            }
    }

    /// The edit that saves the draft, or `nil` when the person changed
    /// nothing. Fields go as the person picked or typed them: core decides
    /// what each changes.
    var edit: BridgePersonEdit? {
        var changes: [String: BridgeNameChange] = [:]
        for (key, name) in renamed where !removed.contains(key) {
            changes[key] = .rename(name: name)
        }
        for key in removed { changes[key] = .remove }
        let texts = Set(bios.keys).union(links.keys).sorted()
            .map { tag in
                BridgeLanguageTextEdit(language: tag, bio: bios[tag], links: links[tag])
            }
        let pending = typed.trimmingCharacters(in: .whitespacesAndNewlines)
        let names = added.map(\.text) + (pending.isEmpty ? [] : [pending])
        guard name != nil || !changes.isEmpty || !names.isEmpty || !texts.isEmpty else {
            return nil
        }
        return BridgePersonEdit(
            name: name,
            nameChanges: changes,
            addedNames: names,
            texts: texts
        )
    }
}
