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
public struct MacSearchField: View, @MainActor Equatable {
    @CountsBody(MacSearchField.self)
    private var countsBody

    var kind: MacSearchFieldKind = .search
    /// The text the field shows, as its caller read it. The caller reads the
    /// text where it holds it, so a change to the text runs the caller and
    /// then this field.
    let text: String
    /// Where the person's typing goes (`TextEdits`).
    let edits: TextEdits
    var prompt: LocalizedStringKey
    var focused: FocusState<Bool>.Binding
    var onEscape: () -> Void = {}

    public init(
        kind: MacSearchFieldKind = .search,
        edits: TextEdits,
        prompt: LocalizedStringKey,
        focused: FocusState<Bool>.Binding,
        onEscape: @escaping () -> Void = {}
    ) {
        self.kind = kind
        text = edits.binding.wrappedValue
        self.edits = edits
        self.prompt = prompt
        self.focused = focused
        self.onEscape = onEscape
    }

    @Environment(\.isEnabled)
    private var isEnabled

    /// Two fields are equal when they show the same thing: kind, text,
    /// prompt and focus. The escape closure stays out of the comparison, as
    /// the autocomplete field's closures do, so a parent's body run that
    /// changes none of these runs no body here.
    public static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.kind == rhs.kind && lhs.text == rhs.text
            && lhs.prompt == rhs.prompt
            && lhs.focused.wrappedValue == rhs.focused.wrappedValue
    }

    public var body: some View {
        HStack(
            spacing: kind == .filter ? ThemeSpace.compact : ThemeSpace.related
        ) {
            glyph
            // The prompt is drawn here, since a plain field on macOS draws
            // its own in the system's placeholder colour. The title is an
            // empty String, not a literal, so it is not a localizable key.
            TextField(String(), text: edits.binding)
                .fieldText(edits.binding, .body, color: textColor)
                .overlay(alignment: .leading) {
                    if text.isEmpty {
                        Text(prompt)
                            .themeText(.body)
                            .foregroundStyle(Theme.textTertiary)
                            .allowsHitTesting(false)
                            .accessibilityHidden(true)
                    }
                }
                .textFieldStyle(.plain)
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
                .overlay(FocusRingOutline(shown: focused))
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

/// The binding a text field's typing goes to, inside a value so that SwiftUI
/// never updates it as a binding of a view that passes it on: SwiftUI updates
/// each binding a view holds at each change of the window's environment, such
/// as the window becoming key, and finds a binding to a store or one made of
/// closures changed each time. A view that shows the text reads it from
/// `binding` in its own body, so a new text runs that view.
public struct TextEdits {
    public let binding: Binding<String>

    public init(_ binding: Binding<String>) {
        self.binding = binding
    }
}
