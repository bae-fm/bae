import BaeKit

#if DEBUG
    import Foundation
    import os

    /// The values core answers the screen reads with, held while a test counts
    /// an interaction and handed on one at a time (spec 11.5).
    ///
    /// Core answers on threads of its own, so how many values reach the main
    /// actor between two layout turns, and so how often a window lays out,
    /// would differ from run to run. While the answers are held, each read
    /// goes on pulling its values from core and each value waits in its
    /// read's line until `release` hands it on. The test's wait calls
    /// `release` only once the app has nothing left to lay out or animate and
    /// core has nothing left to hand its reads, and it hands on the first
    /// value of the read the app opened first, so the order is the same in
    /// every run.
    public enum HeldAnswers {
        /// A value on its way to its screen.
        typealias Delivery = @MainActor @Sendable () -> Void

        private struct State {
            var holding = false
            /// How many subscriptions have been opened.
            var opened = 0
            /// The values that wait for their turn, in the order each read
            /// pulled them, by the number of the read's opening.
            var lines: [Int: [Delivery]] = [:]
        }

        private static let state = OSAllocatedUnfairLock(initialState: State())

        /// The number of a subscription opened now, which orders its values
        /// among the held ones.
        static func opening() -> Int {
            state.withLock { state in
                state.opened += 1
                return state.opened
            }
        }

        /// From now on, each value that arrives waits until `release` hands
        /// it on.
        public static func hold() {
            state.withLock { $0.holding = true }
        }

        /// Hands on every value that waits, and holds none from now on.
        @MainActor
        public static func stopHolding() {
            let lines = state.withLock { state in
                state.holding = false
                defer { state.lines = [:] }
                return state.lines
            }
            for opening in lines.keys.sorted() {
                for delivery in lines[opening] ?? [] { delivery() }
            }
        }

        /// How many values wait for their turn.
        public static var waiting: Int {
            state.withLock { $0.lines.values.reduce(0) { $0 + $1.count } }
        }

        /// Hands on the first held value of the read opened first, and
        /// returns whether there was one. The caller calls this only once
        /// nothing else can arrive before the app takes a value.
        @MainActor
        @discardableResult
        public static func release() -> Bool {
            let delivery = state.withLock { state -> Delivery? in
                guard let opening = state.lines.keys.min() else { return nil }
                let delivery = state.lines[opening]?.removeFirst()
                if state.lines[opening]?.isEmpty == true {
                    state.lines[opening] = nil
                }
                return delivery
            }
            guard let delivery else { return false }
            delivery()
            return true
        }

        /// Hands `delivery`, the value of the read numbered `opening`, on at
        /// once while nothing is held, and else when `release` takes it.
        @MainActor
        static func offer(opening: Int, _ delivery: @escaping Delivery) {
            let held = state.withLock { state -> Bool in
                guard state.holding else { return false }
                state.lines[opening, default: []].append(delivery)
                return true
            }
            if !held { delivery() }
        }
    }
#endif
