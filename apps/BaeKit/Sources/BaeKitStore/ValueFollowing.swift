import BaeKit
import Foundation

/// How a value of a fast stream reached the view that draws it.
public enum FastValueArrival: Sendable {
    /// What the key held when the view started to follow it, or a fixed
    /// value of a shot: the view shows it at once.
    case current
    /// A new value the stream pushed: a bar or ring glides to it over the
    /// time until the next one is due.
    case pushed
}

/// A native view's following of one key of a fast stream: the stream hands
/// it each new value of the key on the main actor, at most four times a
/// second, and nothing runs between values. Starting to follow a key shows
/// what it holds at once.
@MainActor
public final class ValueFollowing<Value: Sendable & Equatable> {
    /// The key a view follows, and its route on the key's stream.
    private struct Followed {
        let source: LatestSource<Value>
        let route: KeyRoutes<Value>.Route
    }

    private let show: (Value?, FastValueArrival) -> Void
    private var followed: Followed?

    /// Follow, showing each value with `show`.
    public init(show: @escaping (Value?, FastValueArrival) -> Void) {
        self.show = show
    }

    /// Follow `source` from now on, showing what it holds at once; a source
    /// for the key already followed changes nothing.
    public func follow(_ source: LatestSource<Value>) {
        if let followed, followed.source.isSame(as: source) { return }
        stop()
        let route = source.stream.routes.add(source.key) { [weak self] value in
            self?.show(value, .pushed)
        }
        followed = Followed(source: source, route: route)
        show(source.latest, .current)
    }

    public func stop() {
        guard let followed else { return }
        followed.source.stream.routes.remove(followed.route)
        self.followed = nil
    }
}

extension LatestSource {
    /// Whether the key holds a value, under observation: a SwiftUI view that
    /// reads this in its body runs again as the key gains or loses its value,
    /// and for nothing of the values between or of the stream's other keys.
    /// What a view reads to show a native view only while there is something
    /// to draw.
    @MainActor
    public var observedHoldsValue: Bool { stream.routes[holdsValue: key] }
}

extension FastValueArrival {
    /// How a bar or ring that shows the share `shown` of its whole, or
    /// nothing, moves to `share`: a pushed share glides there from a shown
    /// share above zero. A bar that starts to show or empties shows at once,
    /// and so does a full one, so the view reaches done the moment core says
    /// done.
    public func glide(from shown: Double?, to share: Double) -> FastValueArrival
    {
        guard let shown, shown > 0, share > 0, share < 1 else {
            return .current
        }
        return self
    }
}
