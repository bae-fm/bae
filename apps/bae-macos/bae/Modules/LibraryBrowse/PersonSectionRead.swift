import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

extension View {
    /// Keep `list` the live read of `kind`'s rows on the page of `personId`
    /// while this view shows: a change of `personId` or `kind` reads the
    /// new section, and the view going ends the read.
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
        let title: String
    }

    func body(content: Content) -> some View {
        content
            .readTask(id: ReadKey(personId: personId, title: kind.title)) {
                list?.cancel()
                let opened = PersonSectionList(
                    reads: reads,
                    personId: personId,
                    kind: kind,
                    onError: onError
                )
                list = opened
                await opened.loadInitial()
            }
            .onDisappear {
                list?.cancel()
                list = nil
            }
    }
}
