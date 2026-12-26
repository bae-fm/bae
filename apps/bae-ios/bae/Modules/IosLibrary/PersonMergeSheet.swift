import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The sheet Merge… opens: a field that finds the other person among
/// everyone bae knows, then, once one is picked, both people and the page
/// they become, and which of the two names the page keeps. Cancel closes the
/// sheet, or goes back to the field from the second step; Merge writes the
/// merge and closes the sheet.
struct PersonMergeSheet: View {
    @CountsBody(PersonMergeSheet.self)
    private var countsBody

    let personId: String
    let name: String

    @Environment(PersonEditorReads.self)
    private var reads
    @Environment(SessionMessages.self)
    private var messages

    /// Where the person has got to: finding the other person, or confirming
    /// the merge with the person picked.
    @State
    private var picked: String?
    private let initialText: String

    /// The sheet for the person `personId` names; `text` and `picked` set
    /// where the person has got to, for a shot.
    init(personId: String, name: String, text: String = "", picked: String? = nil) {
        self.personId = personId
        self.name = name
        self.initialText = text
        self._picked = State(initialValue: picked)
    }

    var body: some View {
        Group {
            if let picked {
                PersonMergeConfirmation(personId: personId, otherId: picked) { self.picked = nil }
            }
            else {
                PersonMergeFinder(
                    name: name,
                    search: MergeSearch(
                        text: initialText,
                        personId: personId,
                        reads: reads,
                        onError: { [messages] in messages.show($0) }
                    )
                ) { picked = $0 }
            }
        }
        .countsLayout(countsBody)
    }
}

/// The finder: a field of what to find, which has the focus as the sheet
/// opens, and the people it finds, every one but the person whose page opened
/// the sheet, each with the sections their page has. Picking one hands its id
/// to `onPick`.
private struct PersonMergeFinder: View {
    @CountsBody(PersonMergeFinder.self)
    private var countsBody

    let name: String
    let onPick: (String) -> Void

    @State
    private var search: MergeSearch
    @FocusState
    private var isFieldFocused: Bool

    init(name: String, search: MergeSearch, onPick: @escaping (String) -> Void) {
        self.name = name
        self._search = State(initialValue: search)
        self.onPick = onPick
    }

    var body: some View {
        Group {
            IosSheet(
                Text("Merge \(name) with"),
                end: .cancel,
                height: .ofContent(aboveKeyboard: true)
            ) {
                IosSection {
                    IosList {
                        IosTextField(
                            text: $search.text,
                            placeholder: Text(verbatim: ""),
                            title: Text("Name")
                        )
                        .focused($isFieldFocused)
                    }
                }
                MergeSearchResults(search: search, onPick: onPick)
            }
            .onAppear { isFieldFocused = true }
        }
        .countsLayout(countsBody)
    }
}

/// The text of the finder's field and the live search of the people it finds.
///
/// Each new text searches as it is set. SwiftUI runs a view's `task(id:)` only
/// a few times in one display frame and drops the later changes, so of letters
/// that arrive together the last would not reach the search.
@MainActor
@Observable
final class MergeSearch {
    var text: String {
        didSet {
            if text != oldValue { results.show(text) }
        }
    }
    /// The people the text finds, among everyone but the person `personId`
    /// names.
    let results: LiveSearchResults<BridgeMergeCandidate>

    /// `onError` hears of each search that fails.
    init(
        text: String,
        personId: String,
        reads: PersonEditorReads,
        onError: @escaping @MainActor (DisplayError) -> Void
    ) {
        self.text = text
        results = LiveSearchResults(
            open: { [reads] text in reads.mergeFinder(personId, text) },
            onError: onError
        )
    }
}

/// The people the finder's search finds.
struct MergeSearchResults: View {
    @CountsBody(MergeSearchResults.self)
    private var countsBody

    let search: MergeSearch
    let onPick: (String) -> Void

    var body: some View {
        // A view that is always there carries the task: SwiftUI runs no task
        // on a view that draws nothing.
        ZStack(alignment: .top) {
            Color.clear.frame(height: 0)
            if let list = search.results.list {
                MergeCandidateRows(list: list, onPick: onPick)
            }
        }
        // A finder that shows again reads through the search it had, which
        // keeps the people it found while it reads.
        .readTask {
            search.results.show(search.text)
            await Task.untilCancelled()
            search.results.close()
        }
        .countsLayout(countsBody)
    }
}

