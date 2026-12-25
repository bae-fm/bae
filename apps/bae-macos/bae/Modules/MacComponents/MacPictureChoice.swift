import BaeKit
import BaeKitViews
import SwiftUI

/// A choice of two or three options that each show what they change, as
/// macOS's Appearance settings show Light and Dark: each option's picture
/// stands over a radio and the option's name, and the chosen picture has the
/// accent ring. Clicking a picture or its name chooses the option. VoiceOver
/// reads the options as one radio group named `label`, one radio button for
/// each option, with the chosen one selected.
public struct MacPictureChoice<Value: Hashable, Picture: View>: View {
    @CountsBody(MacPictureChoice.self)
    private var countsBody

    /// The group's name, which VoiceOver reads.
    let label: String
    /// The options, in the order they are drawn.
    let values: [Value]
    let selected: Value
    let title: (Value) -> String
    let onSelect: (Value) -> Void
    @ViewBuilder
    let picture: (Value) -> Picture

    @Environment(\.accentChoice)
    private var accent

    /// Where each option is, in the group's own space, for the radio buttons
    /// that assistive technology reads.
    @State
    private var frames: [Value: CGRect] = [:]

    private var keyboard = ChoiceKeyboard<Value>()

    public init(
        label: String,
        values: [Value],
        selected: Value,
        title: @escaping (Value) -> String,
        onSelect: @escaping (Value) -> Void,
        @ViewBuilder picture: @escaping (Value) -> Picture
    ) {
        self.label = label
        self.values = values
        self.selected = selected
        self.title = title
        self.onSelect = onSelect
        self.picture = picture
    }

    private static var space: String { "picture-choice" }

    /// From a picture's edge to the inside of its ring.
    private static var ringGap: CGFloat { 2 }
    private static var ringWidth: CGFloat { 2 }

    public var body: some View {
        HStack(alignment: .top, spacing: ThemeSpace.section) {
            ForEach(Array(values.enumerated()), id: \.element) {
                place,
                value in
                option(place, value)
            }
        }
        .coordinateSpace(.named(Self.space))
        .accessibilityHidden(true)
        .overlay {
            MacRadioGroupAccessibility(
                groupLabel: label,
                labels: values.map(title),
                frames: values.map { frames[$0] },
                selectedIndex: selectedIndex,
                select: { onSelect(values[$0]) }
            )
        }
        .countsLayout(countsBody)
    }

    /// The chosen option's place among the options.
    private var selectedIndex: Int {
        guard let index = values.firstIndex(of: selected) else {
            preconditionFailure("the chosen option is one of the options")
        }
        return index
    }

    private func option(_ place: Int, _ value: Value) -> some View {
        let chosen = value == selected
        let space = Self.space
        return Button {
            onSelect(value)
        } label: {
            VStack(spacing: ThemeSpace.related) {
                picture(value)
                    .overlay {
                        RoundedRectangle(
                            cornerRadius: ThemeRadius.control
                                + Self.ringGap + Self.ringWidth / 2
                        )
                        .stroke(
                            accent.fillColor,
                            lineWidth: Self.ringWidth
                        )
                        .padding(-(Self.ringGap + Self.ringWidth / 2))
                        .opacity(chosen ? 1 : 0)
                    }
                HStack(spacing: ThemeSpace.compact) {
                    MacRadioMark(checked: chosen)
                    Text(verbatim: title(value))
                        .themeText(.body)
                        .foregroundStyle(Theme.textPrimary)
                }
            }
            .contentShape(Rectangle())
            .onGeometryChange(for: CGRect.self) {
                $0.frame(in: .named(space))
            } action: {
                frames[value] = $0
            }
        }
        .buttonStyle(PlainButtonLook())
        .focusable(false)
        .choiceKeys(
            at: place,
            of: values,
            selected: selected,
            keyboard: keyboard,
            choose: { onSelect(values[$0]) }
        )
    }
}
