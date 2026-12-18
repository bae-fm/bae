import BaeKit
import BaeKitViews
import SwiftUI

/// The document panel shared by file rows and source chips.
public struct DocumentViewerView: View {
    @CountsBody(DocumentViewerView.self)
    private var countsBody

    let name: String
    let text: String
    let onClose: () -> Void

    public init(
        name: String,
        text: String,
        onClose: @escaping () -> Void
    ) {
        self.name = name
        self.text = text
        self.onClose = onClose
    }

    public var body: some View {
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
            MacHairline()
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
