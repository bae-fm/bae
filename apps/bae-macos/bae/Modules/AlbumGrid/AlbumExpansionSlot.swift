import BaeKitViews
import SwiftUI

/// The detail at the width of its grid row and the height its content needs.
/// The slot's layer clips and frames the panel as the row opens or closes.
struct AlbumExpansionSlot<ExpansionContent: View>: View {
    @CountsBody(AlbumExpansionSlot.self)
    private var countsBody

    let content: ExpansionContent
    let onHeight: (CGFloat) -> Void

    var body: some View {
        content
            .stoppingAlignmentQuestions()
            .frame(maxWidth: .infinity, alignment: .topLeading)
            .fixedSize(horizontal: false, vertical: true)
            .onGeometryChange(for: CGFloat.self) {
                $0.size.height
            } action: {
                onHeight($0)
            }
            .accessibilityElement(children: .contain)
            .accessibilityIdentifier("album-detail")
            .countsLayout(countsBody)
    }
}
