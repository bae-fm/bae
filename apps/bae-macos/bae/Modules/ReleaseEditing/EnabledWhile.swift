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

/// A value a view reads in its own body, as the host gives it: a read of live
/// state, or the value the host read when it made the view. A view that
/// compares two of them as part of its `==` reads no state for a live one:
/// SwiftUI calls `==` while it runs the body of the view that makes the
/// compared view, and a read there would make that view depend on what only
/// the compared view shows. Two live readings are equal, since each view
/// reads its own in its own body; two values are equal when their values are.
struct Reading<Value: Equatable>: Equatable {
    private enum Source {
        case live(@MainActor () -> Value)
        case value(Value)
    }

    private let source: Source

    /// The value of `read` at each call, which the views that draw it call in
    /// their own bodies.
    static func live(_ read: @escaping @MainActor () -> Value) -> Self {
        Self(source: .live(read))
    }

    /// The value the host read when it made the view.
    static func value(_ value: Value) -> Self {
        Self(source: .value(value))
    }

    @MainActor
    func callAsFunction() -> Value {
        switch source {
        case .live(let read): read()
        case .value(let value): value
        }
    }

    static func == (lhs: Self, rhs: Self) -> Bool {
        switch (lhs.source, rhs.source) {
        case (.live, .live): true
        case (.value(let lhs), .value(let rhs)): lhs == rhs
        case (.live, .value), (.value, .live): false
        }
    }
}

extension View {
    /// The view, taking no input while `reading` answers false.
    func enabled(while reading: Reading<Bool>) -> some View {
        enabled(while: { reading() })
    }

    /// The view, taking no input while `enabled` answers false (`EnabledWhile`).
    func enabled(while enabled: @escaping @MainActor () -> Bool) -> some View {
        modifier(EnabledWhile(enabled: enabled))
    }
}
