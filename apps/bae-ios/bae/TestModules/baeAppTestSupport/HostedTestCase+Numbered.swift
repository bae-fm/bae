extension HostedTestCase {
    /// `count` names that sort in their order, for the rows of a long list.
    nonisolated static func numbered(_ name: String, _ count: Int) -> [String] {
        (0..<count).map { String(format: "\(name) %03d", $0) }
    }
}
