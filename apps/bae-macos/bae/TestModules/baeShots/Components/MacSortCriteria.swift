import BaeKit
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness
@testable import SortPills

extension ShotScene {
    /// `MacSortCriteria`, one pill per sort field.
    public static let macSortCriteriaScenes: [ShotScene] = [
        component("mac.component.sort-criteria.one", height: 60) {
            MacSortCriteria(
                criteria: {
                    [
                        BridgeSortCriterion(
                            field: .dateAdded,
                            direction: .descending
                        )
                    ]
                },
                updateCriteria: { _ in }
            )
        },
        component("mac.component.sort-criteria.two", height: 60) {
            MacSortCriteria(
                criteria: {
                    [
                        BridgeSortCriterion(
                            field: .artist,
                            direction: .ascending
                        ),
                        BridgeSortCriterion(
                            field: .year,
                            direction: .descending
                        ),
                    ]
                },
                updateCriteria: { _ in }
            )
        },
        component("mac.component.sort-criteria.every-field", height: 60) {
            MacSortCriteria(
                criteria: {
                    [
                        BridgeSortCriterion(
                            field: .artist,
                            direction: .ascending
                        ),
                        BridgeSortCriterion(
                            field: .year,
                            direction: .descending
                        ),
                        BridgeSortCriterion(
                            field: .title,
                            direction: .ascending
                        ),
                        BridgeSortCriterion(
                            field: .dateAdded,
                            direction: .descending
                        ),
                    ]
                },
                updateCriteria: { _ in }
            )
        },
    ]
}
