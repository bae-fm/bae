import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// A settings row the person drags by its grip to another place in its box, or
/// moves with the up and down arrow keys while the grip has the keyboard, as
/// the design system's `MacGripRow` draws one. What is under it belongs to it,
/// so a drop takes both as one row.
struct MacGripRow<Below: View>: View {
    @CountsBody(MacGripRow.self)
    private var countsBody

    @Environment(\.macRowPlacement)
    private var placement

    @State
    private var setAction = LatestActionSlot<@MainActor (Bool) -> Void>()
    @State
    private var moveAction =
        LatestActionSlot<@MainActor (VerticalEdge) -> Void>()
    @State
    private var dragAction =
        LatestActionSlot<@MainActor () -> NSItemProvider>()

    /// The row's name.
    let title: String
    let note: LocalizedStringKey
    /// What the rows are ordered in, which the grip's and the switch's names
    /// say after the row's.
    let list: String
    let isOn: Bool
    /// Whether the switch can be moved.
    let canChange: Bool
    /// Takes the value the person turns the switch to.
    let set: @MainActor (Bool) -> Void
    /// Moves the row one place towards `edge`; a row already at that end
    /// stays.
    let move: @MainActor (VerticalEdge) -> Void
    /// What a drag of the grip carries.
    let drag: @MainActor () -> NSItemProvider
    /// What belongs under the row, such as the key a source asks for.
    @ViewBuilder
    let below: Below

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if let placement {
            // The row places itself, so that the whole of its place in the box
            // takes a drop and the line of one lies between two rows. What is
            // under it keeps the space a `MacNested` has below it.
            VStack(spacing: 0) {
                row.placedInRow(placement)
                below
                    .padding(.horizontal, placement.insets.leading)
                    .padding(.bottom, ThemeSpace.group)
            }
            .contentShape(Rectangle())
            .containerValue(\.placesItselfInRow, true)
        }
        else {
            VStack(spacing: 0) {
                row
                below
            }
        }
    }

    private var row: some View {
        MacRow {
            MacSwitch("\(title), \(list)", isOn: isOn, set: setAction.keep(set))
                .disabled(!canChange)
        } label: {
            Text(verbatim: title)
        }
        .note(Text(note))
        .lead {
            // The grip's actions keep their identity, so that a change of the
            // row's place or switch leaves the grip as it is.
            MacGrip(
                title: title,
                note: note,
                list: list,
                move: moveAction.keep(move),
                drag: dragAction.keep(drag)
            )
        }
    }
}

/// The handle before a row's name that drags the row, and takes the arrow keys
/// while it has the keyboard.
private struct MacGrip: View {
    @CountsBody(MacGrip.self)
    private var countsBody

    let title: String
    let note: LocalizedStringKey
    let list: String
    let move: LatestAction<@MainActor (VerticalEdge) -> Void>
    let drag: LatestAction<@MainActor () -> NSItemProvider>

    @FocusState
    private var focused: Bool

    /// The space round the glyph that a press and the focus ring take, which
    /// takes no room in the row.
    private static let reach = ThemeSpace.compact

    var body: some View {
        Image(systemName: "equal")
            .themeIcon(.medium)
            .foregroundStyle(Theme.textTertiary)
            .padding(Self.reach)
            .contentShape(Rectangle())
            // The element comes before the focus, so that it has the focus a
            // screen reader reads.
            .accessibilityElement()
            // The row ranks its name before what leads it, and the grip is
            // drawn before the name, so a screen reader reads it first.
            .accessibilitySortPriority(2)
            .accessibilityLabel(Text("Move \(title), \(list)"))
            .accessibilityAddTraits(.isButton)
            .accessibilityAction(named: Text("Move up")) { move.run(.top) }
            .accessibilityAction(named: Text("Move down")) {
                move.run(.bottom)
            }
            .accentFocusRing(focused, cornerRadius: ThemeRadius.control)
            .focusable(interactions: .activate)
            .focused($focused)
            .focusEffectDisabled()
            .pointerStyle(.grabIdle)
            .onKeyPress(.upArrow) {
                move.run(.top)
                return .handled
            }
            .onKeyPress(.downArrow) {
                move.run(.bottom)
                return .handled
            }
            .onDrag({ drag.run() }) {
                MacDraggedRow(title: title, note: note)
            }
            .padding(-Self.reach)
            .countsLayout(countsBody)
    }
}

/// The picture of a row that follows the pointer while the person drags it.
private struct MacDraggedRow: View {
    @CountsBody(MacDraggedRow.self)
    private var countsBody

    let title: String
    let note: LocalizedStringKey

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            Text(verbatim: title)
                .themeText(.body)
                .foregroundStyle(Theme.textPrimary)
            Text(note)
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
        }
        .padding(ThemeSpace.group)
        .background(
            Theme.surface,
            in: RoundedRectangle(cornerRadius: ThemeRadius.control)
        )
        .countsLayout(countsBody)
    }
}
