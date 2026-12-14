import BaeKit
import BaeKitViews
import SwiftUI

/// The alert that asks before releases move to the cloud.
struct MoveToCloudConfirmation: ViewModifier {
    @Binding
    var isPresented: Bool
    let onConfirm: @MainActor () -> Void

    func body(content: Content) -> some View {
        content
            .macAlert(isPresented: $isPresented) {
                Self.alert(onConfirm: onConfirm)
            }
    }

    /// The alert's words and buttons; `onConfirm` moves the releases.
    static func alert(
        onConfirm: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(String(localized: "Move to cloud")),
            [
                MacAlertButton(
                    String(localized: "Move to cloud"),
                    action: onConfirm
                ),
                MacAlertButton(String(localized: "Cancel"), role: .cancel),
            ]
        )
    }
}

extension View {
    /// Asks before releases move to the cloud while `isPresented`; `onConfirm`
    /// moves them.
    public func moveToCloudConfirmation(
        isPresented: Binding<Bool>,
        onConfirm: @escaping @MainActor () -> Void
    ) -> some View {
        modifier(
            MoveToCloudConfirmation(
                isPresented: isPresented,
                onConfirm: onConfirm
            )
        )
    }
}
