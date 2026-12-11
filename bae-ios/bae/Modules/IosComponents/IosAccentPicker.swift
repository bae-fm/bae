import BaeKit
import BaeKitViews
import SwiftUI

/// The accents as swatches spread across a list's row, in the Appearance
/// settings: a disc of each colour, the `selected` one ringed, which a tap
/// chooses. VoiceOver reads the swatches as one choice named Accent, each by
/// its accent's name.
public struct IosAccentPicker: View {
    @CountsBody(IosAccentPicker.self)
    private var countsBody

    private let selected: AccentChoice
    private let onSelect: (AccentChoice) -> Void

    /// A swatch's side, as the board draws it.
    private static var swatch: CGFloat { 30 }
    /// The surface's gap around the chosen swatch, then the ring's width.
    private static var ringGap: CGFloat { 3 }
    private static var ringWidth: CGFloat { 2 }

    public init(selected: AccentChoice, onSelect: @escaping (AccentChoice) -> Void) {
        self.selected = selected
        self.onSelect = onSelect
    }

    public var body: some View {
        HStack(spacing: 0) {
            ForEach(Array(AccentChoice.allCases.enumerated()), id: \.element) { index, accent in
                if index > 0 {
                    Spacer(minLength: ThemeSpace.related)
                }
                swatch(accent)
            }
        }
        // Each swatch's press target runs past its disc to the hit target's
        // size, so the row's inset shrinks by the same to keep the discs
        // where the board draws them.
        .padding(ThemeSpace.edge - (ThemeSize.hitTarget - Self.swatch) / 2)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Text("Accent"))
        .countsLayout(countsBody)
    }

    private func swatch(_ accent: AccentChoice) -> some View {
        let isChosen = accent == selected
        return Button {
            onSelect(accent)
        } label: {
            Circle()
                .fill(accent.fillColor)
                .frame(width: Self.swatch, height: Self.swatch)
                .overlay {
                    Circle()
                        .strokeBorder(Theme.textPrimary, lineWidth: Self.ringWidth)
                        .padding(-(Self.ringGap + Self.ringWidth))
                        .opacity(isChosen ? 1 : 0)
                }
                .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
                .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(Text(verbatim: accent.title))
        .accessibilityAddTraits(isChosen ? .isSelected : [])
    }
}
