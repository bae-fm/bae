import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// One library mode's sort criteria as pills, with a "+" menu that appends an
/// unused field; precedence is the order the pills were added.
public struct MacSortCriteria<Criterion: SortCriterionRepresentable>: View {
    @CountsBody(MacSortCriteria.self)
    private var countsBody

    private let criteria: [Criterion]
    private let canRemove: Bool
    private let onAdd: (Criterion.Field) -> Void
    private let onReplace: (Criterion.Field, Criterion.Field) -> Void
    private let onSetDirection: (Criterion.Field, BridgeSortDirection) -> Void
    private let onRemove: (Criterion.Field) -> Void

    public init(
        criteria: [Criterion],
        canRemove: Bool,
        onAdd: @escaping (Criterion.Field) -> Void,
        onReplace: @escaping (Criterion.Field, Criterion.Field) -> Void,
        onSetDirection:
            @escaping (Criterion.Field, BridgeSortDirection) -> Void,
        onRemove: @escaping (Criterion.Field) -> Void
    ) {
        self.criteria = criteria
        self.canRemove = canRemove
        self.onAdd = onAdd
        self.onReplace = onReplace
        self.onSetDirection = onSetDirection
        self.onRemove = onRemove
    }

    public var body: some View {
        let usedFields = Set(criteria.map(\.field))
        HStack(spacing: ThemeSpace.related) {
            ForEach(criteria, id: \.field) { criterion in
                let field = criterion.field
                MacSortPill(
                    criterion: criterion,
                    takenFields: usedFields.subtracting([field]),
                    canRemove: canRemove,
                    onSetField: { onReplace(field, $0) },
                    onSetDirection: { onSetDirection(field, $0) },
                    onRemove: { onRemove(field) }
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
                                onAdd(field)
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
