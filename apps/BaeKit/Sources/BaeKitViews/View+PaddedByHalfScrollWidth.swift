import SwiftUI

extension View {
    /// This row with half the width of the horizontal scroll view around it,
    /// empty, at each end, so that the scroll view can put the first and the
    /// last item at its middle. The scroll view's own layout sizes the ends,
    /// so a resize runs no body.
    public func paddedByHalfScrollWidth() -> some View {
        let end = Color.clear
            .frame(height: 0)
            .containerRelativeFrame(.horizontal) { width, _ in width / 2 }
        return HStack(spacing: 0) {
            end
            self
            end
        }
    }
}
