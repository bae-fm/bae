import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

extension View {
    /// Open the full section. Give the view the list as soon as its count
    /// sizes the row positions or an initial read fails.
    func readsPersonSection(
        _ list: Binding<PersonSectionList?>,
        personId: String,
        kind: BridgePersonSectionKind,
        reads: PersonReads,
        onError: @escaping (any Error) -> Void
    ) -> some View {
        modifier(
            PersonSectionRead(
                list: list,
                personId: personId,
                kind: kind,
                reads: reads,
                onError: onError
            )
        )
    }
}

private struct PersonSectionRead: ViewModifier {
    @Binding
    var list: PersonSectionList?
    let personId: String
    let kind: BridgePersonSectionKind
    let reads: PersonReads
    let onError: (any Error) -> Void

    private struct ReadKey: Hashable {
        // periphery:ignore - a `.readTask(id:)` identity: compared, never read.
        let personId: String
        // periphery:ignore - a `.readTask(id:)` identity: compared, never read.
        let kind: BridgePersonSectionKind
    }

    func body(content: Content) -> some View {
        content
            .readTask(id: ReadKey(personId: personId, kind: kind)) {
                guard !Task.isCancelled, list == nil else { return }
                let opened = PersonSectionList(
                    reads: reads,
                    personId: personId,
                    kind: kind,
                    onError: onError
                )
                opened.startInitialLoad()
                await opened.waitForCount()
                if Task.isCancelled {
                    opened.cancel()
                    return
                }
                list = opened
            }
            .onDisappear {
                list?.cancel()
                list = nil
            }
    }
}

/// Shows an initial read failure beside the section's rows. `look` is the
/// box in a section of a page, and the centred notice where the list is the
/// whole view.
struct PersonSectionReadNotice: View {
    @CountsBody(PersonSectionReadNotice.self)
    private var countsBody

    let list: PersonSectionList
    let look: NoticeLook

    var body: some View {
        Group {
            if let error = list.initialLoadError {
                MacNotice(
                    error: error,
                    look: look,
                    action: error.retryAction { list.startInitialLoad() }
                )
            }
        }
        .countsLayout(countsBody)
    }
}
