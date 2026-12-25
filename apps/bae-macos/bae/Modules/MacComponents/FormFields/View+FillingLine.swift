import BaeKit
import BaeKitViews
import SwiftUI

extension ThemeText {
    /// A hidden line of this type, which gives a field's box its height: as
    /// tall as that line, and as wide as what it is offered.
    @MainActor
    public var hiddenLine: some View {
        Text(verbatim: " ")
            .themeText(self)
            .lineLimit(1)
            .hidden()
            .frame(maxWidth: .infinity, alignment: .leading)
    }
}

extension View {
    /// Puts this editor of one line in the frame of `role`'s hidden line.
    public func fillingLine(of role: ThemeText) -> some View {
        role.hiddenLine.overlay { self }
    }
}
