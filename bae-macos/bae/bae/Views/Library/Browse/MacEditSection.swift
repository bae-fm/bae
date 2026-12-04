import BaeKit
import SwiftUI

/// A label that opens a section of the person editor, in tertiary text. With
/// a `language` control it holds the control that switches the fields under
/// it.
struct MacEditSection<Control: View>: View {
    let title: LocalizedStringKey?
    @ViewBuilder
    let control: () -> Control

    var body: some View {
        HStack(spacing: ThemeSpace.related) {
            if let title {
                Text(title)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textTertiary)
            }
            control()
            Spacer(minLength: 0)
        }
        // A label stands `compact` below the field above it, the language
        // control `group`.
        .themeText(.detail)
        .padding(.top, title == nil ? ThemeSpace.group : ThemeSpace.compact)
        .accessibilityAddTraits(.isHeader)
    }
}

extension MacEditSection where Control == EmptyView {
    init(_ title: LocalizedStringKey) {
        self.init(title: title, control: { EmptyView() })
    }
}
