import BaeKit
import BaeKitServices
import SwiftUI
import UniformTypeIdentifiers

extension View {
    /// The view takes the text dropped on it while `accepts` holds, and hands
    /// `receive` its strings once they have loaded, or `failed` why they did
    /// not. The app counts as working from the drop until then
    /// (`loadPlainText`), which SwiftUI's `dropDestination` gives no way to
    /// do: it loads before it calls.
    public func takesDroppedText(
        isTargeted: Binding<Bool>? = nil,
        accepts: @escaping () -> Bool = { true },
        failed: @escaping @MainActor (DisplayError) -> Void,
        then receive: @escaping @MainActor ([String]) -> Void
    ) -> some View {
        modifier(
            DroppedTextDestination(
                isTargeted: isTargeted,
                accepts: accepts,
                failed: failed,
                receive: receive
            )
        )
    }
}

private struct DroppedTextDestination: ViewModifier {
    let isTargeted: Binding<Bool>?
    let accepts: () -> Bool
    let failed: @MainActor (DisplayError) -> Void
    let receive: @MainActor ([String]) -> Void

    @Environment(\.commandCount)
    private var commandCount

    func body(content: Content) -> some View {
        content.onDrop(of: [UTType.plainText], isTargeted: isTargeted) {
            providers in
            guard accepts() else { return false }
            providers.loadPlainText(
                counting: commandCount,
                failed: failed,
                then: receive
            )
            return true
        }
    }
}
