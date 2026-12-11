import BaeKit

#if DEBUG
    import SwiftUI

    /// Each kind of SwiftUI work of a view that a counter counts
    /// (`CountsBody`, `countsLayout`).
    public enum ViewWork: Sendable {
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
    /// puts it in the window's environment (`viewWorkCounter`), and reads the
    /// counts once the work is over.
    @MainActor
    public final class ViewWorkCounter {
        private var counts: [String: ViewCounts] = [:]

        public init() {}

        /// Counts one piece of `work` of the views named `view`
        /// (`ViewWorkNames`).
        func count(_ work: ViewWork, of view: String) {
            counts[view, default: ViewCounts()].add(work)
        }

        /// The work SwiftUI has done in the window for the views named
        /// `view`: a view type's name after the names of the types it is
        /// declared in, such as `MacWelcomeHome.Content`, without its module,
        /// its generic arguments or the scopes of private types. Nil when no
        /// such view has run its body in the window.
        public func work(of view: String) -> ViewCounts? {
            counts[view]
        }
    }

    /// The SwiftUI work of one view: of every instance of its type in the
    /// window, in all.
    public struct ViewCounts: Equatable, Sendable {
        /// How many times its body ran.
        public var bodies = 0
        /// How many times SwiftUI asked a view of its body for its size.
        public var sizes = 0
        /// How many times SwiftUI placed a view of its body.
        public var placements = 0
        /// How many times SwiftUI asked a view of its body where one of its
        /// alignment guides is.
        public var alignments = 0

        public init() {}

        mutating func add(_ work: ViewWork) {
            switch work {
            case .body: bodies += 1
            case .size: sizes += 1
            case .placement: placements += 1
            case .alignment: alignments += 1
            }
        }

        /// The work done since `earlier`, a reading of the same view.
        public static func - (later: Self, earlier: Self) -> Self {
            var since = Self()
            since.bodies = later.bodies - earlier.bodies
            since.sizes = later.sizes - earlier.sizes
            since.placements = later.placements - earlier.placements
            since.alignments = later.alignments - earlier.alignments
            return since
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
            for character in String(reflecting: view) {
                switch character {
                case "<": depth += 1
                case ">": depth -= 1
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
