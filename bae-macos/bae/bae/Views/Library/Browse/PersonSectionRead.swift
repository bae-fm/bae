import BaeKit
import SwiftUI

extension View {
    /// Keep `list` the live read of `kind`'s rows on the page of `artistId`
    /// while this view shows: a change of `artistId` or `kind` reads the
    /// new section, and the view going ends the read.
    func readsPersonSection(
        _ list: Binding<PersonSectionList?>,
        artistId: String,
        kind: BridgePersonSectionKind,
        reads: PersonPageReads,
        onError: @escaping (any Error) -> Void
    ) -> some View {
        modifier(
            PersonSectionRead(
                list: list,
                artistId: artistId,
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
    let artistId: String
    let kind: BridgePersonSectionKind
    let reads: PersonPageReads
    let onError: (any Error) -> Void

    private struct ReadKey: Hashable {
        let artistId: String
        let title: String
    }

    func body(content: Content) -> some View {
        content
            .task(id: ReadKey(artistId: artistId, title: kind.title)) {
                list?.cancel()
                let opened = PersonSectionList(
                    reads: reads,
                    artistId: artistId,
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
