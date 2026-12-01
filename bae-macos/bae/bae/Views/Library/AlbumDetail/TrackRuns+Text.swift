import BaeKit
import Foundation

extension [BridgeTrackRun] {
    /// The tracks the runs cover, worded for a credit row or a work: `Track
    /// 10`, `Tracks 1 to 6`, `Tracks 1, 3 and 7`. A row that covers every
    /// track has no runs, and no words.
    var text: String? {
        guard let first else { return nil }
        let numbers = flatMap { run -> [String] in
            switch run.count {
            case 1: [run.first]
            case 2: [run.first, run.last]
            default: [String(localized: "\(run.first) to \(run.last)")]
            }
        }
        let list = ListFormatter.localizedString(byJoining: numbers)
        return count == 1 && first.count == 1
            ? String(localized: "Track \(list)")
            : String(localized: "Tracks \(list)")
    }
}
