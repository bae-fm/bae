import BaeKit
import BaeKitServices
import BaeKitStore
import MacServices

extension Library {
    /// Sets the person's rating on the album or a track to these stars, or
    /// clears it when stars is nil. When the write fails, `uiStore` shows the
    /// error.
    public func rate(
        _ target: BridgeRatingTarget,
        _ stars: BridgeStars?,
        showingErrorsIn uiStore: UiStore
    ) {
        let albumWrites = albumWrites
        let sent = UnansweredCommand()
        // Nothing keeps or cancels this task: the library saves the
        // person's rating even when they leave the page right away.
        Task {
            defer { withExtendedLifetime(sent) {} }
            do {
                try await albumWrites.setRating(target, stars)
            }
            catch {
                await uiStore.showError(error)
            }
        }
    }

    /// Turns the person's heart on the album or a track on or off, returning
    /// once the write does. When the write fails, `uiStore` shows the error.
    public func setHearted(
        _ target: BridgeRatingTarget,
        _ hearted: Bool,
        showingErrorsIn uiStore: UiStore
    ) async {
        do {
            try await albumWrites.setHearted(target, hearted)
        }
        catch {
            await uiStore.showError(error)
        }
    }
}
