import BaeKit
import BaeKitServices
import Foundation
import SwiftUI

@testable import MacServices
@testable import ReleaseEditing

extension CandidateIdentifyRead {
    /// What a key shows once each of its reads has delivered these values:
    /// `typed` is the typed search the key holds, if any, and the form
    /// suggests no clues.
    static func delivered(
        runtime: BridgeCandidateRuntimeSnapshot,
        cards: BridgeCandidateCards,
        typed: TypedSearch? = nil
    ) -> CandidateIdentifyRead {
        CandidateIdentifyRead(
            runtime: LibraryProjectionState(value: runtime, delivered: true),
            cards: LibraryProjectionState(value: cards, delivered: true),
            searchHead: LibraryProjectionState(
                value: BridgeSearchHead(
                    typed: typed?.head,
                    signals: nil,
                    artworkImage: nil
                ),
                delivered: true
            ),
            searchSources: LibraryProjectionState(
                value: BridgeSearchSources(sources: typed?.sources ?? []),
                delivered: true
            ),
            searchCards: LibraryProjectionState(
                value: BridgeSearchCards(groups: typed?.groups ?? []),
                delivered: true
            )
        )
    }
}

extension View {
    /// What the reader above takes its values from in a shot: the
    /// runtimes `runtimes` holds, by key, and the importer the views
    /// under it act through. A shot that draws a candidate's pane or
    /// the release editor's search mounts it, so it provides them and
    /// renders the same chain the app does.
    func candidateReaderPreviewEnvironment(
        runtimes: [Data: CandidateIdentifyRead] = [:]
    ) -> some View {
        self
            .environment(Importer.stub())
            .environment(\.heldCandidateIdentify, runtimes)
    }
}
