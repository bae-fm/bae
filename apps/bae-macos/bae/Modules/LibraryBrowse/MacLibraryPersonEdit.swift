import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import OSLog
import PictureGallery
import SwiftUI

/// The person editor, which **Edit…** opens as a sheet on the window: the
/// person's pictures, name, the bio and links of each library language, other
/// names and the catalog records they link to. Save writes the other names the
/// person changed in one write; pictures write as the person makes them. A save
/// runs on after the editor closes, and the app's alert shows its failure.
struct MacLibraryPersonEdit: View {
    @CountsBody(MacLibraryPersonEdit.self)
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
    @Environment(\.commandCount)
    private var commandCount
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
            PersonEditorHeader(headReader: headReader)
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
                        PersonEditorSave(
                            headReader: headReader,
                            reader: reader,
                            write: write,
                            action: save
                        )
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
        .onDisappear { reader.close() }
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
        EditTextsReader(personName: head.name, reader: reader, draft: draft)
        MacEditSection("Other names")
        MacOtherNames(names: head.alsoKnownAs ?? [], draft: draft)
        MacEditSection("Linked to")
        MacLinkedRecords(personId: personId, head: head)
    }

    /// Opens the pictures sheet, hung from the editor's sheet.
    private func browse(_ name: String) {
        let personId = personId
        uiStore.presentSheet(size: MacPictureSections.sheetSize(in:)) { close in
            MacPictureSections(
                personId: personId,
                personName: name,
                onClose: close
            )
            .background(Theme.surfaceElevated)
        }
    }

    private func save() {
        write.save(
            draft.edit,
            using: { [writes, personId] in
                try await writes.edit(personId, $0)
            },
            counting: commandCount,
            onDone: onClose,
            onError: { [uiStore] in uiStore.showError($0) }
        )
    }
}

/// Save, on once the person's head and edit text are read and off while its
/// write runs. It reads them itself, so a read's answer or the write's start
/// runs no view of the form around it.
private struct PersonEditorSave: View {
    @CountsBody(PersonEditorSave.self)
    private var countsBody

    let headReader: PersonHeadReader
    let reader: PersonEditReader
    let write: PersonEditWrite
    let action: () -> Void

    /// Whether the editor holds what Save writes from.
    private var isReady: Bool {
        headReader.value != nil && reader.text != nil
    }

    var body: some View {
        MacButton("Save", kind: .primary, action: action)
            .keyboardShortcut(.defaultAction)
            .disabled(!isReady || write.isSaving)
            .countsLayout(countsBody)
    }
}

private struct PersonEditorHeader: View {
    @CountsBody(PersonEditorHeader.self)
    private var countsBody

    let headReader: PersonHeadReader

    var body: some View {
        MacModalHeader(title: "Edit", subtitle: headReader.value?.name) {}
            .countsLayout(countsBody)
    }
}

/// The write started by Save, which runs to its end whether or not the editor
/// is still open. The form stays in place while Save is disabled.
@MainActor
@Observable
private final class PersonEditWrite {
    private(set) var isSaving = false

    func save(
        _ edit: BridgePersonEdit?,
        using send:
            @escaping @MainActor (BridgePersonEdit) async throws -> Void,
        counting commandCount: UnansweredCount?,
        onDone: @escaping () -> Void,
        onError: @escaping (DisplayError) -> Void
    ) {
        guard !isSaving else { return }
        guard let edit else {
            onDone()
            return
        }
        isSaving = true
        UnansweredCommand.task(counting: commandCount) {
            defer { self.isSaving = false }
            do {
                try await send(edit)
                onDone()
            }
            catch {
                let logger = Logger.bae("PersonEditWrite")
                if let failure = logger.failure(
                    "Could not save person edit",
                    error
                ) {
                    onError(failure)
                }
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
private struct EditTextsReader: View {
    @CountsBody(EditTextsReader.self)
    private var countsBody

    let personName: String
    let reader: PersonEditReader
    let draft: PersonEditDraft

    var body: some View {
        Group {
            if let answer = reader.answer {
                texts(answer)
            }
        }
        .countsLayout(countsBody)
    }

    /// The fields the edit text fills: the name, the language control, the
    /// bio and the links.
    @ViewBuilder
    private func texts(_ answer: PersonEditReader.Answer) -> some View {
        let text = answer.text
        let language = text.language
        field(
            .name,
            answer: answer,
            value: draft.name?.name ?? personName,
            checked: draft.nameSource(text)
        ) { menus in
            SourceMenuModel(menus.name) { source, name in
                draft.name = BridgeNameEdit(name: name, source: source)
            }
        }
        MacEditSection(title: nil) {
            languageControl(text, personId: answer.request.personId)
        }
        field(
            .bio,
            answer: answer,
            value: draft.bios[language]?.text ?? text.bio?.text ?? "",
            checked: draft.bioSource(text)
        ) { menus in
            SourceMenuModel(menus.bio) { source, bio in
                draft.bios[language] = BridgeBioEdit(text: bio, picked: source)
            }
        }
        field(
            .links,
            answer: answer,
            value: draft.links[language]?.urls.commaLine
                ?? text.links.map(\.site.name).commaLine,
            checked: draft.linksSource(text)
        ) { menus in
            SourceMenuModel(menus.links) { source, urls in
                draft.links[language] = BridgeLinksEdit(
                    urls: urls,
                    source: source
                )
            }
        }
        discogsNotice(text)
    }

    /// Discogs' data notice after the fields, while one shows Discogs' data.
    @ViewBuilder
    private func discogsNotice(_ text: BridgePersonEditText) -> some View {
        if let page = draft.discogsPage(beside: text) {
            MacDiscogsDataNotice(page: page)
        }
    }

    /// A field with its source menu.
    private func field(
        _ field: PersonField,
        answer: PersonEditReader.Answer,
        value: String,
        checked: BridgePersonSource?,
        menu: @escaping (BridgeLinkedSourceMenus) -> SourceMenuModel
    ) -> some View {
        MacSourceFieldContainer(
            field: field,
            value: value,
            checked: checked,
            request: answer.request,
            menu: menu
        )
    }

    /// The control that lists the library's languages, each by its own
    /// name, and switches the fields that differ per language.
    @ViewBuilder
    private func languageControl(
        _ text: BridgePersonEditText,
        personId: String
    ) -> some View {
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
}
