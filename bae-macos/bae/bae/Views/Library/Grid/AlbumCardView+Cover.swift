import AppKit
import BaeKit
import OSLog

private let logger = Logger.bae("AlbumCardView")

/// What a card's cover shows, as `Artwork` shows it: the missing-art tile
/// while the cover has no image or none to load, the image once the store
/// gives it, or the retry face once its load failed, which a click loads
/// again.
enum AlbumCardFace: Equatable {
    case missing
    case image(CGImage)
    case failed

    /// The retry face's icon in `color`, for a cover of `coverSide` points,
    /// as `ImagePlaceholderView` draws it.
    @MainActor
    static func retryIcon(coverSide: CGFloat, color: CGColor) -> NSImage {
        let icon =
            ImagePlaceholderView.usesCompactChrome(pointSize: coverSide)
            ? ThemeIcon.medium : ThemeIcon.large
        guard let tint = NSColor(cgColor: color) else {
            preconditionFailure("a theme colour resolves to no NSColor")
        }
        let symbol =
            NSImage.SymbolConfiguration(
                pointSize: icon.size,
                weight: icon.weight.platformWeight
            )
            .applying(.init(paletteColors: [tint]))
        guard
            let image = NSImage(
                systemSymbolName: "arrow.clockwise.circle.fill",
                accessibilityDescription: nil
            )?
            .withSymbolConfiguration(symbol)
        else {
            preconditionFailure(
                "the system has no arrow.clockwise.circle.fill symbol"
            )
        }
        return image
    }
}

/// One load of a card's cover: the image, at the side and scale it decodes
/// at, and which time of asking.
struct AlbumCardCoverRequest: Equatable {
    let cover: BridgeImageRef?
    let side: CGFloat
    let scale: CGFloat
    let attempt: Int
}

extension AlbumCardView {
    /// Shows the cover the card's content names at the card's decode side
    /// and its window's scale: at once when the store has it decoded, and
    /// otherwise once its load ends, until which a card keeps showing the
    /// same cover at another size, as `Artwork` does. A card with no window
    /// loads nothing.
    func loadCover() {
        guard let content, let scale = window?.backingScaleFactor else {
            return
        }
        let request = AlbumCardCoverRequest(
            cover: content.album.cover,
            side: decodeSide,
            scale: scale,
            attempt: attempt
        )
        guard request != loading else { return }
        let sameCover = loading?.cover == request.cover
        stopLoading()
        loading = request
        guard let cover = request.cover else {
            face = .missing
            return
        }
        let image = ImageContent.libraryImage(cover)
        if let decoded = images.cachedImage(
            image,
            pointSize: request.side,
            displayScale: scale
        ) {
            face = .image(decoded.bitmap)
            return
        }
        if !sameCover {
            face = .missing
        }
        let images = images
        load = Task { [weak self] in
            do {
                let decoded = try await images.image(
                    image,
                    pointSize: request.side,
                    displayScale: scale
                )
                guard !Task.isCancelled else { return }
                self?.face =
                    decoded.map { AlbumCardFace.image($0.bitmap) } ?? .missing
            }
            catch is CancellationError {
                return
            }
            catch {
                logger.warning(
                    "Failed to load \(image.description): \(String(reflecting: error))"
                )
                self?.face = .failed
            }
        }
    }

    /// Cancels the cover's load; the next `loadCover` starts it again.
    func stopLoading() {
        load?.cancel()
        load = nil
        loading = nil
    }

    /// Loads a cover that failed again.
    func retryCover() {
        attempt += 1
        loadCover()
    }
}
