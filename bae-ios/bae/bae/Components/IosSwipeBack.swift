import SwiftUI

extension View {
    /// Let a swipe from the screen's leading edge close a screen pushed on a
    /// navigation stack whose system bar is hidden, as iOS does for a screen
    /// with the system's bar, or run `iosBack` on a screen that sets it: the
    /// screen follows the finger, and goes back when the swipe ends past a
    /// third of its width or is thrown past half.
    func iosSwipeBack() -> some View {
        modifier(IosSwipeBack())
    }
}

extension EnvironmentValues {
    /// What going back does on a screen that no navigation stack pushed,
    /// such as a step of a flow that takes the place of the screen it
    /// started from: its back button and its edge swipe run it. Nil closes
    /// a pushed screen.
    @Entry
    var iosBack: (() -> Void)?
}

/// SwiftUI mirrors a right-to-left layout, so the screen's own x runs from
/// its leading edge in either direction, and a positive offset moves it
/// toward its trailing edge.
private struct IosSwipeBack: ViewModifier {
    @Environment(\.isPresented)
    private var isPresented
    @Environment(\.dismiss)
    private var dismiss
    @Environment(\.iosBack)
    private var iosBack
    /// How far the swipe has moved the screen toward its trailing edge.
    @GestureState
    private var offset: CGFloat = 0
    @State
    private var width: CGFloat = 0

    /// How far from the leading edge a swipe may start.
    private static var edge: CGFloat { 24 }

    func body(content: Content) -> some View {
        SwiftUIWork.did(.swipeBack)
        return
            content
            .offset(x: offset)
            .onGeometryChange(for: CGFloat.self) {
                $0.size.width
            } action: {
                width = $0
            }
            .simultaneousGesture(swipe, isEnabled: isPresented || iosBack != nil)
            .coordinateSpace(.named(Space.screen))
    }

    private var swipe: some Gesture {
        DragGesture(minimumDistance: 10, coordinateSpace: .named(Space.screen))
            .updating($offset) { value, offset, _ in
                guard starts(value) else { return }
                offset = max(0, value.translation.width)
            }
            .onEnded { value in
                guard starts(value) else { return }
                if value.translation.width > width / 3
                    || value.predictedEndTranslation.width > width / 2
                {
                    if let iosBack {
                        iosBack()
                    }
                    else {
                        dismiss()
                    }
                }
            }
    }

    /// Whether the drag started at the leading edge and moves across more
    /// than down.
    private func starts(_ value: DragGesture.Value) -> Bool {
        value.startLocation.x <= Self.edge
            && abs(value.translation.width) > abs(value.translation.height)
    }

    private enum Space: Hashable {
        case screen
    }
}
