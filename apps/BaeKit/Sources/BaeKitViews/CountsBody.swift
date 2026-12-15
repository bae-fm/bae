import BaeKit
import SwiftUI

#if DEBUG
    /// Counts each run of a view's body on the counter in the window's
    /// environment (`viewWorkCounter`), under the view's type. Every view
    /// declares one (`@CountsBody(Name.self) private var countsBody`), and
    /// its body reads it once: it passes it to `countsLayout`, or, when the
    /// view counts its body runs only, discards it (`let _ = countsBody`).
    /// A view modifier's body counts its runs the same way, under the
    /// modifier's type.
    ///
    /// The read counts the run. SwiftUI also updates a view's dynamic
    /// properties when it then finds the body needs no new run, so the
    /// update counts nothing. Each instance of the view has its own
    /// namespace, by which the counter tells whether the instance has run
    /// its body yet in the interaction. A namespace keeps no value in the
    /// view, so SwiftUI still finds a view equal to the one it replaces when
    /// its other properties are.
    @propertyWrapper
    public struct CountsBody: DynamicProperty {
        /// The type of the view or modifier that declares the property.
        let view: Any.Type
        @Environment(\.viewWorkCounter)
        private var counter
        @Namespace
        private var instance

        public init(_ view: Any.Type) {
            self.view = view
        }

        /// What the body passes to `countsLayout`. The body reads it once
        /// each time it runs, so each read counts one run.
        @MainActor
        public var wrappedValue: CountedBody {
            let counted = CountedBody(
                counter: counter,
                view: ViewWorkNames.name(of: view)
            )
            counted.counter?.countBody(of: counted.view, instance: instance)
            return counted
        }
    }

    /// A view's counter and the name it counts the view's work under.
    public struct CountedBody {
        let counter: ViewWorkCounter?
        let view: String
    }
#else
    /// A release build counts nothing.
    @propertyWrapper
    public struct CountsBody {
        public var wrappedValue: Self { self }

        public init(_: Any.Type) {}
    }
#endif
