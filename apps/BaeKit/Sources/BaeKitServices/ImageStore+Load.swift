import BaeKit
import BaeKitStore
import CoreGraphics
import os

private let logger = Logger.bae("ImageStore")

/// What a slot's load of a picture came to.
public enum ImageLoad {
    case loaded(DecodedImage)
    /// The store has no bytes for the picture.
    case noBytes
    case failed
}

extension ImageStore {
    /// Load `content` for a slot `pointSize` wide on its longer side: the
    /// decoded copy the store has, else one it reads. Nil when the load was
    /// cancelled. A picture with no bytes and a failed read each leave a
    /// trace in the log. `ask` is the slot's ask, which the load's request
    /// counts through (`ask()`); without one, the request makes its own.
    public func load(
        _ content: ImageContent,
        pointSize: CGFloat,
        displayScale: CGFloat,
        ask: ImageAsk? = nil
    ) async -> ImageLoad? {
        if let cached = cachedImage(
            content,
            pointSize: pointSize,
            displayScale: displayScale
        ) {
            return .loaded(cached)
        }
        do {
            guard
                let image = try await imageResult(
                    content,
                    pointSize: pointSize,
                    displayScale: displayScale,
                    turn: ImageTurn(),
                    present: nil,
                    ask: ask
                )
                .get()
            else {
                logger.warning("No bytes for \(content.description)")
                return .noBytes
            }
            return .loaded(image)
        }
        catch is CancellationError {
            return nil
        }
        catch {
            logger.error(
                "Failed to load \(content.description): \(String(reflecting: error))"
            )
            return .failed
        }
    }
}

/// An ask for a picture, which a debug build counts as unanswered from its
/// making until it goes away. A slot makes one as it decides to load, before
/// the task that loads runs, keeps it until the load ends, and hands it to
/// the load, whose request counts through it. A screenshot that waits for the
/// art it shows then waits for a load whose task has not started.
///
/// A fake core answers each load once, so an ask whose request joins a load
/// another request started stops counting in the fake's count
/// (`joinedARunningLoad()`), and counts on in the store's.
public final class ImageAsk: Sendable {
    #if DEBUG
        private let asked: UnansweredCount
        private let inTheFake: OSAllocatedUnfairLock<UnansweredCount?>

        init(asked: UnansweredCount, inTheFake: UnansweredCount?) {
            self.asked = asked
            self.inTheFake = OSAllocatedUnfairLock(initialState: inTheFake)
            asked.change(by: 1)
            inTheFake?.change(by: 1)
        }

        deinit {
            asked.change(by: -1)
            inTheFake.withLock { $0 }?.change(by: -1)
        }
    #else
        init() {}
    #endif

    /// The ask's request joined a load that another request started, which
    /// the fake answers once.
    func joinedARunningLoad() {
        #if DEBUG
            let count = inTheFake.withLock { count in
                defer { count = nil }
                return count
            }
            count?.change(by: -1)
        #endif
    }
}

extension ImageStore {
    /// An ask for a picture, counted as unanswered from now until it goes
    /// away.
    public func ask() -> ImageAsk {
        #if DEBUG
            ImageAsk(asked: asked, inTheFake: unanswered)
        #else
            ImageAsk()
        #endif
    }
}
