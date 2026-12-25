import BaeKit
import BaeKitViews
import SwiftUI

/// The person editor's form, inside its sheet: a column of fields and section
/// labels, `ThemeSpace.fieldInset` apart.
struct MacEditForm<Content: View>: View {
    @CountsBody(MacEditForm.self)
    private var countsBody

    @ViewBuilder
    let content: () -> Content

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.fieldInset) {
            content()
        }
        .padding(.top, ThemeSpace.inline)
        .padding(.horizontal, ThemeSpace.section)
        .padding(.bottom, ThemeSpace.edge)
        .frame(maxWidth: .infinity, alignment: .leading)
        // Text that wraps starts where the form does, whatever the view that
        // presents the sheet does with its own lines.
        .multilineTextAlignment(.leading)
        .stoppingAlignmentQuestions()
        .countsLayout(countsBody)
    }
}
