import BaeKit
import SwiftUI

/// The document panel shared by file rows and source chips.
struct DocumentViewerView: View {
    @CountsBody(DocumentViewerView.self)
    private var countsBody

    let name: String
    let text: String
    let onClose: () -> Void

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Text(name)
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
                Spacer()
                MacButton("Done") { onClose() }
                    .keyboardShortcut(.cancelAction)
            }
            .padding(.horizontal, ThemeSpace.edge)
            .padding(.vertical, ThemeSpace.related)
            Divider()
            ScrollView {
                Text(text)
                    .themeText(.mono)
                    .textSelection(.enabled)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding()
            }
        }
        .frame(width: 750, height: 600)
        .background(Theme.surface)
        .countsLayout(countsBody)
    }
}
