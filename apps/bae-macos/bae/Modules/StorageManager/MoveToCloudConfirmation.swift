import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// The alert that asks before releases move to the cloud, or to the computer
/// that keeps the library.
struct MoveToCloudConfirmation: ViewModifier {
    @Environment(\.libraryHome)
    private var home

    @Binding
    var isPresented: Bool
    let onConfirm: @MainActor () -> Void

    func body(content: Content) -> some View {
        content
            .macAlert(isPresented: $isPresented) {
                Self.alert(home: home, onConfirm: onConfirm)
            }
    }

    /// The alert's words and buttons, in a library kept at `home`; `onConfirm`
    /// moves the releases.
    static func alert(
        home: LibraryHome,
        onConfirm: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(home.moveLabel),
            [
                MacAlertButton(home.moveLabel, action: onConfirm),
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
