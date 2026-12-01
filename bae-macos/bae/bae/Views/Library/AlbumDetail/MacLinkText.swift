import BaeKit
import SwiftUI

/// Text that opens a page or a file: in the colour of the text around it,
/// and underlined under the pointer.
struct MacLinkText: View {
    let text: String
    let action: () -> Void

    @State
    private var isHovering = false

    var body: some View {
        Button(action: action) {
            Text(verbatim: text)
                .underline(isHovering)
        }
        .buttonStyle(.plain)
        .onHover { isHovering = $0 }
    }
}
