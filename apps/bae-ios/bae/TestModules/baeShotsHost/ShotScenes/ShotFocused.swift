import SwiftUI
import UIKit

@testable import ShotsHarness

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
    /// `view`, drawn once a text field in it, or in a sheet it presents, has
    /// the focus, such as the focus `shotFocused` gives it, and `isReady`
    /// holds.
    init(
        focusing view: some View,
        isReady: @escaping @MainActor () -> Bool = { true }
    ) {
        self.init(view, isReady: isReady, isDrawn: { $0.windowHoldsFocus })
    }
}

extension UIView {
    /// Whether a view in this view's window has the focus: the window holds
    /// what the view presents over itself, such as a sheet.
    var windowHoldsFocus: Bool {
        (window ?? self).holdsFirstResponder
    }

    /// Whether this view or a view inside it has the focus.
    private var holdsFirstResponder: Bool {
        isFirstResponder || subviews.contains { $0.holdsFirstResponder }
    }
}
