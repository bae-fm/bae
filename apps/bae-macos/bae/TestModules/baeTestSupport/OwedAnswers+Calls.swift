import FakeCore

extension OwedAnswers {
    /// The arguments of each call named `name` that the app made, in order.
    public func arguments(ofCalls name: String) -> [String] {
        calls.all.filter { $0.name == name }.map(\.arguments)
    }
}
