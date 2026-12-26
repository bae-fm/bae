import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FormFields
import LibraryKit
import MacComponents
import MacServices
import SwiftUI

/// The sheet **Merge…** opens: a field that finds the other person among
/// everyone bae knows, then, once the preview of the merge with the one picked
/// answers, both people and the page they become, and which of the two names
/// the page keeps.
struct MacLibraryPersonMerge: View {
    @CountsBody(MacLibraryPersonMerge.self)
    private var countsBody

    let personId: String
    let headReader: PersonHeadReader
    let reads: PersonEditorReads
    let onClose: () -> Void

    @Environment(PersonWrites.self)
    private var writes
    @Environment(\.commandCount)
    private var commandCount
    @Environment(UiStore.self)
    private var uiStore
    /// Whether the page keeps the other person's name.
    @State
    private var keepsOtherName = false
    /// The finder's text, search and pick. The rows read the pick, and the
    /// sheet and the results hold the same object, so a pick changes no input
    /// of a row.
    @State
    private var finder: MergeFinder
    @State
    private var merging: Task<Void, Never>?

    /// The sheet for the person `personId` names, whose head `headReader`
    /// reads; `text`, `selectedId` and `pickedId` set where the person has got
    /// to, for a shot.
    init(
        personId: String,
        headReader: PersonHeadReader,
        reads: PersonEditorReads,
        text: String = "",
        selectedId: String? = nil,
        pickedId: String? = nil,
        onClose: @escaping () -> Void
    ) {
        self.personId = personId
        self.headReader = headReader
        self.reads = reads
        self.onClose = onClose
        _finder = State(
            initialValue: MergeFinder(
                text: text,
                id: pickedId ?? selectedId,
                previewed: pickedId
            )
        )
    }

    /// The finder until the preview of the merge with the person it went on
    /// with answers, then the question over that live preview. A read that
    /// fails before its answer leaves the finder, whose **Merge…** reads
    /// again.
    var body: some View {
        let previewed = finder.previewed
        SubscriptionReader(
            id: previewed,
            subscribe: {
                previewed.map { reads.mergePreview(personId, $0) }
            },
            keepsLast: false,
            onFirstReadFailure: { finder.stopPreview() },
            content: { answer in
                if let answer, let otherId = answer.id {
                    question(answer.value, otherId: otherId)
                }
                else {
                    findingSheet
                }
            }
        )
        .onDisappear { merging?.cancel() }
        .countsLayout(countsBody)
    }

    // MARK: - Finding the other person

    /// The finder over the person's live head, which gives the title's name.
    /// The sheet opens only over a head that has answered.
    @ViewBuilder
    private var findingSheet: some View {
        if let head = headReader.value {
            finderSheet(head.name)
        }
        else {
            // The library no longer has the person, so there is nothing to
            // merge: the sheet closes.
            Color.clear.onAppear { onClose() }
        }
    }

    private func finderSheet(_ name: String) -> some View {
        MacSheet(
            title: Text("Merge \(name) with"),
            width: 420
        ) {
            FieldColumn {
                MacTextField("Name", labelHidden: true) {
                    BoxedField(placeholder: "Name", text: $finder.text)
                }
            }
            .modifier(
                MacMergeResults(
                    personId: personId,
                    reads: reads,
                    finder: finder
                )
            )
        } footer: {
            MacSheetFooter {
                MacButton("Cancel", action: onClose)
                    .keyboardShortcut(.cancelAction)
                MacButton("Merge…", kind: .primary) { finder.preview() }
                    .keyboardShortcut(.defaultAction)
                    .enabled(while: .live { finder.id != nil })
            }
        }
    }

    // MARK: - Confirming

