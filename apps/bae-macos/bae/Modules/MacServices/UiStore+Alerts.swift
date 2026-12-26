import BaeKit
import BaeKitServices
import Foundation

extension DisplayError {
    /// What the error alert says when macOS refuses a text the person copied.
    public static var copyRefused: DisplayError {
        DisplayError(
            line: String(localized: "Could not copy the text. Try again.")
        )
    }
}

/// What a library's store asks of the app's alerts.
extension UiStore {
    // MARK: - Error methods

    /// Surface a UI-originated error — prose the UI already localized (a failed
    /// drop, a caught Swift error). Core errors crossing the bridge use the
    /// typed overload.
    @MainActor
    public func showError(_ message: String) {
        showError(DisplayError(line: message))
    }

    /// Shows the error in the frontmost window, or in the first window that
    /// opens when none is open, under `title`, which says what failed when
    /// that window doesn't show it.
    @MainActor
    public func showError(_ error: DisplayError, title: String? = nil) {
        alert.report(
            WindowError(
                error: error,
                title: title,
                window: ErrorAlertWindow.frontmost()
            )
        )
    }

    /// `showError(_:title:)` in `window`.
    @MainActor
    public func showError(
        _ error: DisplayError,
        title: String? = nil,
        in window: ErrorAlertWindow
    ) {
        alert.report(
            WindowError(error: error, title: title, window: window)
        )
    }

    /// Surface a caught error. An error core says has no line — a cancellation —
    /// is dropped rather than raised as an alert with nothing in it.
    @MainActor
    public func showError(_ error: any Error) {
        guard let displayed = DisplayError(error) else { return }
        showError(displayed)
    }

    /// `showError(_:)` under `title`, when there is one, which says what
    /// failed.
    @MainActor
    public func showError(_ error: any Error, title: String?) {
        guard let displayed = DisplayError(error) else { return }
        showError(displayed, title: title)
    }

    @MainActor
    public func showError(_ error: any Error, in window: ErrorAlertWindow) {
        guard let displayed = DisplayError(error) else { return }
        showError(displayed, in: window)
    }

    /// `showError(_:title:)` under the title of a failed delete.
    @MainActor
    public func showDeleteFailure(_ error: any Error) {
        showError(error, title: String(localized: "Delete failed"))
    }

    /// The error `window`'s alert shows now.
    @MainActor
    public func error(in window: ErrorAlertWindow) -> WindowError? {
        alert.shown(in: window)
    }

    /// An alert that arrived with every window closed waits for a window.
    @MainActor
    public func placePendingAlerts() {
        alert.placePending()
        cutOffAlert.placePending()
    }

    /// Ends the alert of the error with `id`, and shows the next one waiting.
    @MainActor
    public func dismissError(_ id: UUID) {
        alert.dismiss(id)
    }

    // MARK: - File panels

    /// What the person chose in the panel `ask` shows, or `nil` when they
    /// cancelled, or when the panel failed, which the alert then says, under
    /// `failureTitle` when there is one.
    @MainActor
    public func chosen<Choice>(
        failureTitle: String? = nil,
        _ ask: () throws -> Choice?
    ) -> Choice? {
        do {
            return try ask()
        }
        catch {
            showError(error, title: failureTitle)
            return nil
        }
    }

    /// `chosen(failureTitle:_:)` of a panel that answers later.
    @MainActor
    public func chosen<Choice>(
        failureTitle: String? = nil,
        _ ask: @MainActor () async throws -> Choice?
    ) async -> Choice? {
        do {
            return try await ask()
        }
        catch {
            showError(error, title: failureTitle)
            return nil
        }
    }

    // MARK: - Cut-off questions

    /// Asks about `step` in the frontmost window's alert, once the questions
    /// before it are answered, and runs `confirm` when the person says they
    /// cut the device off, or tries that again.
    @MainActor
    public func askAboutCutOff(
        _ step: DeviceCutOffStep,
        confirm: @escaping @MainActor (UInt64) -> Void
    ) {
        cutOffAlert.ask(CutOffQuestion(step: step, confirm: confirm))
    }

    /// The question `window`'s alert asks now.
    @MainActor
    public func cutOffQuestion(in window: ErrorAlertWindow) -> CutOffQuestion? {
        cutOffAlert.asked(in: window)
    }

    @MainActor
    public func dismissCutOffQuestion(_ id: UUID) {
        cutOffAlert.dismiss(id)
    }
}
