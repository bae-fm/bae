import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices
import PictureGallery
import SwiftUI

/// The person editor, which **Edit…** opens over the window: the person's
/// pictures, name, the bio and links of each library language, other names
/// and the catalog records they link to. Save writes the other names the
/// person changed in one write; pictures write as the person makes them.
struct MacPersonEditor: View {
    @CountsBody(MacPersonEditor.self)
    private var countsBody

    let personId: String
    let onClose: () -> Void
    /// The library language the fields start in; the library's first when
    /// `nil`.
    let initialLanguage: String?

    @Environment(PersonEditorReads.self)
    private var reads
    @Environment(Library.self)
    private var library
    @Environment(PersonWrites.self)
    private var writes
    @Environment(UiStore.self)
    private var uiStore
    @State
    private var reader = PersonEditReader()
    @State
    private var draft = PersonEditDraft()
    @State
    private var sourcesReader =
        AsyncSubscriptionReader<BridgePersonSourceMenus>()
    @State
    private var openField: PersonField?
    /// The catalog the open Link sheet searches.
    @State
    private var linking: BridgeLookupCatalog?
    @Environment(PersonSources.self)
    private var sources
    @State
    private var saving: Task<Void, Never>?

    private static var size: CGSize { CGSize(width: 900, height: 720) }

    /// The editor of the person `personId`.
    init(
        personId: String,
        language: String? = nil,
        onClose: @escaping () -> Void
    ) {
        self.personId = personId
        self.initialLanguage = language
        self.onClose = onClose
    }

    var body: some View {
        VStack(spacing: 0) {
            MacModalHeader(title: "Edit", subtitle: reader.head?.name) {}
            ScrollView {
                // The boards end the form with its buttons, which scroll
                // with it.
                MacEditForm {
                    if let head = reader.head {
                        rows(head)
                    }
                    MacSheetFooter {
                        MacButton("Cancel", action: onClose)
                            .keyboardShortcut(.cancelAction)
                        MacButton("Save", kind: .primary, action: save)
                            .keyboardShortcut(.defaultAction)
                            .disabled(
                                reader.head == nil || reader.language == nil
                                    || saving != nil
                            )
                    }
                }
            }
        }
        .frame(width: Self.size.width, height: Self.size.height)
        // A system sheet on the editor's own panel, which macOS dims behind
        // it; the editor and what the person typed stay as they are.
        .sheet(
            isPresented: Binding(
                get: { linking != nil && reader.head != nil },
                set: { if !$0 { linking = nil } }
            )
        ) {
            if let catalog = linking, let name = reader.head?.name {
                MacLinkCatalogSheet(
                    personId: personId,
                    personName: name,
                    catalog: catalog,
                    onClose: { linking = nil }
                )
            }
        }
        .readTask(id: personId) {
            reader.open(
                personId: personId,
                language: initialLanguage,
                reads: reads,
                head: library.personReads.head,
                onError: { [uiStore] in uiStore.showError($0) }
            )
        }
        .onDisappear {
            saving?.cancel()
            reader.close()
            sourcesReader.close()
        }
        .readTask(
            id: MenuAsk(isOpen: openField != nil, language: reader.language)
        ) {
            if openField == nil {
                sourcesReader.close()
            }
            else if let language = reader.language {
                let (sources, personId) = (sources, personId)
                sourcesReader.open(
                    { try await sources.menus(personId, language) },
                    onError: { [uiStore] in uiStore.showError($0) }
                )
            }
        }
        .countsLayout(countsBody)
    }

    /// The form's rows above its buttons, once the person's head is read.
    @ViewBuilder
    private func rows(_ head: BridgePersonHead) -> some View {
        MacEditSection("Pictures")
        PersonPicturesReader(
            personId: personId,
            onBrowse: { browse(head.name) }
        )
        EditTextsReader(reader: reader) { text in
            texts(head, text)
        }
        MacEditSection("Other names")
        MacOtherNames(names: head.alsoKnownAs ?? [], draft: $draft)
        MacEditSection("Linked to")
        MacLinkedRecords(
            records: head.linked,
            unlinked: head.unlinked,
            onLink: { linking = $0 }
        )
    }

