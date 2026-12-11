import BaeKit
import BaeKitViews
import SwiftUI

extension EnvironmentValues {
    /// The text of the link the pointer is over, for a shot to draw a link
    /// as it is under the pointer, which the system gives no shot.
    @Entry
    public var pointerOverLink: String?
}

/// Text that opens a page or a file: in the colour of the text around it, or
/// in `tint`, and underlined under the pointer.
public struct MacLinkText: View {
    @CountsBody(MacLinkText.self)
    private var countsBody

    let text: String
    var tint: Color?
    let action: () -> Void

    @Environment(\.pointerOverLink)
    private var pointerOverLink
    @State
    private var isHovering = false

    public init(
        text: String,
        tint: Color? = nil,
        action: @escaping () -> Void
    ) {
        self.text = text
        self.tint = tint
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            Text(verbatim: text)
                .underline(isHovering || pointerOverLink == text)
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
