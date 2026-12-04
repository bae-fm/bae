import BaeKit
import SwiftUI

/// The person editor's form, inside a modal: a column of fields and section
/// labels, `ThemeSpace.fieldInset` apart, in the detail text.
struct MacEditForm<Content: View>: View {
    @ViewBuilder
    let content: () -> Content

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.fieldInset) {
            content()
        }
        .themeText(.detail)
        .padding(.top, ThemeSpace.inline)
        .padding(.horizontal, ThemeSpace.section)
        .padding(.bottom, ThemeSpace.edge)
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
