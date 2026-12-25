import SwiftUI

extension View {
    /// Draws the digits of this view each as wide as the others, in its
    /// fields of bae's chrome too: SwiftUI's `monospacedDigit` does not reach
    /// the font of a `BoxedTextEditor`.
    public func tabularFieldDigits() -> some View {
        monospacedDigit().environment(\.tabularFieldDigits, true)
    }
}

extension EnvironmentValues {
    @Entry
    var tabularFieldDigits = false
}
