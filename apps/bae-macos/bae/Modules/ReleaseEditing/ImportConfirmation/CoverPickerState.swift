import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI
import os.log

private let logger = Logger.bae("CoverPickerState")

/// Saving the cover picked, shared by the cover pickers: whether a save runs,
/// and why the last one failed. A save runs on after its picker closes.
@MainActor
@Observable
final class CoverPickerState {
    private(set) var isSaving = false
    private(set) var error: DisplayError?
    /// Where a save counts until it ends: the count of whoever opened the
    /// picker.
    @ObservationIgnored
    private let unanswered: UnansweredCount?
    /// Starts each save's task, a change to the cover.
    @ObservationIgnored
    private let changeTasks: ChangeTasks

    init(counting unanswered: UnansweredCount?, changeTasks: ChangeTasks) {
        self.unanswered = unanswered
        self.changeTasks = changeTasks
    }

    /// Save the cover with `apply`, then run `onSaved`. `report` gets why a
    /// save failed, with what shows that in the picker.
    func save(
        _ apply: @escaping () async throws -> Void,
        report:
            @escaping @MainActor (DisplayError, (DisplayError) -> Void) ->
            Void,
        onSaved: @escaping () -> Void
    ) {
        guard !isSaving else { return }
        isSaving = true
        error = nil
        changeTasks.start(counting: unanswered) { [self] in
            defer { isSaving = false }
            do {
                try await apply()
                onSaved()
            }
            catch {
                logger.error(
                    "Changing the cover failed: \(String(reflecting: error))"
                )
                guard
                    let failure = DisplayError(error)?
                        .rewording({
                            String(
                                localized: "Could not change the cover: \($0)"
                            )
                        })
                else { return }
                report(failure) { self.error = $0 }
            }
        }
    }
}
