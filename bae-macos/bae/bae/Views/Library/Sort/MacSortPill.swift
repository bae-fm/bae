import BaeKit
import SwiftUI

/// The box the board gives a pill's direction arrow. An unframed symbol lays
/// out wider than the glyph the board's box holds.
private let sortArrowSize = CGSize(width: 8.5, height: 11)

/// One sort criterion as a pill: a field menu that re-points it, an arrow that
/// flips its direction, and an "x" that removes it. A field another pill sorts
/// by shows disabled in the menu.
struct MacSortPill<Criterion: SortCriterionRepresentable>: View {
    @Binding
    var criterion: Criterion
    /// Fields other pills in the row already sort by.
    let takenFields: Set<Criterion.Field>
    let canRemove: Bool
    /// Re-point this criterion at `field`; the row owns the list.
    let onSetField: (Criterion.Field) -> Void
    let onRemove: () -> Void

    var body: some View {
        HStack(spacing: ThemeSpace.compact) {
            fieldMenu
            Button {
                criterion.direction =
                    criterion.direction == .ascending ? .descending : .ascending
            } label: {
                Image(
                    systemName: criterion.direction == .ascending
                        ? "arrow.up" : "arrow.down"
                )
                .themeIcon(.small)
                .foregroundStyle(Theme.textSecondary)
                .frame(
                    width: sortArrowSize.width,
                    height: sortArrowSize.height
                )
            }
            .buttonStyle(.accentPlain)
            .accessibilityLabel(
                criterion.direction == .ascending
                    ? Text("Ascending") : Text("Descending")
            )
            .help(directionAction)
            if canRemove {
                Button(action: onRemove) {
                    Image(systemName: "xmark")
                        .themeIcon(.badge)
                        .foregroundStyle(Theme.textSecondary)
                        .frame(
                            width: ThemeIcon.badge.size,
                            height: ThemeIcon.badge.size
                        )
                }
                .buttonStyle(.accentPlain)
                .accessibilityLabel(Text("Remove sort criterion"))
                .help("Remove sort criterion")
            }
        }
        .padding(.horizontal, ThemeSpace.group)
        .padding(.vertical, ThemeSpace.compact)
        .background(
            Theme.control,
            in: RoundedRectangle(cornerRadius: ThemeRadius.control)
        )
    }

    /// Every field, the current one checked; picking it again is a no-op.
    private var fieldMenu: some View {
        MacButton(
            kind: .plain,
            menu: {
                for field in Criterion.Field.allCases {
                    MacMenuItem(
                        field.displayName,
                        checked: field == criterion.field,
                        disabled: takenFields.contains(field)
                    ) { onSetField(field) }
                }
            }
        ) {
            // One run of text, since a menu label puts its image before the
            // title and the chevron belongs after it.
            Text(criterion.field.displayName)
                .font(ThemeText.strong.font)
                + Text(verbatim: " ")
                + Text(Image(systemName: "chevron.down"))
                .font(ThemeIcon.badge.font)
                .foregroundStyle(Theme.textSecondary)
                .baselineOffset(chevronLift)
        }
        .fixedSize()
        .accessibilityLabel(Text(criterion.field.displayName))
        .help("Change sort field")
    }

    /// Raises the chevron from the middle of its own font's capitals to the
    /// middle of the field name's, where the board centers it.
    private var chevronLift: CGFloat {
        let name = ThemeText.strong.nsFont.capHeight
        let chevron = NSFont.systemFont(ofSize: ThemeIcon.badge.size).capHeight
        return (name - chevron) / 2
    }

    private var directionAction: String {
        criterion.direction == .ascending
            ? String(localized: "Sort descending")
            : String(localized: "Sort ascending")
    }
}
