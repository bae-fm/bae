import SwiftUI

extension View {
    /// What Return does in each field of bae's chrome within this view, as
    /// SwiftUI's `onSubmit` does in a SwiftUI field, which does not reach a
    /// `BoxedTextEditor`. The environment carries one `FieldAction`, so a new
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

/// Has the action a field runs on a key: the latest closure its caller passed.
@MainActor
final class FieldAction {
    var run: @MainActor () -> Void

    init(_ run: @escaping @MainActor () -> Void) {
        self.run = run
    }
}

/// Keeps one `FieldAction` in the environment under `key`, running `action`.
private struct FieldActionModifier: ViewModifier {
    let key: WritableKeyPath<EnvironmentValues, FieldAction?>
    let action: @MainActor () -> Void
    @State
    private var current: FieldAction

    init(
        key: WritableKeyPath<EnvironmentValues, FieldAction?>,
        action: @escaping @MainActor () -> Void
    ) {
        self.key = key
        self.action = action
        _current = State(wrappedValue: FieldAction(action))
    }

    func body(content: Content) -> some View {
        current.run = action
        return content.environment(key, current)
    }
}

extension EnvironmentValues {
    @Entry
    var fieldSubmit: FieldAction?
    @Entry
    var fieldEscape: FieldAction?
}
