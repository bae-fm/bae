import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// One library mode's sort criteria as pills, with a "+" menu that appends an
/// unused field; precedence is the order the pills were added.
public struct MacSortCriteria<Criterion: SortCriterionRepresentable>: View {
    @CountsBody(MacSortCriteria.self)
    private var countsBody

    @Binding
    var criteria: [Criterion]

    public init(
        criteria: Binding<[Criterion]>
    ) {
        _criteria = criteria
    }

    public var body: some View {
        HStack(spacing: ThemeSpace.related) {
            ForEach($criteria, id: \.field) { $criterion in
                let field = criterion.field
                MacSortPill(
                    criterion: $criterion,
                    takenFields: usedFields.subtracting([field]),
                    canRemove: criteria.count > 1,
                    onSetField: { criteria.replaceField(field, with: $0) },
                    onRemove: { criteria.removeAll { $0.field == field } },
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
                                criteria.append(
                                    Criterion(
                                        field: field,
                                        direction: .ascending
                                    )
                                )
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

    private var usedFields: Set<Criterion.Field> {
        Set(criteria.map(\.field))
    }
}
