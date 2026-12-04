import BaeKit
import SwiftUI

/// The sheet **Merge…** opens: a field that finds the other person among
/// everyone bae knows, then, once one is picked, both people and the page
/// they become, and which of the two names the page keeps.
struct MacPersonMerge: View {
    let artistId: String
    let personName: String
    let onClose: () -> Void

    @Environment(PersonEditorReads.self)
    private var reads
    @Environment(PersonWrites.self)
    private var writes
    @Environment(UiStore.self)
    private var uiStore
    @State
    private var text: String
    @State
    private var search: LiveSearchResults<BridgeMergeCandidate>?
    /// The id of the person picked to merge with, once the person goes on.
    @State
    private var pickedId: String?
    /// Whether the page keeps the other person's name.
    @State
    private var keepsOtherName = false
    /// The id of the person chosen in the finder.
    @State
    private var selectedId: String?
    @State
    private var merging: Task<Void, Never>?

    /// The sheet for the person `artistId` names; `text` and `pickedId` set
    /// where the person has got to, for a shot.
    init(
        artistId: String,
        personName: String,
        text: String = "",
        pickedId: String? = nil,
        onClose: @escaping () -> Void
    ) {
        self.artistId = artistId
        self.personName = personName
        self.onClose = onClose
        _text = State(initialValue: text)
        _pickedId = State(initialValue: pickedId)
        _selectedId = State(initialValue: pickedId)
    }

    var body: some View {
        Group {
            if let pickedId {
                confirm(pickedId)
            }
            else {
                finder
            }
        }
        .onDisappear { merging?.cancel() }
    }

    // MARK: - Finding the other person

    private var finder: some View {
        MacSheet(
            title: Text("Merge \(personName) with"),
            width: 420
        ) {
            VStack(alignment: .leading, spacing: ThemeSpace.related) {
                FieldColumn {
                    MacTextField("Name", labelHidden: true) {
                        BoxedField(placeholder: "Name", text: $text)
                    }
                }
                results
            }
        } footer: {
            MacSheetFooter {
                MacButton("Cancel", action: onClose)
                    .keyboardShortcut(.cancelAction)
                MacButton("Merge…", kind: .primary) { pickedId = selectedId }
                    .keyboardShortcut(.defaultAction)
                    .disabled(selectedId == nil)
            }
        }
        .onAppear {
            search = LiveSearchResults(open: { [reads, artistId] text in
                reads.mergeFinder(artistId, text)
            })
        }
        .onChange(of: text) { _, text in search?.search(text) }
        .onDisappear { search?.close() }
    }

    @ViewBuilder
    private var results: some View {
        if let list = search?.list {
            BrowseList(list: list) { index in
                let candidate = list.row(at: index)
                return MacLibraryRowButton(
                    picture: candidate?.found.image,
                    title: candidate?.found.artist.name,
                    subtitle: candidate.map {
                        ListFormatter.localizedString(
                            byJoining: $0.sections.map(\.title)
                        )
                    },
                    selected: candidate != nil && selectedId == candidate?.id,
                    loading: candidate == nil,
                    action: { selectedId = candidate?.id }
                )
            }
            .frame(height: 220)
        }
    }

    // MARK: - Confirming

    /// The confirm step over the live preview of both people, which gives
    /// their names; it draws once the preview has answered.
    private func confirm(_ otherId: String) -> some View {
        SubscriptionReader(
            id: [artistId, otherId],
            subscribe: { reads.mergePreview(artistId, otherId) },
            content: { preview in
                if let preview {
                    if let shown = preview {
                        confirmSheet(shown, otherId: otherId)
                    }
                    else {
                        // The library no longer holds one of the two people,
                        // so there is nothing to merge: the sheet closes.
                        Color.clear.onAppear { onClose() }
                    }
                }
            }
        )
    }

    private func confirmSheet(
        _ preview: BridgeMergePreview,
        otherId: String
    ) -> some View {
        let name = preview.first.head.name
        let otherName = preview.second.head.name
        return MacSheet(
            title: Text("Merge \(name) and \(otherName)?"),
            message: Text("Which name does the page keep?"),
            width: 480
        ) {
            VStack(alignment: .leading, spacing: ThemeSpace.group) {
                MergePreview(
                    preview: preview,
                    keptName: keepsOtherName ? otherName : name
                )
                nameChoice(name, other: false)
                nameChoice(otherName, other: true)
            }
        } footer: {
            MacSheetFooter {
                MacButton("Cancel", action: onClose)
                    .keyboardShortcut(.cancelAction)
                MacButton("Merge", kind: .primary) {
                    merge(with: otherId)
                }
                .keyboardShortcut(.defaultAction)
                .disabled(merging != nil)
            }
        }
    }

    private func nameChoice(_ name: String, other: Bool) -> some View {
        Button {
            keepsOtherName = other
        } label: {
            MacRadio(
                title: Text(verbatim: name),
                checked: keepsOtherName == other
            )
        }
        .buttonStyle(.plain)
        .accessibilityHidden(true)
        .overlay {
            MacRadioAccessibility(
                label: name,
                selected: keepsOtherName == other,
                onPress: { keepsOtherName = other }
            )
        }
    }

    private func merge(with otherId: String) {
        let (writes, artistId, uiStore, onClose) = (
            writes, artistId, uiStore, onClose
        )
        let kept: BridgeKeptName = keepsOtherName ? .other : .this
        merging = Task { @MainActor in
            do {
                try await writes.merge(artistId, otherId, kept)
                try Task.checkCancellation()
                onClose()
            }
            catch is CancellationError {
                return
            }
            catch {
                merging = nil
                uiStore.showError(error)
            }
        }
    }
}
