import BaeKit

extension DisplayError {
    /// The causes a notice's details show: the category's line, then the
    /// detail when there is one.
    public var detailText: String {
        guard let detail else { return line }
        return "\(line)\n\(detail)"
    }
}
