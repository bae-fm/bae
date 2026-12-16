import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// One library mode's sort criteria as pills, with a "+" menu that appends an
/// unused field; precedence is the order the pills were added.
public struct MacSortCriteria<Criterion: SortCriterionRepresentable>: View {
    @CountsBody(MacSortCriteria.self)
    private var countsBody

    private let criteria: () -> [Criterion]
    private let updateCriteria: ((inout [Criterion]) -> Void) -> Void

    public init(
        criteria: @escaping () -> [Criterion],
        updateCriteria: @escaping ((inout [Criterion]) -> Void) -> Void
    ) {
        self.criteria = criteria
        self.updateCriteria = updateCriteria
    }

    public var body: some View {
        let shown = criteria()
        let usedFields = Set(shown.map(\.field))
        HStack(spacing: ThemeSpace.related) {
            ForEach(shown, id: \.field) { criterion in
                let field = criterion.field
                MacSortPill(
                    criterion: criterion,
                    takenFields: usedFields.subtracting([field]),
                    canRemove: shown.count > 1,
                    onSetField: { replacement in
                        updateCriteria {
                            $0.replaceField(field, with: replacement)
                        }
                    },
                    onSetDirection: { direction in
                        updateCriteria { criteria in
                            if let index = criteria.firstIndex(where: {
                                $0.field == field
                            }) {
                                criteria[index].direction = direction
                            }
                        }
                    },
                    onRemove: {
                        updateCriteria { criteria in
                            guard criteria.count > 1 else { return }
                            criteria.removeAll { $0.field == field }
                        }
                    }
                )
            }
            let unused = Criterion.Field.allCases.filter {
                !usedFields.contains($0)
            }
            if !unused.isEmpty {
                let label: LocalizedStringKey = "Add sort criterion"
                MacButton(
                    kind: .plain,
                    menu: {
                        for field in unused {
                            MacMenuItem(field.displayName) {
                                updateCriteria { criteria in
                                    guard
                                        !criteria.contains(where: {
                                            $0.field == field
                                        })
                                    else {
                                        return
                                    }
                                    criteria.append(
                                        Criterion(
                                            field: field,
                                            direction: .ascending
                                        )
                                    )
                                }
                            }
                        }
                    }
                ) {
                    SortSymbol(
                        systemName: "plus",
                        icon: .medium,
                        size: CGSize(
                            width: ThemeSize.hitTarget,
                            height: ThemeSize.hitTarget
                        )
                    )
                    .background(
                        Theme.control,
                        in: RoundedRectangle(
                            cornerRadius: ThemeRadius.control
                        )
                    )
                }
                .fixedSize()
                .help(label)
                .accessibilityLabel(label)
            }
        }
        .countsLayout(countsBody)
    }
}
