import BaeKit
import Foundation

extension BridgeCoveredTracks {
    /// The tracks a row covers, worded: "Track 10", "Tracks 1 to 6", or a
    /// list of runs such as "Tracks 1, 3 and 7".
    var text: String {
        let numbers = runs.flatMap { run -> [String] in
            switch run.count {
            case 1: [run.first]
            case 2: [run.first, run.last]
            default: [String(localized: "\(run.first) to \(run.last)")]
            }
        }
        let list = ListFormatter.localizedString(byJoining: numbers)
        return runs.count == 1 && runs[0].count == 1
            ? String(localized: "Track \(list)")
            : String(localized: "Tracks \(list)")
    }
}
