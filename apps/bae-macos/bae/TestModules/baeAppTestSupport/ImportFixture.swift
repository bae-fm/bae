import Foundation

/// The import candidates the run's library holds, as `apps/bae-macos/test.sh`
/// writes them into the library the host opens: `total` folders named
/// `Release 000` on, each state of Found's in turn.
enum ImportFixture {
    /// A state of Found's that the stored rows hold, in the order the
    /// folders take them.
    enum State: CaseIterable {
        case notLookedUp, needsYou, identified, unmatched, lookupError, error,
            importError
    }

    static let total = 200

    /// The state of the folder numbered `index`.
    static func state(at index: Int) -> State {
        State.allCases[index % State.allCases.count]
    }

    /// The state of the folder named `Release 000` on, or nil for another name.
    static func state(ofFolder name: String) -> State? {
        guard name.count == 11, name.hasPrefix("Release "),
            let index = Int(name.dropFirst(8))
        else { return nil }
        return state(at: index)
    }

    /// How many of the folders are in a state of `states`.
    static func count(in states: Set<State>) -> Int {
        (0..<total).filter { states.contains(state(at: $0)) }.count
    }
}
