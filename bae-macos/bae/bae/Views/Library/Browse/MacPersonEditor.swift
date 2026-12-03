import BaeKit
import OSLog
import SwiftUI

/// The person editor, which **Edit…** opens over the window: the person's
/// pictures, name, the bio and links of each library language, other names
/// and the catalog records they link to. Save writes the other names the
/// person changed in one write; pictures write as the person makes them.
struct MacPersonEditor: View {
    let artistId: String
    let onClose: () -> Void
    /// The library language the fields start in; the library's first when
    /// `nil`.
    let initialLanguage: String?

    @Environment(PersonPageReads.self)
    private var reads
    @Environment(PersonWrites.self)
    private var writes
    @Environment(UiStore.self)
    private var uiStore
    @Environment(BugReports.self)
    private var bugReports
    private let logger = Logger.bae("MacPersonEditor")
    @State
    private var reader = PersonEditReader()
    @State
    private var draft = PersonEditDraft()
    @State
    private var sourcesReader =
        AsyncSubscriptionReader<BridgePersonSourceMenus>()
    @State
    private var openField: PersonField?
    /// Whether the pictures sheet shows over the editor.
    @State
    private var browsing = false
    /// The catalog the open Link sheet searches.
    @State
    private var linking: BridgeLookupCatalog?
    @Environment(PersonSources.self)
    private var sources
    @State
    private var saving: Task<Void, Never>?

    private static var size: CGSize { CGSize(width: 900, height: 720) }

    /// The editor of the person `artistId`; `openField` opens that field's
    /// source menu at once, for a shot.
    init(
        artistId: String,
        language: String? = nil,
        openField: PersonField? = nil,
        onClose: @escaping () -> Void
    ) {
        self.artistId = artistId
        self.initialLanguage = language
        self.onClose = onClose
        _openField = State(initialValue: openField)
    }

