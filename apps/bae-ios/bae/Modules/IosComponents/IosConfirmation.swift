import SwiftUI

/// A destructive choice that a button asks before it acts, for a component
/// that draws the button: its `title`, the `message` under it, and one
/// destructive button (`confirm`) that runs `onConfirm`. The component puts
/// it on the button with `confirmation(_:)`, so iOS points the popover at
/// what the person tapped.
public struct IosConfirmation {
    let title: Text
    let message: Text
    let confirm: Text
    let isPresented: Binding<Bool>
    let onConfirm: () -> Void

    public init(
        _ title: Text,
        message: Text,
        confirm: Text,
        isPresented: Binding<Bool>,
        onConfirm: @escaping () -> Void
    ) {
        self.title = title
        self.message = message
        self.confirm = confirm
        self.isPresented = isPresented
        self.onConfirm = onConfirm
    }
}

extension View {
    /// Asks `confirmation` from this view while it is presented.
    public func confirmation(_ confirmation: IosConfirmation) -> some View {
        confirmationDialog(
            confirmation.title,
            isPresented: confirmation.isPresented,
            titleVisibility: .visible
        ) {
            Button(role: .destructive, action: confirmation.onConfirm) {
                confirmation.confirm
            }
        } message: {
            confirmation.message
        }
    }
}
