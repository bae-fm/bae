import BaeKit

#if DEBUG
    import CoreFoundation
    import os
    import SwiftUI

    /// Each kind of SwiftUI work of a view that a counter counts
    /// (`CountsBody`, `countsLayout`).
    public enum ViewWork: CaseIterable, Sendable {
        /// The view's body ran.
        case body
        /// SwiftUI asked a view of the body for its size.
        case size
        /// SwiftUI placed a view of the body.
        case placement
        /// SwiftUI asked a view of the body where one of its alignment guides
        /// is.
        case alignment
    }

    /// What counts the SwiftUI work of a window's views: a test makes one and
    /// puts it in the window's environment (`viewWorkCounter`), starts an
    /// interaction (`startInteraction`), and reads the interaction's counts
    /// once the app has settled.
    @MainActor
    public final class ViewWorkCounter {
        private var counts: [String: ViewCounts] = [:]
        /// The interaction the counts are of, an object that no interaction
        /// of any counter shares, so that a laid-out view's mark
        /// (`CountedNode`) from an earlier interaction never matches.
        private var interaction = Interaction()
        /// The view instances that have run their body in the interaction.
        private var ranBody: Set<Namespace.ID> = []
        /// The turns of the main run loop so far. The run loop's observer
        /// adds to it from a plain closure that guards the count with a lock
        /// and makes no isolation check, because `MainActor.assumeIsolated`
        /// crashes in that closure.
        private nonisolated static let runLoopTurns = OSAllocatedUnfairLock(
            initialState: 0
        )
        private var lastLayoutTurn: Int?

        /// Core Foundation sends this activity once at the start of each
        /// iteration, including iterations that process work without sleeping.
        private static let observeTurns: Void = {
            let turns = runLoopTurns
            guard
                let observer = CFRunLoopObserverCreateWithHandler(
                    nil,
                    CFRunLoopActivity.beforeTimers.rawValue,
                    true,
                    CFIndex.min,
                    { _, _ in
                        turns.withLock { $0 += 1 }
                    }
                )
            else {
                preconditionFailure(
                    "The view work counter could not observe the main run loop"
                )
            }
            CFRunLoopAddObserver(CFRunLoopGetMain(), observer, .commonModes)
        }()

        /// The turns of the main run loop, since the interaction started, in
        /// which SwiftUI asked any counted view of the window a layout
        /// question it had not asked that view before: how many times the
        /// window laid out anew.
        public private(set) var layoutTurns = 0

        public init() {
            _ = Self.observeTurns
        }

        /// Forgets every count, so that the counts from here on are those of
        /// the interaction the test performs next.
        public func startInteraction() {
            counts = [:]
            ranBody = []
            layoutTurns = 0
            lastLayoutTurn = nil
            interaction = Interaction()
        }

        /// Counts a run of the body of `instance`, a view named `view`
        /// (`ViewWorkNames`).
        func countBody(of view: String, instance: Namespace.ID) {
            count(.body, of: view, first: ranBody.insert(instance).inserted)
        }

        /// Counts `question`, which SwiftUI asked `node`, a view of the body
        /// of a view named `view`, unless SwiftUI has asked the node the same
        /// question before, in this interaction or an earlier one. AppKit
        /// and UIKit lay a window out again for events of their own, such as
        /// a sheet that closes, and SwiftUI asks a view again what it no
        /// longer remembers: how many of those passes and asks an interaction
        /// gets varies from run to run. Each repeats questions and asks no
        /// new one, so it adds nothing to the counts or to `layoutTurns`.
        /// Two questions whose lengths differ by a rounding error are one
        /// question (`LayoutQuestion.rounded`).
        func countLayout(
            _ question: LayoutQuestion,
            of view: String,
            node: CountedNode
        ) {
            guard node.asked.insert(question.rounded).inserted else { return }
            let first = node.interaction !== interaction
            node.interaction = interaction
            count(question.work, of: view, first: first)
        }

        /// Counts one piece of `work` of the views named `view`; `first`
        /// when it is the first work of its instance in the interaction.
        private func count(_ work: ViewWork, of view: String, first: Bool) {
            counts[view, default: ViewCounts()]
                .add(work, firstOfItsInstance: first)
            let turn = Self.runLoopTurns.withLock { $0 }
            if work != .body, lastLayoutTurn != turn {
                lastLayoutTurn = turn
                layoutTurns += 1
            }
        }

        /// The work SwiftUI has done in the window for the views named
        /// `view`: a view type's name after the names of the types it is
        /// declared in, such as `MacWelcomeHome.Content`, without its module,
        /// its generic arguments or the scopes of private types. Nil when no
        /// such view has run its body or been laid out in the window.
        public func work(of view: String) -> ViewCounts? {
            counts[view]
        }

        /// The work of every view that has run its body or been laid out in
        /// the window, by name.
        public var allWork: [String: ViewCounts] { counts }
    }

    /// The identity of one interaction of one counter. A view's mark keeps
    /// the object alive, so no later interaction can take its place in memory.
    final class Interaction: Sendable {}

    /// One view of a body that SwiftUI lays out, as a counter counts it: the
    /// counter marks it with the interaction it last counted a question in,
    /// so it counts each such view once in an interaction, and with the
    /// questions SwiftUI has asked it, so it counts each of them once.
    @MainActor
    final class CountedNode {
        var interaction: Interaction?
        /// The different questions SwiftUI has asked the view since SwiftUI
        /// made it.
        var asked: Set<LayoutQuestion> = []

        nonisolated init() {}
    }

    /// One question that SwiftUI asks a view as it lays the window out.
    enum LayoutQuestion: Hashable, Sendable {
        /// The alignment guide an alignment question asks for.
        enum Guide: Equatable, Sendable {
            case horizontal(HorizontalAlignment)
            case vertical(VerticalAlignment)
        }

        /// The view's size for a proposal.
        case size(ProposedViewSize)
        /// The view's place in bounds.
        case placement(ProposedViewSize, in: CGRect)
        /// Where the view's guide is in bounds.
        case alignment(Guide, ProposedViewSize, in: CGRect)

        /// Which kind of work the question is.
        var work: ViewWork {
            switch self {
            case .size: .size
            case .placement: .placement
            case .alignment: .alignment
            }
        }

        /// The question with each length rounded to a 1,024th of a point.
        /// SwiftUI adds and subtracts the lengths it proposes, and on a screen
        /// with three pixels to a point, whose lengths are thirds of a point,
        /// it asks a view about a width of 65 and then of 64.99999999999999.
        var rounded: LayoutQuestion {
            switch self {
            case .size(let proposal):
                .size(Self.rounded(proposal))
            case .placement(let proposal, let bounds):
                .placement(Self.rounded(proposal), in: Self.rounded(bounds))
            case .alignment(let guide, let proposal, let bounds):
                .alignment(
                    guide,
                    Self.rounded(proposal),
                    in: Self.rounded(bounds)
                )
            }
        }

        private static func rounded(_ proposal: ProposedViewSize)
            -> ProposedViewSize
        {
            ProposedViewSize(
                width: proposal.width.map(rounded),
                height: proposal.height.map(rounded)
            )
        }

        private static func rounded(_ bounds: CGRect) -> CGRect {
            CGRect(
                x: rounded(bounds.origin.x),
                y: rounded(bounds.origin.y),
                width: rounded(bounds.width),
                height: rounded(bounds.height)
            )
        }

        /// `length` to a 1,024th of a point. A length too large to scale,
        /// such as the largest finite one, has no fraction to round.
        private static func rounded(_ length: CGFloat) -> CGFloat {
            let scaled = length * 1024
            return scaled.isFinite ? scaled.rounded() / 1024 : length
        }

        /// Hashes the proposal and the bounds. SwiftUI's guides have no
        /// hash, so two alignment questions that differ only in their guide
        /// share one, and `==` tells them apart.
        func hash(into hasher: inout Hasher) {
            switch self {
            case .size(let proposal):
                hash(proposal, into: &hasher)
            case .placement(let proposal, let bounds),
                .alignment(_, let proposal, let bounds):
                hash(proposal, into: &hasher)
                hasher.combine(bounds.origin.x)
                hasher.combine(bounds.origin.y)
                hasher.combine(bounds.width)
                hasher.combine(bounds.height)
            }
        }

        private func hash(
            _ proposal: ProposedViewSize,
            into hasher: inout Hasher
        ) {
            hasher.combine(proposal.width)
            hasher.combine(proposal.height)
        }
    }

    /// The SwiftUI work of one view: of every instance of its type in the
    /// window, in all.
    public struct ViewCounts: Equatable, Sendable {
        /// How many times each kind of work was done.
        private var done: [ViewWork: Int] = [:]
        /// How many of its instances ran their body.
        public private(set) var instances = 0
        /// How many of the views its bodies built SwiftUI asked a layout
        /// question it had not asked them before.
        public private(set) var laidOut = 0

        public init() {}

        /// How many times `work` was done: how many times its body ran, or
        /// how many different questions SwiftUI asked the views of its body
        /// for their size, their place, or where one of their alignment
        /// guides is.
        public func count(of work: ViewWork) -> Int {
            done[work, default: 0]
        }

        /// How many times its body ran.
        public var bodies: Int { count(of: .body) }
        /// How many times SwiftUI asked a view of its body for its size.
        public var sizes: Int { count(of: .size) }
        /// How many times SwiftUI placed a view of its body.
        public var placements: Int { count(of: .placement) }

        mutating func add(_ work: ViewWork, firstOfItsInstance first: Bool) {
            done[work, default: 0] += 1
            guard first else { return }
            if work == .body {
                instances += 1
            }
            else {
                laidOut += 1
            }
        }
    }

    extension EnvironmentValues {
        /// What counts the SwiftUI work of the window's views, nil in a
        /// window the person uses.
        @Entry
        public var viewWorkCounter: ViewWorkCounter?
    }

    /// The names a `ViewWorkCounter` counts views under, made once for each
    /// view type.
    @MainActor
    enum ViewWorkNames {
        private static var names: [ObjectIdentifier: String] = [:]

        /// The name of views of type `view`.
        static func name(of view: Any.Type) -> String {
            let key = ObjectIdentifier(view)
            if let name = names[key] {
                return name
            }
            var plain = ""
            var depth = 0
            // A function argument's arrow does not end a generic argument list.
            var previous: Character?
            for character in String(reflecting: view) {
                defer { previous = character }
                switch character {
                case "<": depth += 1
                case ">" where previous != "-": depth -= 1
                default: if depth == 0 { plain.append(character) }
                }
            }
            let name =
                plain.split(separator: ".")
                .dropFirst()
                .filter { !$0.hasPrefix("(") }
                .joined(separator: ".")
            names[key] = name
            return name
        }
    }
#endif
