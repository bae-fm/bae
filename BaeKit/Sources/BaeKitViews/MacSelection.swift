import BaeKit
import SwiftUI

/// The solid accent selection for a choice row or Settings pane.
private struct MacSelection<Outline: Shape>: ViewModifier {
    let selected: Bool
    let outline: Outline

    @Environment(\.accentChoice)
    private var accent

    func body(content: Content) -> some View {
        content
            .foregroundStyle(MacSelectionText.primary(selected))
            .environment(\.chipsOnFill, selected)
            .background(
                selected ? accent.buttonColor : Color.clear,
                in: outline
            )
    }
}

/// The colours of a choice row's text, on the accent selection when the row
/// is selected: on-fill for the name, and on-fill-secondary for the lines
/// that are secondary or tertiary off the fill.
public enum MacSelectionText {
    public static func primary(_ selected: Bool) -> Color {
        selected ? Theme.onFill : Theme.textPrimary
    }

    public static func secondary(_ selected: Bool) -> Color {
        selected ? Theme.onFillSecondary : Theme.textSecondary
    }

    public static func tertiary(_ selected: Bool) -> Color {
        selected ? Theme.onFillSecondary : Theme.textTertiary
    }
}

extension View {
    /// Draws a solid accent selection within the caller's outline.
    public func macSelection(
        _ selected: Bool,
        in outline: some Shape
    ) -> some View {
        modifier(MacSelection(selected: selected, outline: outline))
    }
}
