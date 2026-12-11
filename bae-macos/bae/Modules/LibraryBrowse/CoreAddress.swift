import AppKit
import BaeKit
import MacServices

/// An address core handed over, which the app opens.
enum CoreAddress {
    /// Open the address in the system's default app. An address that is no
    /// URL is a bug in core: it is reported, and the person sees the error.
    /// `operation` names what the person was doing.
    @MainActor
    static func open(
        _ address: String,
        operation: String,
        logger: BaeLogger,
        uiStore: UiStore,
        bugReports: BugReports
    ) {
        guard let url = URL(string: address) else {
            let error = logger.reportBug(
                operation: operation,
                detail: "core gave the address \(address), which is no URL",
                to: bugReports
            )
            uiStore.showError(error)
            return
        }
        NSWorkspace.shared.open(url)
    }
}
