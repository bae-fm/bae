import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as Libraries closes, by why.
    static let leaveLibrariesExceptions: [Exception] = exceptions(
        of: .leaveLibraries,
        []
    )
}
