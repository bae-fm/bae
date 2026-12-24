import SwiftUI

/// The binding a text field's typing goes to, inside a value, for a view that
/// passes it on to the field. SwiftUI finds the bindings among a view's own
/// properties, updates each one at each change of the window's environment,
/// such as the window becoming key, and counts a binding to a store or one
/// made of closures as changed each time, which runs the view's body again. It
/// finds no binding inside this value, and the text field that takes the
/// binding still follows the text. A view that shows the text reads it from
/// `binding` in its own body, so a new text runs that view.
public struct TextEdits {
    public let binding: Binding<String>

    public init(_ binding: Binding<String>) {
        self.binding = binding
    }
}
