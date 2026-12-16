import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices
import PictureGallery
import SwiftUI

/// The person editor, which **Edit…** opens as a sheet on the window: the
/// person's pictures, name, the bio and links of each library language, other
/// names and the catalog records they link to. Save writes the other names the
/// person changed in one write; pictures write as the person makes them.
struct MacPersonEditor: View {
    @CountsBody(MacPersonEditor.self)
    private var countsBody

    let personId: String
    let headReader: PersonHeadReader
    let onClose: () -> Void
    /// The library language the fields start in; the library's first when
    /// `nil`.
    let initialLanguage: String?

    @Environment(PersonEditorReads.self)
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
    private var write = PersonEditWrite()

    private static var size: CGSize { CGSize(width: 900, height: 720) }

    /// The editor of the person `personId`.
    init(
        personId: String,
        headReader: PersonHeadReader,
        language: String? = nil,
        onClose: @escaping () -> Void
    ) {
        self.personId = personId
        self.headReader = headReader
        self.initialLanguage = language
        self.onClose = onClose
    }

    var body: some View {
        VStack(spacing: 0) {
            MacModalHeader(title: "Edit", subtitle: headReader.value?.name) {}
            ScrollView {
                // The boards end the form with its buttons, which scroll
                // with it.
                MacEditForm {
                    if let head = headReader.value {
                        rows(head)
                    }
                    MacSheetFooter {
                        MacButton("Cancel", action: onClose)
                            .keyboardShortcut(.cancelAction)
                        MacButton("Save", kind: .primary, action: save)
                            .keyboardShortcut(.defaultAction)
                            .transformEnvironment(\.isEnabled) { enabled in
                                enabled =
                                    enabled && headReader.value != nil
                                    && reader.text != nil && !write.isSaving
                            }
                    }
                }
            }
        }
        .frame(width: Self.size.width, height: Self.size.height)
        .readTask(id: personId) {
            reader.open(
                personId: personId,
                language: initialLanguage,
                reads: reads,
                onError: { [uiStore] in uiStore.showError($0) }
            )
        }
        .onDisappear {
            write.cancel()
            reader.close()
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
        MacOtherNames(names: head.alsoKnownAs ?? [], draft: draft)
        MacEditSection("Linked to")
        MacLinkedRecords(
            personId: personId,
            personName: head.name,
            records: head.linked,
            unlinked: head.unlinked
        )
    }

    /// Opens the pictures sheet, hung from the editor's sheet.
    private func browse(_ name: String) {
        let personId = personId
        uiStore.presentSheet(size: MacPictureGallery.sheetSize(in:)) { close in
            MacPictureGallery(
                personId: personId,
                personName: name,
                onClose: close
            )
            .background(Theme.surfaceElevated)
        }
    }

    /// A field with its source menu.
    private func field(
        _ field: PersonField,
        language: String,
        value: String,
        checked: BridgePersonSource?,
        menu: @escaping (BridgePersonSourceMenus) -> SourceMenuModel
    ) -> some View {
        MacSourceField(
            field: field,
            personId: personId,
            language: language,
            value: value,
            checked: checked,
            menu: menu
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
        guard headReader.value != nil, reader.text != nil, !write.isSaving
        else { return }
        guard let edit = draft.edit else {
            onClose()
            return
        }
        let (writes, personId) = (writes, personId)
        write.save(
            { try await writes.edit(personId, edit) },
            onDone: onClose,
            onError: { [uiStore] in uiStore.showError($0) }
        )
    }
}

/// The write started by Save. The form stays in place while Save is disabled.
@MainActor
@Observable
private final class PersonEditWrite {
    private var task: Task<Void, Never>?

    var isSaving: Bool { task != nil }

    func save(
        _ work: @escaping @MainActor () async throws -> Void,
        onDone: @escaping () -> Void,
        onError: @escaping (any Error) -> Void
    ) {
        task = Task { [weak self] in
            do {
                try await work()
                try Task.checkCancellation()
                onDone()
            }
            catch is CancellationError {
                return
            }
            catch {
                guard !Task.isCancelled else { return }
                self?.task = nil
                onError(error)
            }
        }
    }

    func cancel() {
        task?.cancel()
        task = nil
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
        ) { menus in
            SourceMenuModel(menus.name) { source, name in
                draft.name = BridgeNameEdit(name: name, source: source)
            }
        }
        MacEditSection(title: nil) { languageControl(text) }
        field(
            .bio,
            language: language,
            value: draft.bios[language]?.text ?? text.bio?.text ?? "",
            checked: draft.bios[language]?.picked ?? text.bio?.source
        ) { menus in
            SourceMenuModel(menus.bio) { source, bio in
                draft.bios[language] = BridgeBioEdit(text: bio, picked: source)
            }
        }
        field(
            .links,
            language: language,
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
