import SwiftUI

extension View {
    /// Runs `action` with this view's first width and with each new one.
    public func onWidthChange(
        _ action: @escaping () -> Void
    ) -> some View {
        onGeometryChange(for: CGFloat.self) { proxy in
            proxy.size.width
        } action: { _ in
            action()
        }
    }
}
