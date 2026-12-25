import BaeKit
import BaeKitViews
import SwiftUI

extension View {
    /// Puts this editor of one line in the frame of a hidden Text of `role`'s
    /// type: as tall as that line, and as wide as what it is offered.
    public func fillingLine(of role: ThemeText) -> some View {
        Text(verbatim: " ")
            .themeText(role)
            .lineLimit(1)
            .hidden()
            .frame(maxWidth: .infinity, alignment: .leading)
            .overlay { self }
    }
}
