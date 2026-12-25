import SwiftUI

extension View {
    /// Lays these views out from left to right in Arabic and Hebrew too:
    /// playback controls follow time and level, not text.
    public func keepsPlaybackDirection() -> some View {
        environment(\.layoutDirection, .leftToRight)
    }
}
