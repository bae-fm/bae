import BaeKit
import BaeKitViews
import SwiftUI

/// The sidebar's layout: a header and the divider under it, both on the
/// surface, then the content; the header's sections pad themselves.
struct ImportSidebarList<Header: View, Content: View>: View {
    @CountsBody(ImportSidebarList.self)
    private var countsBody

    @ViewBuilder
    let header: () -> Header
    @ViewBuilder
    let content: () -> Content

    var body: some View {
        // Each part fills the sidebar's width, so the stack aligns them by
        // their frames, and no part answers for a guide inside it.
        VStack(spacing: 0) {
            header()
                .background(Theme.surface)
                .stoppingAlignmentQuestions()
            MacDivider()
                .background(Theme.surface)
                .stoppingAlignmentQuestions()
            content()
                .stoppingAlignmentQuestions()
        }
        .countsLayout(countsBody)
    }
}
