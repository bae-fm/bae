import SwiftUI

/// The text a view hands on to a field in its body, as the caller's binding.
/// SwiftUI finds the bindings among a view's own properties, counts one as
/// changed at each update of the window, and then runs the view's body again.
/// It finds no binding inside this value, and the text field that takes the
/// binding still follows the text.
public struct EditedText {
    public let binding: Binding<String>

    public init(_ binding: Binding<String>) {
        self.binding = binding
    }
}
