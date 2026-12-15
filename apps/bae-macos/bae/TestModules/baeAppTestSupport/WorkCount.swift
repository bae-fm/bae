/// A count that a test's view builder or body bumps, read after the steps.
@MainActor
final class WorkCount {
    private(set) var value = 0

    /// Counts one run of the builder or body that returns `view`.
    func counting<Counted>(_ view: Counted) -> Counted {
        value += 1
        return view
    }
}
