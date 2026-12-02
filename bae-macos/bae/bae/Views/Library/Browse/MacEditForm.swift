import BaeKit
import SwiftUI

/// The person editor's form, inside a modal: a column of fields and section
/// labels, 10 points apart.
struct MacEditForm<Content: View>: View {
    @ViewBuilder
    let content: () -> Content

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            content()
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
