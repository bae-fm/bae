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
