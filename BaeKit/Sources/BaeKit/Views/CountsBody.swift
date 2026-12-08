import SwiftUI

#if DEBUG
    /// Counts each run of a view's body on the counter in the window's
    /// environment (`viewWorkCounter`), under the view's type. Every view
    /// declares one (`@CountsBody(Name.self) private var countsBody`), and
    /// its body reads it once: it passes it to `countsLayout`, or, when the
    /// view counts its body runs only, discards it (`let _ = countsBody`).
    ///
    /// The read counts the run. SwiftUI also updates a view's dynamic
    /// properties when it then finds the body needs no new run, so the
    /// update counts nothing.
    @propertyWrapper
    public struct CountsBody: DynamicProperty {
        /// The type of the view that declares the property.
        let view: any View.Type
        @Environment(\.viewWorkCounter)
        private var counter

        public init(_ view: any View.Type) {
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
            counted.counter?.count(.body, of: counted.view)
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

        public init(_: any View.Type) {}
    }
#endif
