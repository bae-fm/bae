import BaeKit
import BaeKitServices
import BaeKitViews
import FormFields
import LibraryKit
import MacComponents
import MacServices
import SwiftUI

/// The sheet **Merge…** opens: a field that finds the other person among
/// everyone bae knows, then, once one is picked, both people and the page
/// they become, and which of the two names the page keeps.
struct MacPersonMerge: View {
    @CountsBody(MacPersonMerge.self)
    private var countsBody

    let personId: String
    let personName: String
    let reads: PersonEditorReads
    let onClose: () -> Void

    @Environment(PersonWrites.self)
    private var writes
    @Environment(UiStore.self)
    private var uiStore
    @State
    private var text: String
    @State
    private var search: LiveSearchResults<BridgeMergeCandidate>
    /// The id of the person picked to merge with, once the person goes on.
    @State
    private var pickedId: String?
    /// Whether the page keeps the other person's name.
    @State
    private var keepsOtherName = false
    /// The person chosen in the finder. The rows read it, and the sheet and
    /// the results hold the same object, so a pick changes no input of a row.
    @State
    private var pick: MergePick
    @State
    private var merging: Task<Void, Never>?

    /// The sheet for the person `personId` names; `text`, `selectedId` and
    /// `pickedId` set where the person has got to, for a shot.
    init(
        personId: String,
        personName: String,
        reads: PersonEditorReads,
        text: String = "",
        selectedId: String? = nil,
        pickedId: String? = nil,
        onClose: @escaping () -> Void
    ) {
        self.personId = personId
        self.personName = personName
        self.reads = reads
        self.onClose = onClose
        _text = State(initialValue: text)
        _pickedId = State(initialValue: pickedId)
        _pick = State(initialValue: MergePick(id: pickedId ?? selectedId))
        _search = State(
            initialValue: LiveSearchResults(open: { text in
                reads.mergeFinder(personId, text)
            })
        )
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
        .countsLayout(countsBody)
    }

    // MARK: - Finding the other person

    private var finder: some View {
        MacSheet(
            title: Text("Merge \(personName) with"),
            width: 420
        ) {
            FieldColumn {
                MacTextField("Name", labelHidden: true) {
                    BoxedField(placeholder: "Name", text: $text)
                }
            }
            .modifier(
                MacMergeResults(search: search, pick: pick)
            )
        } footer: {
            MacSheetFooter {
                MacButton("Cancel", action: onClose)
                    .keyboardShortcut(.cancelAction)
                MacMergeButton(pick: pick) { pickedId = $0 }
            }
        }
        .readOnAppear { search.show(text) }
        .readOnChange(of: text) { search.search(text) }
        .onDisappear { search.close() }
    }

    // MARK: - Confirming

    /// The confirm step over the live preview of both people, which gives
    /// their names; it draws once the preview has answered.
    private func confirm(_ otherId: String) -> some View {
        SubscriptionReader(
            id: [personId, otherId],
            subscribe: { reads.mergePreview(personId, otherId) },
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
            // The board's sheet body keeps the same gap between its parts.
            VStack(
                alignment: .leading,
                spacing: ThemeSpace.related + ThemeSpace.line
            ) {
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
        MacRadioRow(
            title: Text(verbatim: name),
            accessibilityLabel: name,
            checked: keepsOtherName == other,
            choose: { keepsOtherName = other }
        )
    }

    private func merge(with otherId: String) {
        let (writes, personId, uiStore, onClose) = (
            writes, personId, uiStore, onClose
        )
        let kept: BridgeKeptName = keepsOtherName ? .other : .this
        merging = Task { @MainActor in
            do {
                try await writes.merge(personId, otherId, kept)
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

/// The id of the person picked in the finder.
@MainActor
@Observable
private final class MergePick {
    var id: String?

    init(id: String?) {
        self.id = id
    }
}

/// The finder's Merge… button. It reads the picked id in its own body, so a
/// pick redraws the button and leaves the sheet's body alone.
private struct MacMergeButton: View {
    @CountsBody(MacMergeButton.self)
    private var countsBody

    let pick: MergePick
    let onMerge: (String?) -> Void

    var body: some View {
        MacButton("Merge…", kind: .primary) { onMerge(pick.id) }
            .keyboardShortcut(.defaultAction)
            .disabled(pick.id == nil)
            .countsLayout(countsBody)
    }
}

/// One person the finder found. The row reads the picked id in its own body,
/// so a pick redraws the rows and leaves the list's body alone.
private struct MacMergeResultRow: View {
    @CountsBody(MacMergeResultRow.self)
    private var countsBody

    let candidate: BridgeMergeCandidate?
    let pick: MergePick

    var body: some View {
        MacLibraryRowButton(
            picture: candidate?.found.image,
            title: candidate?.found.artist.name,
            subtitle: candidate?.sections.map(\.title).commaLine,
            selected: candidate != nil && pick.id == candidate?.id,
            loading: candidate == nil,
            action: { pick.id = candidate?.id }
        )
        .countsLayout(countsBody)
    }
}

/// The people the finder's text finds, under its field. This modifier alone
/// reads the search's list, so an answer that arrives runs its body and leaves
/// the sheet's alone.
private struct MacMergeResults: ViewModifier {
    let search: LiveSearchResults<BridgeMergeCandidate>
    let pick: MergePick

    func body(content: Content) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            content
            if let list = search.list {
                BrowseList(list: list) { index in
                    MacMergeResultRow(
                        candidate: list.row(at: index),
                        pick: pick
                    )
                }
                // As tall as the people found, until the list scrolls.
                .frame(
                    height: min(
                        CGFloat(list.positionCount)
                            * MacLibraryRow.coveredHeight,
                        Self.maxHeight
                    )
                )
            }
        }
    }

    private static let maxHeight: CGFloat = 220
}
