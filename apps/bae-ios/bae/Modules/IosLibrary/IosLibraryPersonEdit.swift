import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("IosLibraryPersonEdit")

/// The editor of a person, which Edit… opens over the page: their pictures,
/// name, the bio and links of one library language, other names and linked
/// records. Each field's menu takes a value from a source. Cancel leaves with
/// no change; Save writes the person's changes in one edit and leaves.
/// Pictures write as the person adds them.
struct IosLibraryPersonEdit: View {
    @CountsBody(IosLibraryPersonEdit.self)
    private var countsBody

    let head: BridgePersonHead

    @Environment(PersonEditorReads.self)
    private var reads
    @Environment(PersonWrites.self)
    private var writes
    @Environment(PersonSources.self)
    private var sources
    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.commandCount)
    private var commandCount
    @Environment(\.openURL)
    private var openURL
    @Environment(\.dismiss)
    private var dismiss

    @State
    private var draft = PersonEditDraft()
    /// The library language the person picked; core's first until they do.
    @State
    private var language: String?
    @State
    private var openField: PersonField?
    @State
    private var menus = AsyncSubscriptionReader<BridgePersonSourceMenus>()
    /// The text in the field that adds an other name.
    @State
    private var typed = ""
    /// The sheet over the editor, if one is open.
    @State
    private var presented: Presented?

    /// A sheet the editor opens over itself.
    private enum Presented: Hashable, Identifiable {
        case pictures
        case link(BridgeLookupCatalog)

        var id: Self { self }
    }

    /// The editor of the person whose page header is `head`; `language` and
    /// `openField` set where the person has got to, for a shot.
    init(head: BridgePersonHead, language: String? = nil, openField: PersonField? = nil) {
        self.head = head
        self._language = State(initialValue: language)
        self._openField = State(initialValue: openField)
    }

    var body: some View {
        LiveReadContainer(key: head.personId, open: { reads.pictures(head.personId) }) {
            pictures,
            retryPictures in
            DetailReadContainer(
                id: BridgePersonEditTextRequest(personId: head.personId, language: language),
                open: reads.editText
            ) { text, retryText in
                IosSheet(
                    Text("Edit"),
                    end: .action(
                        Text("Save"),
                        off: !draft.isSavable
                    ) { save() }
                ) {
                    ScrollView {
                        content(pictures: pictures, text: text) {
                            retryPictures()
                            retryText()
                        }
                    }
                }
                .readTask(
                    id: MenuAsk(isOpen: openField != nil, language: text.value?.language),
                    reads: openField != nil && text.value != nil
                ) {
                    askSources(language: text.value?.language)
                }
            }
        }
        .onDisappear { menus.close() }
        .onCovered { menus.suspend() }
        .environmentSheet(item: $presented) { sheet in
            switch sheet {
            case .pictures:
                IosLibraryPersonPictures(personId: head.personId)
            case .link(let catalog):
                PersonLinkSheet(personId: head.personId, personName: head.name, catalog: catalog)
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func content(
        pictures: LiveReadState<BridgePersonPictures>,
        text: DetailReadState<BridgePersonEditText>,
        retry: @escaping () -> Void
    ) -> some View {
        if let failure = pictures.failure ?? text.failure {
            DetailReadFailure(
                title: Text("Could not load this person"),
                error: failure,
                retry: retry
            )
        }
        else {
            IosEditForm {
                IosEditSection(Text("Pictures"))
                IosKeptPictures(
                    pictures: pictures.value?.pictures,
                    browse: { presented = .pictures },
                    add: { AddPictureButton(personId: head.personId) }
                )
                fields(text.value)
                IosEditSection(Text("Other names"))
                otherNames
                IosEditSection(Text("Linked to"))
                IosLinkedRecords(
                    records: head.linked,
                    unlinked: head.unlinked,
                    open: open,
                    link: { presented = .link($0) }
                )
            }
        }
    }

    // MARK: - The fields a source fills

    /// The name, the language control, the bio and the links.
    @ViewBuilder
    private func fields(_ text: BridgePersonEditText?) -> some View {
        field(
            .name,
            value: draft.name?.name ?? head.name,
            source: draft.nameSource(text)
        ) { menus in
            SourceMenuModel(menus.name) { source, name in
                draft.name = BridgeNameEdit(name: name, source: source)
                openField = nil
            }
        }
        if let text {
            if let languages = text.languages {
                IosEditSection {
                    IosSegmentedControl(
                        Text("Language"),
                        options: languages.map(\.tag),
                        selection: text.language,
                        onSelect: { language = $0 }
                    ) { tag in
                        Text(verbatim: languages.first { $0.tag == tag }?.name ?? tag)
                    }
                }
            }
            let tag = text.language
            field(
                .bio,
                value: draft.bios[tag]?.text ?? text.bio?.text ?? "",
                source: draft.bioSource(text)
            ) { menus in
                SourceMenuModel(menus.bio) { source, bio in
                    draft.bios[tag] = BridgeBioEdit(text: bio, picked: source)
                    openField = nil
                }
            }
            linksAndNotice(text)
        }
    }

    /// The links field, then Discogs' data notice close under it while a
    /// field shows Discogs' data.
    private func linksAndNotice(_ text: BridgePersonEditText) -> some View {
        let tag = text.language
        return VStack(alignment: .leading, spacing: 0) {
            field(
                .links,
                value: draft.links[tag]?.urls.commaLine ?? text.links.map(\.site.name).commaLine,
                source: draft.linksSource(text)
            ) { menus in
                SourceMenuModel(menus.links) { source, urls in
                    draft.links[tag] = BridgeLinksEdit(urls: urls, source: source)
                    openField = nil
                }
            }
            if let page = draft.discogsPage(beside: text) {
                IosDiscogsDataNotice(page: page, inset: 0)
            }
        }
        // The links field's pop-up opens over what follows this block.
        .zIndex(openField == .links ? 1 : 0)
    }

    private func field(
        _ field: PersonField,
        value: String,
        source: BridgePersonSource?,
        menu: @escaping (BridgeLinkedSourceMenus) -> SourceMenuModel
    ) -> some View {
        IosSourceField(
            label: field.label,
            value: value,
            source: source,
            menu: {
                menus.value.map { SourceMenuAnswer($0, field: menu) }
            },
            none: field.none,
            offline: field.offline,
            isOpen: Binding(
                get: { openField == field },
                set: { openField = $0 ? field : nil }
            )
        )
    }

    /// Ask the sources for the open field's menu, for the language the fields
    /// show, and stop asking once no menu is open.
    private func askSources(language: String?) {
        guard openField != nil, let language else {
            menus.close()
            return
        }
        let (sources, personId) = (sources, head.personId)
        menus.open(
            counting: commandCount,
            { try await sources.menus(personId, language) },
            onError: { [messages] in messages.show($0) }
        )
    }

    // MARK: - Other names

    private var otherNames: some View {
        let stored = (head.alsoKnownAs ?? []).filter { !draft.removed.contains($0.key) }
        let listed =
            stored.map { name in
                IosOtherNames.Name(
                    id: name.key,
                    text: Binding(
                        get: { draft.renamed[name.key] ?? name.name },
                        set: { draft.rename(name.key, to: $0) }
                    ),
                    remove: { draft.remove(name.key) }
                )
            }
            + draft.added.map { added in
                IosOtherNames.Name(
                    id: added.id.uuidString,
                    text: Binding(
                        get: { draft.added.first { $0.id == added.id }?.text ?? added.text },
                        set: { draft.renameAdded(added.id, to: $0) }
                    ),
                    remove: { draft.removeAdded(added.id) }
                )
            }
        return IosOtherNames(
            names: listed,
            typed: $typed,
            add: {
                draft.add(typed.trimmingCharacters(in: .whitespacesAndNewlines))
                typed = ""
            }
        )
    }

}

// MARK: - Leaving and linking

extension IosLibraryPersonEdit {

    private func save() {
        // A name typed and not added yet is saved too.
        let pending = typed.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let edit = draft.edit(adding: pending.isEmpty ? nil : pending) else {
            dismiss()
            return
        }
        let (personId, write) = (head.personId, writes.edit)
        messages.perform("edit person \(personId)") {
            try await write(personId, edit)
        }
        dismiss()
    }

    /// Open a linked record's catalog page. An address core handed over that
    /// is no address is a bug.
    private func open(_ record: BridgeLinkedRecord) {
        CoreAddress.open(
            record.url,
            operation: "open a person's linked record",
            reporting: (logger, bugReports),
            showFailure: { messages.show($0) },
            using: { openURL($0) }
        )
    }
}

/// What asks the sources for the editor's menus: a menu is open, for the
/// library language the fields show.
private struct MenuAsk: Hashable {
    // periphery:ignore - a `.readTask(id:)` identity: compared, never read.
    let isOpen: Bool
    // periphery:ignore - a `.readTask(id:)` identity: compared, never read.
    let language: String?
}

extension PersonField {
    /// The field's label in the editor.
    fileprivate var label: Text {
        switch self {
        case .name: Text("Name")
        case .bio: Text("Bio")
        case .links: Text("Links")
        }
    }
}