/// The people a merge's field finds, as the artist list draws them, in a list
/// of their own once there are any.
private struct MergeCandidateRows: View {
    @CountsBody(MergeCandidateRows.self)
    private var countsBody

    let list: PaginatedList<BridgeMergeCandidate>
    let onPick: (String) -> Void

    @State
    private var rows = ShortestRow()

    var body: some View {
        Group {
            if let count = list.count, count.rows > 0 {
                IosSection {
                    IosList {
                        LazyVStack(spacing: 0) {
                            KeptListRows(list: list) { position in
                                row(list.row(at: position))
                                    .measuresRow(into: rows)
                            }
                        }
                        .fitsWindow(of: list, rows: rows)
                    }
                    .keptList(list)
                }
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func row(_ candidate: BridgeMergeCandidate?) -> some View {
        if let candidate {
            IosLibraryRow(
                title: candidate.found.artist.name,
                subtitle: candidate.sections.map(\.title).commaLine,
                art: .picture(candidate.found.image.map(ImageContent.libraryImage))
            ) {
                onPick(candidate.id)
            }
        }
        else {
            Color.clear.frame(height: ThemeSize.rowArtwork + 2 * ThemeSpace.compact)
        }
    }
}

/// The second step: both people and the page they become, from the live
/// preview of the merge, and which name the page keeps, the page's person
/// first. Merge hands the choice to core and closes the sheet; Cancel goes
/// back to the finder (`back`).
private struct PersonMergeConfirmation: View {
    @CountsBody(PersonMergeConfirmation.self)
    private var countsBody

    let personId: String
    let otherId: String
    let back: () -> Void

    @Environment(PersonEditorReads.self)
    private var reads
    @Environment(PersonWrites.self)
    private var writes
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.dismiss)
    private var dismiss

    /// Whether the page keeps the other person's name.
    @State
    private var keepsOther = false

    var body: some View {
        LiveReadContainer(
            key: [personId, otherId],
            open: { reads.mergePreview(personId, otherId) }
        ) { state, retry in
            switch state {
            case .reading:
                sheet(preview: nil) { EmptyView() }
            case .failed(let error):
                sheet(preview: nil) {
                    DetailReadFailure(
                        title: Text("Could not load this person"),
                        error: error,
                        retry: retry
                    )
                }
            case .read(let preview):
                if let preview {
                    sheet(preview: preview) { content(preview) }
                }
                else {
                    // The library no longer holds one of the two people, so
                    // there is nothing to merge: the sheet closes.
                    Color.clear.onAppear { dismiss() }
                }
            }
        }
        .countsLayout(countsBody)
    }

    private func sheet<Content: View>(
        preview: BridgeMergePreview?,
        @ViewBuilder content: () -> Content
    ) -> some View {
        IosSheet(
            Text("Merge"),
            end: .action(Text("Merge"), off: preview == nil) { merge() },
            onCancel: back,
            height: .ofContent()
        ) {
            content()
        }
    }

    private func content(_ preview: BridgeMergePreview) -> some View {
        let (name, otherName) = (preview.first.head.name, preview.second.head.name)
        return VStack(spacing: 0) {
            MergePreview(preview: preview, keptName: keepsOther ? otherName : name)
            IosSection(Text("Which name does the page keep?")) {
                IosList {
                    IosRow(
                        Text(verbatim: name),
                        press: .chooses(isChosen: !keepsOther) { keepsOther = false }
                    )
                    IosRow(
                        Text(verbatim: otherName),
                        press: .chooses(isChosen: keepsOther) { keepsOther = true }
                    )
                }
            }
        }
    }

    private func merge() {
        let (personId, otherId, kept) = (
            personId, otherId, keepsOther ? BridgeKeptName.other : .this
        )
        let merge = writes.merge
        messages.perform("merge artist \(personId) with \(otherId)") {
            try await merge(personId, otherId, kept)
        }
        dismiss()
    }
}
