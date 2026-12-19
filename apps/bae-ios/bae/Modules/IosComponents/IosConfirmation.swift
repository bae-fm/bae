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
    /// Nil while there is nothing to confirm, and then the dialog shows no
    /// destructive button.
    let onConfirm: (() -> Void)?

    public init(
        _ title: Text,
        message: Text,
        confirm: Text,
        isPresented: Binding<Bool>,
        onConfirm: (() -> Void)?
    ) {
        self.title = title
        self.message = message
        self.confirm = confirm
        self.isPresented = isPresented
        self.onConfirm = onConfirm
    }

    /// The question asked while `presented` holds a value, which `confirm`
    /// passes to `onConfirm`. Dismissing the question clears `presented`.
    public static func presenting<Value: Sendable>(
        _ presented: Binding<Value?>,
        title: Text,
        message: Text,
        confirm: Text,
        onConfirm: @escaping (Value) -> Void
    ) -> IosConfirmation {
        // Taken as the question is drawn, so `confirm` passes the value the
        // person saw.
        let value = presented.wrappedValue
        let action: (() -> Void)? = value.map { value in
            {
                presented.wrappedValue = nil
                onConfirm(value)
            }
        }
        return IosConfirmation(
            title,
            message: message,
            confirm: confirm,
            isPresented: Binding(
                get: { presented.wrappedValue != nil },
                set: { if !$0 { presented.wrappedValue = nil } }
            ),
            onConfirm: action
        )
    }
}

extension View {
    /// Asks `confirmation` from this view while it is presented, and asks
    /// nothing when there is none.
    @ViewBuilder
    public func confirmation(_ confirmation: IosConfirmation?) -> some View {
        if let confirmation {
            confirmationDialog(
                confirmation.title,
                isPresented: confirmation.isPresented,
                titleVisibility: .visible
            ) {
                if let onConfirm = confirmation.onConfirm {
                    Button(role: .destructive, action: onConfirm) {
                        confirmation.confirm
                    }
                }
            } message: {
                confirmation.message
            }
        }
        else {
            self
        }
    }
}
