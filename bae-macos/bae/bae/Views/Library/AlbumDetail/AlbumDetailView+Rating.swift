import BaeKit

extension AlbumDetailView {
    /// Sets the person's rating on the album or a track to these stars, or
    /// clears it when stars is nil. When the write fails, the app shows the
    /// error.
    func rate(_ target: BridgeRatingTarget, _ stars: BridgeStars?) {
        library.rate(target, stars, showingErrorsIn: uiStore)
    }
}

extension AlbumDetailView {
    /// Turns the person's heart on the album or a track on or off, returning
    /// once the write does. When the write fails, the app shows the error.
    func setHearted(_ target: BridgeRatingTarget, _ hearted: Bool) async {
        await library.setHearted(target, hearted, showingErrorsIn: uiStore)
    }
}

extension Library {
    /// Sets the person's rating on the album or a track to these stars, or
    /// clears it when stars is nil. When the write fails, `uiStore` shows the
    /// error.
    func rate(
        _ target: BridgeRatingTarget,
        _ stars: BridgeStars?,
        showingErrorsIn uiStore: UiStore
    ) {
        let albumWrites = albumWrites
        // Nothing keeps or cancels this task: the library saves the
        // person's rating even when they leave the page right away.
        Task {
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
    func setHearted(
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
