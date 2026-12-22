import BaeKit
import BaeKitServices
import Foundation
import ScratchDefaults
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
        let extra = LibraryListCount.Extra.importing(
            narrowed: narrowed,
            tabs: tabCounts
        )
        let handle = ImportListHandle.fixed(
            items: items,
            tab: uiStore.importCandidateTab,
            extra: extra
        )
        let slot = ImportListSlot(
            importStore: importStore,
            uiStore: uiStore,
            selection: selection,
            defaults: ScratchDefaults(),
            makeHandle: { handle }
        )
        slot.showPreloaded(items, extra: extra, from: handle)
        return slot
    }
}
