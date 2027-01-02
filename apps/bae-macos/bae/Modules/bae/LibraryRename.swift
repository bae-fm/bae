import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import Foundation
import MacComponents
import MacServices
import Observation
import os.log

/// Rename Library over the open library: the read of the name that the sheet
/// opens on, the sheet while it is open, and the write of the new name.
@MainActor
@Observable
final class LibraryRename {
    /// The sheet as it opened over a library, which its rename goes to.
    struct OpenSheet: Identifiable {
        let state: RenameLibrarySheetState
        fileprivate let service: AppService

        var id: String { state.id }
    }

    /// The sheet while it is open.
    private(set) var sheet: OpenSheet?
    /// The read of the name that the sheet opens on, cancelled when a newer
    /// one starts and on library close.
    private let readSlot = CancellableTaskSlot()
    /// Where the read and the write count as unanswered commands. The live
    /// app shares no count, so they then feed the process's total.
    private let unanswered: UnansweredCount?

    init(counting unanswered: UnansweredCount?) {
        self.unanswered = unanswered
    }

    /// Open the sheet on the name of `service`'s library as it stands now.
    func present(over service: AppService) {
        let libraryId = service.libraryId
        let names = service.libraryNameStore
        // The read is a command of the press: it counts as unanswered from
        // this call until the sheet's state is set, except while its call
        // waits in a fake core for the answer that the test hands on.
        readSlot.replace(
            "name read of \(libraryId)",
            counting: unanswered,
            work: { try await names.current() },
            onSuccess: { name in
                self.sheet = OpenSheet(
                    state: RenameLibrarySheetState(
                        id: libraryId,
                        newName: name
                    ),
                    service: service
                )
            },
            onError: {
                let what = "Failed to read the name of \(libraryId)"
                if let shown = baeAppLogger.failure(what, $0) {
                    service.showError(shown)
                }
            }
        )
    }

    /// Rename the library of `sheet` to the name that it holds. The write runs
    /// on after the sheet closes, as it does when the library closes: the
    /// sheet shows a failure while `presence` has it on screen, and once it has
    /// closed, the alert of the `uiStore` that the app has by then shows it.
    func save(
        _ sheet: OpenSheet,
        shownBy presence: ScreenPresence,
        orAlertIn uiStore: @escaping @MainActor () -> UiStore
    ) {
        let libraryId = sheet.id
        let state = sheet.state
        let trimmed = state.newName.trimmingCharacters(
            in: .whitespacesAndNewlines
        )
        state.isSaving = true
        state.error = nil
        UnansweredCommand.task(counting: unanswered) { [self] in
            do {
                try await sheet.service.renameLibrary(to: trimmed)
                if isOpen(sheet) { dismissSheet() }
            }
            catch {
                let what = "Failed to rename \(libraryId)"
                let shown = baeAppLogger.failure(what, error)
                state.isSaving = false
                guard let failure = shown else { return }
                presence.show(
                    failure,
                    orAlertIn: uiStore(),
                    title: String(localized: "Save failed")
                ) { state.error = $0 }
            }
        }
    }

    /// Whether `sheet` is the one still open.
    func isOpen(_ sheet: OpenSheet) -> Bool {
        self.sheet?.state === sheet.state
    }

    /// Close the sheet. A rename that it started goes on.
    func dismissSheet() {
        sheet = nil
    }

    /// Close the sheet, or end the read that would open it: another library
    /// takes the place of its library, or its library starts to close.
    func close() {
        readSlot.cancel()
        dismissSheet()
    }
}
