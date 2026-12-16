import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

extension View {
    /// Open the full section and give it to the view once the first rows
    /// and the count that sizes the list arrive.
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
                list?.cancel()
                list = nil
                let opened = PersonSectionList(
                    reads: reads,
                    personId: personId,
                    kind: kind,
                    onError: onError
                )
                await opened.loadInitial()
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
