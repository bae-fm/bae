import BaeKitViews
import SwiftUI

extension View {
    /// What Return does in each field of bae's chrome within this view, as
    /// SwiftUI's `onSubmit` does in a SwiftUI field, which does not reach a
    /// `BoxedTextEditor`. The environment carries one `LatestAction`, so a new
    /// closure updates none of the views that read it.
    public func onFieldSubmit(
        _ action: @escaping @MainActor () -> Void
    ) -> some View {
        modifier(FieldActionModifier(key: \.fieldSubmit, action: action))
    }

    /// What Escape does in each field of bae's chrome within this view. A
    /// field with no such action leaves Escape to the views around it.
    public func onFieldEscape(
        _ action: @escaping @MainActor () -> Void
    ) -> some View {
        modifier(FieldActionModifier(key: \.fieldEscape, action: action))
    }
}

/// Keeps one `LatestAction` in the environment under `key`, running `action`.
private struct FieldActionModifier: ViewModifier {
    let key:
        WritableKeyPath<
            EnvironmentValues, LatestAction<@MainActor () -> Void>?
        >
    let action: @MainActor () -> Void
    @State
    private var latest = LatestActionSlot<@MainActor () -> Void>()

    func body(content: Content) -> some View {
        content.environment(key, latest.keep(action))
    }
}

extension EnvironmentValues {
    @Entry
    var fieldSubmit: LatestAction<@MainActor () -> Void>?
    @Entry
    var fieldEscape: LatestAction<@MainActor () -> Void>?
}
