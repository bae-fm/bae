import SwiftUI

extension View {
    /// What Return does in each field of bae's chrome within this view, as
    /// SwiftUI's `onSubmit` does in a SwiftUI field, which does not reach a
    /// `BoxedTextEditor`. The action travels in the environment, so a new
    /// closure runs no body of the views it passes.
    public func onFieldSubmit(
        _ action: @escaping @MainActor () -> Void
    ) -> some View {
        environment(\.fieldSubmit, action)
    }

    /// What Escape does in each field of bae's chrome within this view. A
    /// field with no such action leaves Escape to the views around it.
    public func onFieldEscape(
        _ action: @escaping @MainActor () -> Void
    ) -> some View {
        environment(\.fieldEscape, action)
    }
}

extension EnvironmentValues {
    @Entry
    var fieldSubmit: (@MainActor () -> Void)?
    @Entry
    var fieldEscape: (@MainActor () -> Void)?
}
