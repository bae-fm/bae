import Foundation

/// The fields of a person's editor a source fills.
public enum PersonField: Hashable {
    case name
    case bio
    case links

    /// What a source with nothing for the field says in the field's menu.
    public var none: String {
        switch self {
        case .name:
            String(localized: "No name", table: "Person", bundle: .module)
        case .bio: String(localized: "No bio", table: "Person", bundle: .module)
        case .links:
            String(localized: "No links", table: "Person", bundle: .module)
        }
    }

    /// The line a field's menu says about the sources core could not reach,
    /// naming them in `sources`.
    public func offline(_ sources: String) -> String {
        switch self {
        case .name:
            String(
                localized:
                    "bae cannot reach \(sources) offline, so the name stays as it is.",
                table: "Person",
                bundle: .module
            )
        case .bio:
            String(
                localized:
                    "bae cannot reach \(sources) offline, so the bio stays as it is.",
                table: "Person",
                bundle: .module
            )
        case .links:
            String(
                localized:
                    "bae cannot reach \(sources) offline, so the links stay as they are.",
                table: "Person",
                bundle: .module
            )
        }
    }
}

/// A name the person adds to the person's other names, which the editor's
/// field edits until Save.
public struct AddedName: Identifiable, Equatable {
    public let id = UUID()
    public var text: String

    public init(text: String) {
        self.text = text
    }
}

/// What the person has changed in a person's editor and not saved yet: the
/// name, bio and links they picked from a source, and the other names they
/// renamed, removed or added. A field the person did not touch has no entry
/// and stays as the library holds it.
public struct PersonEditDraft: Equatable {
    /// The name picked from a source.
    public var name: BridgeNameEdit?
    /// The bio picked in each language, by language tag.
    public var bios: [String: BridgeBioEdit] = [:]
    /// The addresses picked in each language, by language tag, with the
    /// source they came from.
    public var links: [String: BridgeLinksEdit] = [:]
    /// The new text of each renamed name, by its key.
    public var renamed: [String: String] = [:]
    public var removed: Set<String> = []
    public var added: [AddedName] = []

    public init() {}

    /// The edit that saves the draft, or `nil` when the person changed
    /// nothing. Fields go as the person picked or typed them: core decides
    /// what each changes.
    public var edit: BridgePersonEdit? {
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
            addedNames: added.map(\.text),
            texts: texts
        )
    }

    /// Whether every name the editor lists has words, which core needs to
    /// save it. `stored` are the names the person's credits print.
    public func isSavable(storedNames stored: [BridgeCreditName]) -> Bool {
        let stored = stored.filter { !removed.contains($0.key) }
            .map { renamed[$0.key] ?? $0.name }
        return (stored + added.map(\.text))
            .allSatisfy {
                !$0.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            }
    }
}
