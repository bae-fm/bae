import BaeKit
import BaeKitViews
import SwiftUI

/// A segmented control, as UISegmentedControl draws one: its `options` on the
/// control's fill, the `selection` on a raised segment, and a tap on another
/// segment asks `select` to choose it. `wide` stretches it
/// across its space, its segments sharing the width equally and cutting a
/// label that does not fit with "…". `label` names the choice to VoiceOver,
/// which reads the system's segmented picker.
///
/// bae draws its own because the system's draws each segment as a capsule on
/// a glass track, where the design system's segments are rounded rectangles
/// on the tile colour.
public struct IosSegmentedControl<Option: Hashable>: View {
    @CountsBody(IosSegmentedControl.self)
    private var countsBody

    private let label: Text
    private let options: [Option]
    private let selection: Option
    private let select: (Option) -> Void
    private let isWide: Bool
    private let words: (Option) -> Text

    /// The control's height, and the least width of a segment's label: the
    /// preview's segment is 72 points of label with its padding outside.
    private static var height: CGFloat { 32 }
    private static var labelMinWidth: CGFloat { 72 }
    /// The board's raised segment shadow is 0 2px 4px.
    private static var shadowBlur: CGFloat { 4 }
    private static var shadowOffset: CGFloat { 2 }

    /// A control of state its caller keeps, such as a page's filter.
    public init(
        _ label: Text,
        options: [Option],
        selection: Binding<Option>,
        wide: Bool = false,
        words: @escaping (Option) -> Text
    ) {
        self.init(
            label,
            options: options,
            selection: selection.wrappedValue,
            onSelect: { selection.wrappedValue = $0 },
            wide: wide,
            words: words
        )
    }

    /// A control of a value that a read shows and a write changes. It takes
    /// the value and the write rather than a binding built from closures,
    /// which SwiftUI cannot compare: it would find such a binding changed and
    /// run the control's body on each update of the window.
    public init(
        _ label: Text,
        options: [Option],
        selection: Option,
        onSelect: @escaping (Option) -> Void,
        wide: Bool = false,
        words: @escaping (Option) -> Text
    ) {
        self.label = label
        self.options = options
        self.selection = selection
        self.select = onSelect
        self.isWide = wide
        self.words = words
    }

    public var body: some View {
        HStack(spacing: 0) {
            ForEach(options, id: \.self) { option in
                segment(option)
            }
        }
        .padding(ThemeSpace.hairline)
        .frame(height: Self.height)
        .background(Theme.tile, in: .rect(cornerRadius: ThemeRadius.field))
        .fixedSize(horizontal: !isWide, vertical: false)
        .countedAnimation(.snappy, value: selection)
        .accessibilityRepresentation {
            Picker(selection: Binding(get: { selection }, set: select)) {
                ForEach(options, id: \.self) { option in
                    words(option).tag(option)
                }
            } label: {
                label
            }
            .pickerStyle(.segmented)
            .accessibilityLabel(label)
            // The picker VoiceOver reads takes the drawn control's box.
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .countsLayout(countsBody)
    }

    private func segment(_ option: Option) -> some View {
        let isChosen = option == selection
        return words(option)
            .font(
                ThemeText.detail.font.weight(
                    isChosen ? ThemeText.heading.weight : ThemeText.detail.weight
                )
            )
            .foregroundStyle(Theme.textPrimary)
            .lineLimit(1)
            .truncationMode(.tail)
            .frame(minWidth: isWide ? 0 : Self.labelMinWidth)
            .padding(
                .horizontal,
                isWide ? ThemeSpace.compact : ThemeSpace.group
            )
            .frame(
                maxWidth: isWide ? .infinity : nil,
                maxHeight: .infinity
            )
            .background {
                ShadowedFace(
                    cornerRadius: ThemeRadius.control,
                    blur: Self.shadowBlur,
                    offset: Self.shadowOffset
                )
                .opacity(isChosen ? 1 : 0)
            }
            .contentShape(.rect)
            .onTapGesture { select(option) }
    }
}