    /// The question about merging with the person `otherId` names, over the
    /// preview of both people, which gives their names.
    @ViewBuilder
    private func question(_ preview: BridgeMergePreview?, otherId: String)
        -> some View
    {
        if let preview {
            confirmSheet(preview, otherId: otherId)
        }
        else {
            // The library no longer holds one of the two people, so there is
            // nothing to merge: the sheet closes.
            Color.clear.onAppear { onClose() }
        }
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
                nameChoices(name, otherName)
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

    /// Whose name the person keeps: this person's `name` or `otherName`.
    private func nameChoices(_ name: String, _ otherName: String) -> some View {
        MacRadioRows(
            [false, true]
                .map { other in
                    let kept = other ? otherName : name
                    return .init(
                        other,
                        .init(
                            title: Text(verbatim: kept),
                            accessibilityLabel: kept
                        )
                    )
                },
            selected: keepsOtherName,
            choose: { keepsOtherName = $0 }
        )
    }

    private func merge(with otherId: String) {
        let (writes, personId, uiStore, onClose) = (
            writes, personId, uiStore, onClose
        )
        let kept: BridgeKeptName = keepsOtherName ? .other : .this
        merging = UnansweredCommand.task(counting: commandCount) {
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

/// What the finder keeps: the text of its field and the people that text
/// finds, the person picked among them, and the one whose merge preview the
/// sheet reads.
@MainActor
@Observable
private final class MergeFinder {
    /// What the field holds. Each new text drops the pick and searches as it
    /// is set: SwiftUI runs a view's `onChange` only a few times in one
    /// display frame and drops the later changes, so of letters that arrive
    /// together the last would not reach the search.
    var text: String {
        didSet {
            guard text != oldValue else { return }
            choose(nil)
            search?.search(text)
        }
    }
    /// The search of the people; nil while the sheet shows none.
    private(set) var search: LiveSearchResults<BridgeMergeCandidate>?
    /// The id of the person picked in the finder.
    private(set) var id: String?
    /// The id of the person the finder went on with: **Merge…** sets it, and
    /// another pick or a failed read clears it.
    private(set) var previewed: String?

    init(text: String, id: String?, previewed: String?) {
        self.text = text
        self.id = id
        self.previewed = previewed
    }

    /// Search through `opened`, from the text there is now.
    func open(_ opened: LiveSearchResults<BridgeMergeCandidate>) {
        search = opened
        opened.show(text)
    }

    /// End the search: the sheet no longer shows its people.
    func close() {
        search?.close()
        search = nil
    }

    /// Picks the person `id` names, or nobody.
    func choose(_ id: String?) {
        guard id != self.id else { return }
        self.id = id
        previewed = nil
    }

    /// Goes on with the person picked.
    func preview() {
        previewed = id
    }

    func stopPreview() {
        previewed = nil
    }
}

/// One person the finder found. The row reads the picked id in its own body,
/// so a pick redraws the rows and leaves the list's body alone.
private struct MacMergeResultRow: View {
    @CountsBody(MacMergeResultRow.self)
    private var countsBody

    let candidate: BridgeMergeCandidate?
    let finder: MergeFinder

    var body: some View {
        MacLibraryRowButton(
            picture: candidate?.found.image,
            title: candidate?.found.artist.name,
            subtitle: candidate?.sections.map(\.title).commaLine,
            selected: candidate != nil && finder.id == candidate?.id,
            loading: candidate == nil,
            action: { finder.choose(candidate?.id) }
        )
        .countsLayout(countsBody)
    }
}

/// The finder's search and the people it finds, under its field, or why it
/// failed. This modifier alone reads the search, so an answer that arrives
/// runs its body and leaves the sheet's alone.
private struct MacMergeResults: ViewModifier {
    let personId: String
    let reads: PersonEditorReads
    let finder: MergeFinder

    @Environment(\.debounceClock)
    private var debounceClock

    func body(content: Content) -> some View {
        VStack(
            alignment: .leading,
            spacing: ThemeSpace.related + ThemeSpace.line
        ) {
            content
            if let search = finder.search, let error = search.error {
                MacNotice(
                    error: error,
                    look: .quiet,
                    action: error.retryAction { search.show(finder.text) }
                )
            }
            else if let list = finder.search?.list {
                BrowseList(list: list) { index in
                    MacMergeResultRow(
                        candidate: list.row(at: index),
                        finder: finder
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
        .readTask {
            finder.open(
                LiveSearchResults(
                    open: { [reads, personId] text in
                        reads.mergeFinder(personId, text)
                    },
                    clock: debounceClock.clock
                )
            )
            await Task.untilCancelled()
            finder.close()
        }
    }

    private static let maxHeight: CGFloat = 220
}
