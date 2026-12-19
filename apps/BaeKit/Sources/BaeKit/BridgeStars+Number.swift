extension BridgeStars {
    /// How many stars this is, one to five.
    public var number: Int {
        switch self {
        case .one: 1
        case .two: 2
        case .three: 3
        case .four: 4
        case .five: 5
        }
    }
}
