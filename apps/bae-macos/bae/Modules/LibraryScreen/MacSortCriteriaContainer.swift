import BaeKit
import BaeKitViews
import MacServices
import SortPills
import SwiftUI

/// Feeds one browse slot's sort choices to the sort row.
struct MacSortCriteriaContainer<
    List: WarmList,
    Criterion: SortCriterionRepresentable & Codable
>: View {
    @CountsBody(MacSortCriteriaContainer.self)
    private var countsBody

    @Environment(UiStore.self)
    private var uiStore
    @Environment(BugReports.self)
    private var bugReports

    let slot: BrowseListSlot<List, Criterion>

    var body: some View {
        MacSortCriteria(
            choices: slot.sortChoices,
            onAdd: slot.addSortCriterion,
            onReplace: { field, replacement in
                edit {
                    try slot.replaceSortCriterion(
                        field,
                        with: replacement,
                        reportingTo: bugReports
                    )
                }
            },
            onSetDirection: { field, direction in
                edit {
                    try slot.setSortDirection(
                        direction,
                        for: field,
                        reportingTo: bugReports
                    )
                }
            },
            onRemove: slot.removeSortCriterion
        )
        .countsLayout(countsBody)
    }

    private func edit(_ action: () throws -> Void) {
        do {
            try action()
        }
        catch {
            uiStore.showError(error)
        }
    }
}
