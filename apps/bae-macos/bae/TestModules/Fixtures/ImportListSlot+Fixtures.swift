import BaeKit
import Foundation
import SwiftUI

@testable import MacServices

extension ImportListSlot {
    /// A slot over a fixed set of items, for shots and tests, with the
    /// fixtures' pending filter entries.
    public static func preview(
        importStore: ImportStore,
        uiStore: UiStore,
        items: [BridgeImportListItem],
        tabCounts: BridgeTriageTabCounts = BridgeTriageTabCounts(
            pending: 0,
            done: 0,
            skipped: 0
        ),
        selection: ImportSelection = ImportSelection(),
        narrowed: BridgeNarrowedCount? = nil
    ) -> ImportListSlot {
        importStore.applyPendingFilterEntries(
            PreviewData.pendingFilterEntries()
        )
        return seededWithItems(
            importStore: importStore,
            uiStore: uiStore,
            items: items,
            tabCounts: tabCounts,
            selection: selection,
            narrowed: narrowed
        )
    }
}
