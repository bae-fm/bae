import SwiftUI
import UIKit

extension View {
    /// This view with focus on the text field it holds once it shows, as a
    /// board draws a field with its caret.
    func shotFocused() -> some View {
        modifier(ShotFocused())
    }
}

private struct ShotFocused: ViewModifier {
    @FocusState
    private var isFocused: Bool

    func body(content: Content) -> some View {
        content
            .focused($isFocused)
            .onAppear { isFocused = true }
    }
}

extension ShotStage {
    /// `view`, drawn once a text field in it has the focus that
    /// `shotFocused` gives it and `isReady` holds.
    init(
        focusing view: some View,
        isReady: @escaping @MainActor () -> Bool = { true }
    ) {
        self.init(view, isReady: isReady, isDrawn: { $0.holdsFirstResponder })
    }
}

extension UIView {
    /// Whether this view or a view inside it has the focus.
    fileprivate var holdsFirstResponder: Bool {
        isFirstResponder || subviews.contains { $0.holdsFirstResponder }
    }
}
