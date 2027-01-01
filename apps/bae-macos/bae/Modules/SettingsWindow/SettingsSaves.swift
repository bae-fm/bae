import BaeKitServices
import BaeKitStore
import MacServices

/// The saves of a settings page: each counts as a command until core has
/// answered it, and shows why it failed.
struct SettingsSaves {
    let commandCount: UnansweredCount?
    let showError: @MainActor (any Error) -> Void

    /// Starts `save` for a control that waits for no answer.
    @MainActor
    func start(_ save: @escaping @Sendable () async throws -> Void) {
        UnansweredCommand.task(counting: commandCount) {
            _ = await self.save(save)
        }
    }

    /// Saves what a field's person typed, for the field to keep or put back.
    @MainActor
    func save(_ save: () async throws -> Void) async -> CommitAnswer {
        await answer {
            try await save()
            return .stored
        }
    }

    /// `save` where core answers whether it took the value.
    @MainActor
    func answer(_ save: () async throws -> CommitAnswer) async -> CommitAnswer {
        await UnansweredCommand.run(counting: commandCount) {
            do {
                return try await save()
            }
            catch {
                showError(error)
                return .notStored
            }
        }
    }
}
