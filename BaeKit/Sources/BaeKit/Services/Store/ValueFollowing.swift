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
    private let show: (Value?, FastValueArrival) -> Void
    private var source: LatestSource<Value>?
    private var route: KeyRoutes<Value>.Route?

    /// Follow, showing each value with `show`.
    public init(show: @escaping (Value?, FastValueArrival) -> Void) {
        self.show = show
    }

    /// Follow `source` from now on, showing what it holds at once; a source
    /// for the key already followed changes nothing.
    public func follow(_ source: LatestSource<Value>) {
        if let current = self.source, current.isSame(as: source) { return }
        stop()
        self.source = source
        route = source.stream.routes.add(source.key) { [weak self] value in
            self?.show(value, .pushed)
        }
        show(source.latest, .current)
    }

    public func stop() {
        if let source, let route {
            source.stream.routes.remove(route)
        }
        source = nil
        route = nil
    }
}

extension FastValueArrival {
    /// How a bar or ring shows `share` of its whole: a full one shows at
    /// once, so the view reaches done the moment core says done.
    public func toward(share: Double) -> FastValueArrival {
        share >= 1 ? .current : self
    }
}
