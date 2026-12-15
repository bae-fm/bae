import BaeKit
import BaeKitViews
import SwiftUI

/// The place pop-up of a CUE sheet's caption: which of the release's sides
/// and discs the sheet's tracks are on, each named by its heading, or
/// Ignored.
public struct SheetPlaceMenu: View {
    @CountsBody(SheetPlaceMenu.self)
    private var countsBody

    /// The sides and discs the pop-up offers, in order.
    let choices: [BridgeSheetSideChoice]
    /// The side or disc the sheet is on, with its heading; `nil` where the
    /// sheet is ignored, or an import leaves its tracks out.
    let assigned: BridgeSheetSideChoice?
    let onAssign: (BridgeSheetPlace) -> Void

    @State
    private var hovering = false

    public init(
        choices: [BridgeSheetSideChoice],
        assigned: BridgeSheetSideChoice?,
        onAssign: @escaping (BridgeSheetPlace) -> Void
    ) {
        self.choices = choices
        self.assigned = assigned
        self.onAssign = onAssign
    }

    public var body: some View {
        MacButton(
            kind: .plain,
            menu: {
                for choice in choices {
                    MacMenuItem(
                        verbatim: choice.heading.headingText,
                        checked: assigned?.side == choice.side
                    ) { onAssign(.on(side: choice.side)) }
                }
                if !choices.isEmpty {
                    MacMenuItem.divider
                }
                MacMenuItem(
                    verbatim: localizedCoreString("ui.import.sheet.ignored"),
                    checked: assigned == nil
                ) { onAssign(.ignored) }
            }
        ) {
            HStack(spacing: ThemeSpace.inline) {
                Text(assignmentText)
                    .themeText(.strong)
                // The chevron takes the width SwiftUI lays the symbol out
                // in, and the label's colour, as the board's does.
                Image(systemName: "chevron.down")
                    .themeIcon(.badge)
                    .foregroundStyle(Theme.textPrimary)
            }
            .padding(.horizontal, ThemeSpace.compact)
            .padding(.vertical, ThemeSpace.line)
            .background(
                hovering ? Theme.pressed : Theme.hover,
                in: RoundedRectangle(cornerRadius: ThemeRadius.chip)
            )
        }
        .fixedSize()
        .onHover { hovering = $0 }
        .help(localizedCoreString("ui.import.sheet.place_help"))
        .accessibilityLabel(String(localized: "Side or disc"))
        .accessibilityValue(Text(verbatim: assignmentText))
        .countsLayout(countsBody)
    }

    /// The heading of the side or disc the sheet is on, or *Ignored*.
    private var assignmentText: String {
        guard let assigned else {
            return localizedCoreString("ui.import.sheet.ignored")
        }
        return assigned.heading.headingText
    }
}
