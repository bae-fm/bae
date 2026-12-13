extension String {
    /// The first `limit` ASCII digits in the text.
    public func asciiDigits(upTo limit: Int) -> String {
        String(filter { $0.isASCII && $0.isNumber }.prefix(limit))
    }
}