    var body: some View {
        VStack(spacing: 0) {
            MacModalHeader(title: "Edit", subtitle: reader.head?.name) {}
            ScrollView {
                if let head = reader.head {
                    form(head)
                        .padding(ThemeSpace.section)
                }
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
            .padding(ThemeSpace.section)
        }
        .frame(width: Self.size.width, height: Self.size.height)
        .overlay {
            if let catalog = linking, let name = reader.head?.name {
                ZStack {
                    MacScrim()
                    MacLinkCatalogSheet(
                        artistId: artistId,
                        personName: name,
                        catalog: catalog,
                        onClose: { linking = nil }
                    )
                }
            }
        }
        .overlay {
            if browsing, let name = reader.head?.name {
                MacPictureGallery(
                    artistId: artistId,
                    personName: name,
                    onClose: { browsing = false }
                )
                .background(Theme.surfaceElevated)
            }
        }
        .task(id: artistId) {
            reader.open(
                artistId: artistId,
                language: initialLanguage,
                reads: reads,
                onError: { [uiStore] in uiStore.showError($0) }
            )
        }
        .onDisappear {
            saving?.cancel()
            reader.close()
            sourcesReader.close()
        }
        .task(id: MenuAsk(isOpen: openField != nil, language: reader.language))
        {
            if openField == nil {
                sourcesReader.close()
            }
            else if let language = reader.language {
                let (sources, artistId) = (sources, artistId)
                sourcesReader.open(
                    { try await sources.menus(artistId, language) },
                    onError: { [uiStore] in uiStore.showError($0) }
                )
            }
        }
    }

    private func form(_ head: BridgePersonHead) -> some View {
        MacEditForm {
            MacEditSection("Pictures")
            PersonPicturesReader(
                artistId: artistId,
                onBrowse: { browsing = true }
            )
            EditTextsReader(reader: reader) { text in
                texts(head, text)
            }
            MacEditSection("Other names")
            MacOtherNames(names: head.alsoCreditedAs ?? [], draft: $draft)
            MacEditSection("Linked to")
            MacLinkedRecords(
                records: head.linked,
                unlinked: head.unlinked,
                onLink: { linking = $0 }
            )
        }
    }

    /// A field with its source menu.
    private func field(
        _ field: PersonField,
        language: String,
        value: String,
        checked: BridgePersonSource?
    ) -> some View {
        MacSourceField(
            label: field.label,
            value: value,
            source: checked?.name,
            menu: { sourcesReader.value.map { field.menu($0) } },
            offline: field.offline,
            checked: checked,
            none: field.none,
            isOpen: Binding(
                get: { openField == field },
                set: { openField = $0 ? field : nil }
            ),
            onPick: { row, value in
                pick(row, value, for: field, language: language)
            }
        )
    }

    /// Fill `field` with the value core's menu row gives.
    private func pick(
        _ row: BridgeMenuRow,
        _ value: BridgeFieldValue,
        for field: PersonField,
        language: String
    ) {
        switch (field, value) {
        case (.name, .text(let text)):
            draft.name = BridgeNameEdit(name: text, source: row.source)
        case (.bio, .text(let text)):
            draft.bios[language] = BridgeBioEdit(text: text, picked: row.source)
        case (.links, .links(let urls)):
            draft.links[language] = BridgeLinksEdit(
                urls: urls,
                source: row.source
            )
        default:
            uiStore.showError(
                logger.reportBug(
                    operation: "pick a source's value",
                    detail: "core gave a value of the wrong kind for the field",
                    to: bugReports
                )
            )
        }
    }

    /// The control that lists the library's languages, each by its own
    /// name, and switches the fields that differ per language.
    @ViewBuilder
    private func languageControl(_ language: String) -> some View {
        if let languages = reader.languages, languages.showsLanguageControl {
            MacSegmentedControl(
                selection: Binding(
                    get: { language },
                    set: { reader.showLanguage($0, artistId: artistId) }
                ),
                options: languages.languages.map {
                    (tag: $0.tag, label: $0.name)
                }
            )
            .accessibilityLabel(Text("Language"))
        }
    }

    private func save() {
        guard let edit = draft.edit else {
            onClose()
            return
        }
        let (writes, artistId, uiStore) = (writes, artistId, uiStore)
        let onClose = onClose
        saving = Task { @MainActor in
            do {
                try await writes.edit(artistId, edit)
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
            language: language,
            value: draft.name?.name ?? head.name,
            checked: draft.name?.source ?? text.nameSource
        )
        MacEditSection(title: nil) { languageControl(language) }
        field(
            .bio,
            language: language,
            value: draft.bios[language]?.text ?? text.bio?.text ?? "",
            checked: draft.bios[language]?.picked ?? text.bio?.source
        )
        field(
            .links,
            language: language,
            value: draft.links[language]
                .map { $0.urls.joined(separator: ", ") }
                ?? ListFormatter.localizedString(
                    byJoining: text.links.map(\.site.name)
                ),
            checked: draft.links[language]?.source ?? text.linksSource
        )
    }
}

/// What asks the sources for the editor's menus: a menu is open, for the
/// library language the fields show.
private struct MenuAsk: Hashable {
    let isOpen: Bool
    let language: String?
}

/// The kept pictures of one person, read live.
private struct PersonPicturesReader: View {
    let artistId: String
    let onBrowse: () -> Void
    @Environment(PersonPageReads.self)
    private var reads

    var body: some View {
        SubscriptionReader(
            id: artistId,
            subscribe: { reads.pictures(artistId) },
            content: { pictures in
                if let pictures {
                    MacKeptPictures(
                        artistId: artistId,
                        pictures: pictures.pictures,
                        onBrowse: onBrowse
                    )
                }
            }
        )
    }
}

/// The edit text of the library language the fields show, read here so a new
/// text redraws only the fields it fills.
private struct EditTextsReader<Content: View>: View {
    let reader: PersonEditReader
    @ViewBuilder
    let content: (BridgePersonEditText) -> Content

    var body: some View {
        if let text = reader.text {
            content(text)
        }
    }
}
