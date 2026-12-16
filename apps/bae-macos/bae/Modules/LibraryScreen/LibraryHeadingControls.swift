import BaeKit
import BaeKitViews
import LibraryKit
import MacServices
import SortPills
import SwiftUI

/// The controls at the end of the library's heading: the shown view's
/// sorting, and the albums' grouping. The heading keeps the root it gave this
/// view, so the view reads the shown view and its sorting itself.
struct LibraryHeadingControls: View {
    @CountsBody(LibraryHeadingControls.self)
    private var countsBody

    @Environment(UiStore.self)
    private var uiStore
    @Environment(LibraryBrowseSession.self)
    private var session
    @Environment(BugReports.self)
    private var bugReports

    var body: some View {
        Group {
            switch uiStore.libraryBrowserMode {
            case .albums:
                MacCheckbox(
                    "Group by artist",
                    isOn: Binding(
                        get: { session.albumGrouping.byArtist },
                        set: { session.setGroupAlbumsByArtist($0) }
                    )
                )
                sortControls(session.albums)
            case .composers:
                sortControls(session.composers)
            case .artists:
                sortControls(session.artists)
            }
        }
        .countsLayout(countsBody)
    }
    private func sortControls<
        List: WarmList,
        Criterion: SortCriterionRepresentable & Codable
    >(
        _ slot: BrowseListSlot<List, Criterion>
    ) -> some View {
        MacSortCriteria(
            criteria: slot.sortCriteria,
            canRemove: slot.canRemoveSortCriterion,
            onAdd: slot.addSortCriterion,
            onReplace: slot.replaceSortCriterion,
            onSetDirection: { field, direction in
                do {
                    try slot.setSortDirection(
                        direction,
                        for: field,
                        reportingTo: bugReports
                    )
                }
                catch {
                    uiStore.showError(error)
                }
            },
            onRemove: slot.removeSortCriterion
        )
    }
}
