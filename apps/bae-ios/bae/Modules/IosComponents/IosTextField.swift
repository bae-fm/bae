import BaeKit
import BaeKitViews
import SwiftUI

/// A text field as a row of an `IosList`: its text, or its `placeholder` in
/// tertiary text, with the caret in the accent while it has focus. Each field
/// has a name. `title` draws it at the row's start, as a form row does, in a
/// column 120 points wide, or `titleWidth` for a set of fields whose longest
/// title needs more. `label` names a field with no title for VoiceOver, with
/// nothing drawn. `kind` draws the text as dots for a secret, or a restore code or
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

    /// The native field reads the binding and the placeholder. The row around
    /// it needs the kind for alignment.
    private struct Input {
        let kind: Kind
        let text: Binding<String>
        let placeholder: Text
    }

    private enum Name {
        /// Drawn at the row's start, in a column `width` points wide, and
        /// read by VoiceOver.
        case title(Text, width: CGFloat)
        /// Read by VoiceOver alone.
        case label(Text)

        var text: Text {
            switch self {
            case .title(let text, _), .label(let text): text
            }
        }
    }

    private let input: Input
    private let name: Name

    /// The title column's width, as a form row draws it.
    public static let titleColumn: CGFloat = 120

    public init(
        text: Binding<String>,
        placeholder: Text,
        title: Text,
        titleWidth: CGFloat = IosTextField.titleColumn,
        kind: Kind = .plain
    ) {
        input = Input(kind: kind, text: text, placeholder: placeholder)
        name = .title(title, width: titleWidth)
    }

    public init(
        text: Binding<String>,
        placeholder: Text,
        label: Text,
        kind: Kind = .plain
    ) {
        input = Input(kind: kind, text: text, placeholder: placeholder)
        name = .label(label)
    }

    public var body: some View {
        HStack(
            alignment: input.kind == .code ? .firstTextBaseline : .center,
            spacing: ThemeSpace.group
        ) {
            if case .title(let title, let width) = name {
                title
                    .themeText(.body)
                    .foregroundStyle(Theme.textPrimary)
                    .frame(width: width, alignment: .leading)
                    .accessibilityHidden(true)
            }
            // A field with a prompt gives VoiceOver none of its own label.
            field
                .accessibilityLabel(name.text)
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

    @ViewBuilder
    private var field: some View {
        let prompt = input.placeholder.foregroundStyle(Theme.textTertiary)
        switch input.kind {
        case .plain:
            TextField(text: input.text, prompt: prompt) { name.text }
                .themeText(.body)
        case .secret:
            SecureField(text: input.text, prompt: prompt) { name.text }
                .themeText(.body)
        case .code:
            TextField(text: input.text, prompt: prompt, axis: .vertical) { name.text }
                // A vertical field's own line is taller than its font's, so
                // `themeText`, which spaces from the font's line, makes each
                // line too tall.
                .font(ThemeText.mono.font)
                .lineSpacing(ThemeSpace.hairline)
                .keyboardType(.asciiCapable)
                .autocorrectionDisabled()
        }
    }
}
