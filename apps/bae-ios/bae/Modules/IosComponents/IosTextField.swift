import BaeKit
import BaeKitViews
import SwiftUI

/// A text field as a row of an `IosList`: its text, or its `placeholder` in
/// tertiary text, with the caret in the accent while it has focus. `title`
/// names the field at the row's start, as a form row does, in a column 120
/// points wide, or `titleWidth` for a set of fields whose longest title needs
/// more. `label` names a field with no title for VoiceOver, with nothing
/// drawn. `kind` draws the text as dots for a secret, or a restore code or
/// invite monospaced over several lines, in the groups of four the bridge's
/// `codeInGroups` gives the text.
public struct IosTextField: View {
    @CountsBody(IosTextField.self)
    private var countsBody

    public enum Kind {
        case plain
        /// A password or key: the text drawn as dots.
        case secret
        /// A restore code or an invite: monospaced, over as many lines as it
        /// takes.
        case code
    }

    @Binding
    private var text: String
    private let placeholder: Text
    private let title: Text?
    private let label: Text?
    private let titleWidth: CGFloat
    private let kind: Kind

    /// The title column's width, as a form row draws it.
    public static let titleColumn: CGFloat = 120

    public init(
        text: Binding<String>,
        placeholder: Text,
        title: Text? = nil,
        label: Text? = nil,
        titleWidth: CGFloat = IosTextField.titleColumn,
        kind: Kind = .plain
    ) {
        self._text = text
        self.placeholder = placeholder
        self.title = title
        self.label = label
        self.titleWidth = titleWidth
        self.kind = kind
    }

    public var body: some View {
        HStack(
            alignment: kind == .code ? .firstTextBaseline : .center,
            spacing: ThemeSpace.group
        ) {
            if let title {
                title
                    .themeText(.body)
                    .foregroundStyle(Theme.textPrimary)
                    .frame(width: titleWidth, alignment: .leading)
                    .accessibilityHidden(true)
            }
            labelledField
                .foregroundStyle(Theme.textPrimary)
                .tint(Theme.accent)
                .multilineTextAlignment(.leading)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(.vertical, ThemeSpace.fieldInset)
        .padding(.horizontal, ThemeSpace.edge)
        .frame(minHeight: ThemeSize.field)
        .countsLayout(countsBody)
    }

    /// The field named by its title or label: a field with a prompt gives
    /// VoiceOver none of its label, and VoiceOver reads the placeholder of a
    /// field with neither.
    @ViewBuilder
    private var labelledField: some View {
        if let named = title ?? label {
            field.accessibilityLabel(named)
        }
        else {
            field
        }
    }

    @ViewBuilder
    private var field: some View {
        let prompt = placeholder.foregroundStyle(Theme.textTertiary)
        switch kind {
        case .plain:
            TextField(text: $text, prompt: prompt) { name }
                .themeText(.body)
        case .secret:
            SecureField(text: $text, prompt: prompt) { name }
                .themeText(.body)
        case .code:
            TextField(text: $text, prompt: prompt, axis: .vertical) { name }
                // A vertical field's own line is taller than its font's, so
                // `themeText`, which spaces from the font's line, makes each
                // line too tall.
                .font(ThemeText.mono.font)
                .lineSpacing(ThemeSpace.hairline)
                .keyboardType(.asciiCapable)
                .autocorrectionDisabled()
        }
    }

    /// What VoiceOver calls the field: its title or label, or its placeholder
    /// when it has neither.
    private var name: Text {
        title ?? label ?? placeholder
    }
}
