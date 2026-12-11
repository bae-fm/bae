import BaeKit
import BaeKitViews
import SwiftUI

/// How a `MacSearchField` is drawn.
public enum MacSearchFieldKind {
    /// The title bar's rounded field.
    case search
    /// A toolbar's 160-point field, as the Storage Manager's.
    case filter
    /// A field with no box that fills the rest of its row, as the import
    /// list's filter row.
    case inline
}

/// A search or filter field: the magnifier, then the text. A search field
/// rings itself in the accent while it has focus. A disabled field is dimmed.
public struct MacSearchField: View {
    @CountsBody(MacSearchField.self)
    private var countsBody

    var kind: MacSearchFieldKind = .search
    @Binding
    var text: String
    var prompt: LocalizedStringKey
    var focused: FocusState<Bool>.Binding
    var onEscape: () -> Void = {}

    public init(
        kind: MacSearchFieldKind = .search,
        text: Binding<String>,
        prompt: LocalizedStringKey,
        focused: FocusState<Bool>.Binding,
        onEscape: @escaping () -> Void = {}
    ) {
        self.kind = kind
        _text = text
        self.prompt = prompt
        self.focused = focused
        self.onEscape = onEscape
    }

    @Environment(\.isEnabled)
    private var isEnabled

    public var body: some View {
        HStack(
            spacing: kind == .filter ? ThemeSpace.compact : ThemeSpace.related
        ) {
            glyph
            // The prompt is drawn here, since a plain field on macOS draws
            // its own in the system's placeholder colour. The title is an
            // empty String, not a literal, so it is not a localizable key.
            TextField(String(), text: $text)
                .overlay(alignment: .leading) {
                    if text.isEmpty {
                        Text(prompt)
                            .foregroundStyle(Theme.textTertiary)
                            .allowsHitTesting(false)
                            .accessibilityHidden(true)
                    }
                }
                .textFieldStyle(.plain)
                .themeText(.body)
                .foregroundStyle(textColor)
                .focused(focused)
                .accessibilityLabel(prompt)
                .accessibilityAddTraits(.isSearchField)
                .onKeyPress(.escape) {
                    onEscape()
                    return .handled
                }
        }
        .modifier(MacSearchFieldBox(kind: kind, focused: focused.wrappedValue))
        .opacity(isEnabled ? 1 : ThemeOpacity.off)
        .countsLayout(countsBody)
    }

    /// The magnifier, drawn in the box of its kind's icon role: a search
    /// field's is `medium`, a filter's and an inline
    /// field's are `small`. The title bar's and an inline field's are
    /// tertiary and a filter's is secondary.
    @ViewBuilder
    private var glyph: some View {
        let icon: ThemeIcon = kind == .search ? .medium : .small
        Image(systemName: "magnifyingglass")
            .themeIcon(icon)
            .foregroundStyle(glyphColor)
            .frame(width: icon.size, height: icon.size)
            // The field's name says what it does, so the glyph says
            // nothing more to assistive technology.
            .accessibilityHidden(true)
    }

    private var glyphColor: Color {
        switch kind {
        case .search: Theme.textTertiary
        case .filter: Theme.textSecondary
        case .inline: Theme.textTertiary
        }
    }

    /// The colour of the text typed: a filter's is secondary.
    private var textColor: Color {
        kind == .filter ? Theme.textSecondary : Theme.textPrimary
    }
}

/// The box a `MacSearchField`'s kind draws round its glyph and text.
private struct MacSearchFieldBox: ViewModifier {
    let kind: MacSearchFieldKind
    let focused: Bool

    func body(content: Content) -> some View {
        switch kind {
        case .search:
            content
                .padding(.horizontal, ThemeSpace.group)
                .frame(height: 28)
                // A sunken well like the section control's.
                .background(Capsule().fill(Theme.well))
                .overlay(
                    Capsule()
                        .strokeBorder(
                            focused ? Theme.accent : Color.clear,
                            lineWidth: 1
                        )
                        // Drawn as one image: as vector paths the ring
                        // leaves a straight bar at each end of the capsule
                        // in a capture of the view.
                        .drawingGroup()
                        .allowsHitTesting(false)
                )
                .countedAnimation(.easeInOut(duration: 0.15), value: focused)
        case .filter:
            content
                .padding(.horizontal, ThemeSpace.related)
                .frame(width: 160, height: 24, alignment: .leading)
                .background(
                    Theme.field,
                    in: RoundedRectangle(cornerRadius: ThemeRadius.field)
                )
        case .inline:
            content
        }
    }
}
