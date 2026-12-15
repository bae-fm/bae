import BaeKit
import BaeKitViews
import SwiftUI

/// Hover treatment for icon-only buttons; a glyph color set on the label wins
/// over this one. A button that is on (shuffle, repeat, an open queue, an
/// active cast) draws its glyph in the accent on an accent tint, which hover
/// leaves as it is.
public struct IconHoverButtonStyle: ButtonStyle {
    var isOn = false
    /// Draws the glyph in tertiary text at rest.
    var faint = false

    public init(
        isOn: Bool = false,
        faint: Bool = false
    ) {
        self.isOn = isOn
        self.faint = faint
    }

    public func makeBody(configuration: Configuration) -> some View {
        Hovering(configuration: configuration, isOn: isOn, faint: faint)
    }

    private struct Hovering: View {
        @CountsBody(Hovering.self)
        private var countsBody

        let configuration: Configuration
        let isOn: Bool
        let faint: Bool
        @Environment(\.isEnabled)
        private var isEnabled
        @State
        private var hovering = false

        var body: some View {
            configuration.label
                .foregroundStyle(
                    isOn
                        ? Theme.accent
                        : hovering && isEnabled
                            ? Theme.textPrimary
                            : faint
                                ? Theme.textTertiary : Theme.textSecondary
                )
                .background(
                    RoundedRectangle(cornerRadius: ThemeRadius.control)
                        .fill(
                            isOn
                                ? Theme.accentSoft
                                : hovering && isEnabled
                                    ? Theme.hover : Color.clear
                        ),
                )
                .opacity(
                    isEnabled
                        ? configuration.isPressed ? 0.6 : 1 : ThemeOpacity.off
                )
                .onHover { hovering = $0 }
                .countsLayout(countsBody)
        }
    }
}
