import BaeKit
import BaeKitViews
import SwiftUI

/// A label that opens a section of the person editor, in tertiary text. With
/// a `language` control it holds the control that switches the fields under
/// it.
struct MacEditSection<Control: View>: View {
    @CountsBody(MacEditSection.self)
    private var countsBody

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
        .padding(.top, title == nil ? ThemeSpace.group : ThemeSpace.compact)
        .accessibilityAddTraits(title == nil ? [] : .isHeader)
        .countsLayout(countsBody)
    }
}

extension MacEditSection where Control == EmptyView {
    init(_ title: LocalizedStringKey) {
        self.init(title: title, control: { EmptyView() })
    }
}
