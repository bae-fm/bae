import BaeKit
import BaeKitServices
import MacServices
import SwiftUI
import UniformTypeIdentifiers

extension View {
    /// The view takes the text dropped on it while `accepts` holds, and hands
    /// `receive` its strings once they have loaded. The app counts as working
    /// from the drop until then (`loadPlainText`), which SwiftUI's
    /// `dropDestination` gives no way to do: it loads before it calls.
    public func takesDroppedText(
        isTargeted: Binding<Bool>? = nil,
        accepts: @escaping () -> Bool = { true },
        then receive: @escaping @MainActor ([String]) -> Void
    ) -> some View {
        modifier(
            DroppedTextDestination(
                isTargeted: isTargeted,
                accepts: accepts,
                receive: receive
            )
        )
    }
}

private struct DroppedTextDestination: ViewModifier {
    let isTargeted: Binding<Bool>?
    let accepts: () -> Bool
    let receive: @MainActor ([String]) -> Void

    @Environment(\.commandCount)
    private var commandCount
    @Environment(BugReports.self)
    private var bugReports
    @Environment(UiStore.self)
    private var uiStore

    func body(content: Content) -> some View {
        content.onDrop(of: [UTType.plainText], isTargeted: isTargeted) {
            providers in
            guard accepts() else { return false }
            let uiStore = uiStore
            providers.loadPlainText(
                counting: commandCount,
                bugReporter: bugReports,
                failed: { uiStore.showError($0) },
                then: receive
            )
            return true
        }
    }
}
