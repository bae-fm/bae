import SwiftUI

/// Disables the content while `enabled` answers false. The modifier calls
/// `enabled` in its own body, so a change runs that body and the bodies of
/// the controls under it that read whether they are enabled, and not the body
/// of the view that applies the modifier.
private struct EnabledWhile: ViewModifier {
    let enabled: @MainActor () -> Bool

    func body(content: Content) -> some View {
        content.disabled(!enabled())
    }
}

extension View {
    /// The view, taking no input while `enabled` answers false (`EnabledWhile`).
    func enabled(while enabled: @escaping @MainActor () -> Bool) -> some View {
        modifier(EnabledWhile(enabled: enabled))
    }
}
