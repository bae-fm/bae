import BaeKit
import SwiftUI

/// The fields of a person's editor a source fills.
enum PersonField: Hashable {
    case name
    case bio
    case links

    /// The field's label in the editor.
    var label: LocalizedStringKey {
        switch self {
        case .name: "Name"
        case .bio: "Bio"
        case .links: "Links"
        }
    }

    /// What a source with nothing for the field says in the field's menu.
    var none: LocalizedStringKey {
        switch self {
        case .name: "No name"
        case .bio: "No bio"
        case .links: "No links"
        }
    }

    /// The line a field's menu says about the sources core could not reach,
    /// naming them in `sources`.
    func offline(_ sources: String) -> String {
        switch self {
        case .name:
            String(
                localized:
                    "bae cannot reach \(sources) offline, so the name stays as it is."
            )
        case .bio:
            String(
                localized:
                    "bae cannot reach \(sources) offline, so the bio stays as it is."
            )
        case .links:
            String(
                localized:
                    "bae cannot reach \(sources) offline, so the links stay as they are."
            )
        }
    }

    /// The menu core hands over for the field.
    func menu(_ menus: BridgePersonSourceMenus) -> BridgeFieldMenu {
        switch self {
        case .name: menus.name
        case .bio: menus.bio
        case .links: menus.links
        }
    }
}

/// What the person has changed in a person's editor and not saved yet: the
/// name, bio and links they picked from a source, and the other names they
/// renamed, removed or added. A field the person did not touch has no entry
/// and stays as the library holds it.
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
    var added: [String] = []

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
                BridgeLanguageTextEdit(
                    language: tag,
                    bio: bios[tag],
                    links: links[tag]
                )
            }
        guard
            name != nil || !changes.isEmpty || !added.isEmpty || !texts.isEmpty
        else { return nil }
        return BridgePersonEdit(
            name: name,
            nameChanges: changes,
            addedNames: added,
            texts: texts
        )
    }
}
