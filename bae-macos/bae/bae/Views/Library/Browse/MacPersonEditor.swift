import BaeKit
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
    @State
    private var reader = PersonEditReader()
    @State
    private var draft = PersonEditDraft()
    @State
    private var sourcesReader = PersonSourcesReader()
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
                    .disabled(reader.head == nil || saving != nil)
            }
            .padding(ThemeSpace.section)
        }
        .frame(width: Self.size.width, height: Self.size.height)
        .overlay {
            if let catalog = linking, let name = reader.head?.name {
                ZStack {
                    Color.black.opacity(0.35)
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
            if browsing {
                MacPictureGallery(
                    artistId: artistId,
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
        .task(id: openField) {
            if openField == nil {
                sourcesReader.close()
            }
            else {
                sourcesReader.open(
                    artistId: artistId,
                    sources: sources,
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
            field(
                .name,
                label: "Name",
                value: draft.name?.name ?? head.name,
                checked: (draft.name?.source ?? reader.text?.nameSource)?
                    .fetched,
                none: "No name"
            )
            MacEditSection(title: nil) { languageControl }
            field(
                .bio,
                label: "Bio",
                value: draft.bios[language]?.text ?? reader.text?.bio?.text
                    ?? "",
                checked: (draft.bios[language]?.source
                    ?? reader.text?.bio?.source)?
                    .fetched,
                none: "No bio"
            )
            field(
                .links,
                label: "Links",
                value: draft.links[language]
                    .map { $0.urls.joined(separator: ", ") }
                    ?? ListFormatter.localizedString(
                        byJoining: (reader.text?.links ?? []).map(\.site.name)
                    ),
                checked: (draft.links[language]?.source
                    ?? reader.text?.linksSource)?
                    .fetched,
                none: "No links"
            )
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

    /// The tag of the library language the fields show: the one core says.
    private var language: String { reader.text?.language ?? "" }

    /// A field with its source menu.
    private func field(
        _ field: PersonField,
        label: LocalizedStringKey,
        value: String,
        checked: BridgeFetchedSource?,
        none: LocalizedStringKey
    ) -> some View {
        MacSourceField(
            label: label,
            value: value,
            source: checked?.name,
            menu: sourcesReader.entries.map { entries in
                SourceMenu.make(entries) {
                    field.shown($0, language: language)
                }
            },
            checked: checked,
            none: none,
            isOpen: Binding(
                get: { openField == field },
                set: { openField = $0 ? field : nil }
            ),
            onPick: { pick($0, for: field) }
        )
    }

    /// Fill `field` with what `source` says for it.
    private func pick(_ source: BridgeFetchedSource, for field: PersonField) {
        guard
            let entry = sourcesReader.entries?
                .first(where: {
                    $0.source == source
                }),
            case .answered(let values) = entry.state
        else { return }
        switch field {
        case .name:
            draft.name = values.name
                .map { BridgeNameEdit(name: $0, source: source.personSource) }
        case .bio:
            draft.bios[language] = values.bios.first { $0.language == language }
                .map { .init(text: $0.text, source: source.personSource) }
        case .links:
            draft.links[language] = BridgeLinksEdit(
                urls: PersonField.links(values, language: language),
                source: source.personSource
            )
        }
    }

    /// The control that lists the library's languages, each by its own
    /// name, and switches the fields that differ per language.
    @ViewBuilder
    private var languageControl: some View {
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
