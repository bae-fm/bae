import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// One library mode's sort criteria as pills, with a "+" menu that appends an
/// unused field; precedence is the order the pills were added.
public struct MacSortCriteria<Criterion: SortCriterionRepresentable>: View {
    @CountsBody(MacSortCriteria.self)
    private var countsBody

    private let choices: SortCriterionChoices<Criterion>
    private let onAdd: (Criterion.Field) -> Void
    private let onReplace: (Criterion.Field, Criterion.Field) -> Void
    private let onSetDirection: (Criterion.Field, BridgeSortDirection) -> Void
    private let onRemove: (Criterion.Field) -> Void

    public init(
        choices: SortCriterionChoices<Criterion>,
        onAdd: @escaping (Criterion.Field) -> Void,
        onReplace: @escaping (Criterion.Field, Criterion.Field) -> Void,
        onSetDirection:
            @escaping (Criterion.Field, BridgeSortDirection) -> Void,
        onRemove: @escaping (Criterion.Field) -> Void
    ) {
        self.choices = choices
        self.onAdd = onAdd
        self.onReplace = onReplace
        self.onSetDirection = onSetDirection
        self.onRemove = onRemove
    }

    public var body: some View {
        HStack(spacing: ThemeSpace.related) {
            ForEach(choices.pills, id: \.criterion.field) { pill in
                let field = pill.criterion.field
                MacSortPill(
                    criterion: pill.criterion,
                    takenFields: pill.takenFields,
                    canRemove: choices.canRemove,
                    onSetField: { onReplace(field, $0) },
                    onSetDirection: { onSetDirection(field, $0) },
                    onRemove: { onRemove(field) }
                )
            }
            if !choices.availableFields.isEmpty {
                let label: LocalizedStringKey = "Add sort criterion"
                MacButton(
                    kind: .plain,
                    menu: {
                        for field in choices.availableFields {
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
