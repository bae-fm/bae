import BaeKit
import Foundation

extension BridgeCoveredTracks {
    /// The tracks a row covers, worded: "Track 10", "Tracks 1 to 6", or a
    /// list of runs such as "Tracks 1, 3, and 7".
    public var text: String {
        switch self {
        case .one(let position):
            String(localized: "Track \(position)")
        case .runs(let runs):
            String(localized: "Tracks \(Self.list(of: runs))")
        }
    }

    private static func list(of runs: [BridgeTrackRun]) -> String {
        let numbers = runs.flatMap { run -> [String] in
            switch run.count {
            case 1: [run.first]
            case 2: [run.first, run.last]
            default: [String(localized: "\(run.first) to \(run.last)")]
            }
        }
        return ListFormatter.localizedString(byJoining: numbers)
    }
}
