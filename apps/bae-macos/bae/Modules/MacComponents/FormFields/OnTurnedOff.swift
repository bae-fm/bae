import SwiftUI

/// Calls `action` when the content is turned off. The modifier reads whether it
/// is enabled in its own body, so a change runs no body of the view that
/// applies it.
private struct OnTurnedOff: ViewModifier {
    @Environment(\.isEnabled)
    private var isEnabled

    let action: () -> Void

    func body(content: Content) -> some View {
        content.onChange(of: isEnabled) { _, enabled in
            if !enabled { action() }
        }
    }
}

extension View {
    /// The view, calling `action` when it is turned off. AppKit drops the
    /// editor of a text field that SwiftUI turns off and reports no end of
    /// editing, so a field ends its editing in `action`, which runs outside
    /// the view update and may write state.
    public func onTurnedOff(perform action: @escaping () -> Void) -> some View {
        modifier(OnTurnedOff(action: action))
    }
}
