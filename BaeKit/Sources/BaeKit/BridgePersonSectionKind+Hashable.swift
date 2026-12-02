extension BridgePersonSectionKind: Hashable {
    /// Two kinds are the same section when they name the same albums, works
    /// or role: a role is told by the key core handed over, not by the words
    /// that head it.
    public static func == (
        first: BridgePersonSectionKind,
        second: BridgePersonSectionKind
    ) -> Bool {
        switch (first, second) {
        case (.albums, .albums), (.works, .works), (.members, .members),
            (.memberOf, .memberOf):
            true
        case (.role(_, let one), .role(_, let other)):
            one.role == other.role && one.roleWords == other.roleWords
        default: false
        }
    }

    public func hash(into hasher: inout Hasher) {
        switch self {
        case .albums: hasher.combine(0)
        case .works: hasher.combine(1)
        case .members: hasher.combine(3)
        case .memberOf: hasher.combine(4)
        case .role(_, let role):
            hasher.combine(2)
            hasher.combine(role.role)
            hasher.combine(role.roleWords)
        }
    }
}
