import BaeKit
import BaeKitViews
import SwiftUI

/// Text that opens a page or a file: in the colour of the text around it, or
/// in `tint`, and underlined under the pointer.
public struct MacLinkText: View {
    @CountsBody(MacLinkText.self)
    private var countsBody

    let text: String
    var tint: Color?
    let action: () -> Void

    private let drawsHover: Bool
    @State
    private var isHovering = false

    public init(
        text: String,
        tint: Color? = nil,
        drawsHover: Bool = false,
        action: @escaping () -> Void
    ) {
        self.text = text
        self.tint = tint
        self.drawsHover = drawsHover
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            Text(verbatim: text)
                .underline(isHovering || drawsHover)
                .foregroundStyle(
                    tint.map { AnyShapeStyle($0) } ?? AnyShapeStyle(.foreground)
                )
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(.isLink)
        .accessibilityRemoveTraits(.isButton)
        .onHover { isHovering = $0 }
        .countsLayout(countsBody)
    }
}
