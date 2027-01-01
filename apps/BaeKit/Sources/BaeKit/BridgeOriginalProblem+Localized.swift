import Foundation

extension BridgeOriginalProblem {
    /// The word for a release with an original that this computer, which keeps
    /// the library, can't read ("Missing").
    public var localizedWord: String {
        localizedCoreString(bridgeOriginalProblemKey(problem: self))
    }
}
