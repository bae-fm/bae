import BaeKit
import BaeKitViews
import SwiftUI
import os.log

private let logger = Logger.bae("SheetDismissal")

/// Closes a sheet before performing the action chosen on it.
@MainActor
public struct SheetDismissal: DynamicProperty {
    @State
    private var pending = Pending()
    #if DEBUG
    @Environment(\.windowPendingWork)
    private var work
    #endif

    public init() {}

    public func close(dismissing dismiss: () -> Void, then action: @escaping () -> Void) {
        guard afterDismissal(action) else { return }
        dismiss()
    }

    /// Registers an action when the sheet itself makes the dismissal request.
    @discardableResult
    public func afterDismissal(_ action: @escaping () -> Void) -> Bool {
        guard pending.completion == nil else {
            logger.info("The sheet is already closing for another action.")
            return false
        }
        #if DEBUG
        pending.completion = Completion(action: action, work: work?.begin(.sheetDismissal))
        #else
        pending.completion = Completion(action: action)
        #endif
        return true
    }

    public func didDismiss() {
        guard let completion = pending.completion else { return }
        pending.completion = nil
        withExtendedLifetime(completion) { completion.action() }
    }

    private final class Pending {
        var completion: Completion?
    }

    private struct Completion {
        let action: () -> Void
        #if DEBUG
        let work: WindowPendingWork.Token?
        #endif
    }
}
