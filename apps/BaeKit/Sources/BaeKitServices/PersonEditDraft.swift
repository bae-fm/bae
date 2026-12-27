import BaeKit
import Foundation
import Observation
import os.log

private let logger = Logger.bae("PersonEditDraft")

/// The fields of a person's editor a source fills.
public enum PersonField: Hashable {
    case name
    case bio
    case links

    /// What a source with nothing for the field says in the field's menu.
    public var none: String {
        switch self {
        case .name:
            String(localized: "No name", table: "Person", bundle: .baeKit)
        case .bio: String(localized: "No bio", table: "Person", bundle: .baeKit)
        case .links:
            String(localized: "No links", table: "Person", bundle: .baeKit)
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
                bundle: .baeKit
            )
        case .bio:
            String(
                localized:
                    "bae cannot reach \(sources) offline, so the bio stays as it is.",
                table: "Person",
                bundle: .baeKit
            )
        case .links:
            String(
                localized:
                    "bae cannot reach \(sources) offline, so the links stay as they are.",
                table: "Person",
                bundle: .baeKit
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
@MainActor
@Observable
public final class PersonEditDraft {
    /// The name picked from a source.
    public var name: BridgeNameEdit?
    /// The bio picked in each language, by language tag.
    public var bios: [String: BridgeBioEdit] = [:]
    /// The addresses picked in each language, by language tag, with the
    /// source they came from.
    public var links: [String: BridgeLinksEdit] = [:]
    /// The new text of each renamed name, by its key.
    public private(set) var renamed: [String: String] = [:]
    public private(set) var removed: Set<String> = []
    public private(set) var added: [AddedName] = []

    public init() {}

    public func rename(_ key: String, to name: String) {
        renamed[key] = name
    }

    public func remove(_ key: String) {
        removed.insert(key)
    }

    public func add(_ name: String) {
        added.append(AddedName(text: name))
    }

    public func renameAdded(_ id: UUID, to name: String) {
        guard let index = added.firstIndex(where: { $0.id == id }) else {
            logger.warning("No added name \(id) to rename")
            return
        }
        added[index].text = name
    }

    public func removeAdded(_ id: UUID) {
        added.removeAll { $0.id == id }
    }

    /// The edit that saves the draft, or `nil` when the person changed
    /// nothing. Fields go as the person picked or typed them: core decides
    /// what each changes.
    public var edit: BridgePersonEdit? {
        edit(adding: nil)
    }

    /// Include a name still in the add field when Save was pressed.
    public func edit(adding pendingName: String?) -> BridgePersonEdit? {
        let addedNames = added.map(\.text) + (pendingName.map { [$0] } ?? [])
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
            name != nil || !changes.isEmpty || !addedNames.isEmpty
                || !texts.isEmpty
        else { return nil }
        return BridgePersonEdit(
            name: name,
            nameChanges: changes,
            addedNames: addedNames,
            texts: texts
        )
    }

    /// The source of the name field's value: the one the person picked, else
    /// the one the library stores with the name.
    public func nameSource(_ text: BridgePersonEditText?) -> BridgePersonSource?
    {
        name?.source ?? text?.nameSource
    }

    /// The source of the bio field's value in the language `text` shows.
    public func bioSource(_ text: BridgePersonEditText) -> BridgePersonSource? {
        bios[text.language]?.picked ?? text.bio?.source
    }

    /// The source of the links field's value in the language `text` shows.
    public func linksSource(_ text: BridgePersonEditText) -> BridgePersonSource?
    {
        links[text.language]?.source ?? text.linksSource
    }

    /// The page the data notice after the fields opens: the linked Discogs
    /// record's, while a field of the language `text` shows has a value from
    /// Discogs.
    public func discogsPage(beside text: BridgePersonEditText) -> URL? {
        let sources = [nameSource(text), bioSource(text), linksSource(text)]
        return sources.contains(.discogs) ? text.discogsPage : nil
    }

    /// Whether core takes the draft: it refuses a name with no words.
    public var isSavable: Bool {
        edit.map { bridgePersonEditIsSavable(edit: $0) } ?? true
    }
}