    /// Opens the pictures sheet over the editor.
    private func browse(_ name: String) {
        let personId = personId
        uiStore.presentSizedModal(
            size: MacPictureGallery.modalSize(in:)
        ) {
            MacPictureGallery(
                personId: personId,
                personName: name,
                onClose: { uiStore.dismissModal() }
            )
            .background(Theme.surfaceElevated)
        }
    }

    /// A field with its source menu.
    private func field(
        _ field: PersonField,
        value: String,
        checked: BridgePersonSource?,
        menu: @escaping (BridgePersonSourceMenus) -> SourceMenuModel
    ) -> some View {
        MacSourceField(
            label: field.label,
            value: value,
            menu: { sourcesReader.value.map(menu) },
            offline: field.offline,
            checked: checked,
            none: field.none,
            isOpen: Binding(
                get: { openField == field },
                set: { openField = $0 ? field : nil }
            )
        )
    }

    /// The control that lists the library's languages, each by its own
    /// name, and switches the fields that differ per language.
    @ViewBuilder
    private func languageControl(_ text: BridgePersonEditText) -> some View {
        if let languages = text.languages {
            MacSegmentedControl(
                selection: Binding(
                    get: { text.language },
                    set: { reader.showLanguage($0, personId: personId) }
                ),
                options: languages.map { (tag: $0.tag, label: $0.name) }
            )
            .accessibilityLabel(Text("Language"))
        }
    }

    private func save() {
        guard let edit = draft.edit else {
            onClose()
            return
        }
        let (writes, personId, uiStore) = (writes, personId, uiStore)
        let onClose = onClose
        saving = Task { @MainActor in
            do {
                try await writes.edit(personId, edit)
                try Task.checkCancellation()
                onClose()
            }
            catch is CancellationError {
                return
            }
            catch {
                saving = nil
                uiStore.showError(error)
            }
        }
    }
}

extension MacPersonEditor {
    /// The fields the edit text fills: the name, the language control, the
    /// bio and the links.
    @ViewBuilder
    private func texts(_ head: BridgePersonHead, _ text: BridgePersonEditText)
        -> some View
    {
        let language = text.language
        field(
            .name,
            value: draft.name?.name ?? head.name,
            checked: draft.name?.source ?? text.nameSource
        ) { menus in
            SourceMenuModel(menus.name) { source, name in
                draft.name = BridgeNameEdit(name: name, source: source)
            }
        }
        MacEditSection(title: nil) { languageControl(text) }
        field(
            .bio,
            value: draft.bios[language]?.text ?? text.bio?.text ?? "",
            checked: draft.bios[language]?.picked ?? text.bio?.source
        ) { menus in
            SourceMenuModel(menus.bio) { source, bio in
                draft.bios[language] = BridgeBioEdit(text: bio, picked: source)
            }
        }
        field(
            .links,
            value: draft.links[language]?.urls.commaLine
                ?? text.links.map(\.site.name).commaLine,
            checked: draft.links[language]?.source ?? text.linksSource
        ) { menus in
            SourceMenuModel(menus.links) { source, urls in
                draft.links[language] = BridgeLinksEdit(
                    urls: urls,
                    source: source
                )
            }
        }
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

/// The kept pictures of one person, read live.
private struct PersonPicturesReader: View {
    @CountsBody(PersonPicturesReader.self)
    private var countsBody

    let personId: String
    let onBrowse: () -> Void
    @Environment(PersonEditorReads.self)
    private var reads

    var body: some View {
        SubscriptionReader(
            id: personId,
            subscribe: { reads.pictures(personId) },
            content: { pictures in
                if let pictures {
                    MacKeptPictures(
                        personId: personId,
                        pictures: pictures.pictures,
                        onBrowse: onBrowse
                    )
                }
            }
        )
        .countsLayout(countsBody)
    }
}

/// The edit text of the library language the fields show, read here so a new
/// text redraws only the fields it fills.
private struct EditTextsReader<Content: View>: View {
    @CountsBody(EditTextsReader.self)
    private var countsBody

    let reader: PersonEditReader
    @ViewBuilder
    let content: (BridgePersonEditText) -> Content

    var body: some View {
        Group {
            if let text = reader.text {
                content(text)
            }
        }
        .countsLayout(countsBody)
    }
}
