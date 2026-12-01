import BaeKit
import SwiftUI

extension BridgeReleaseDetails {
    /// What Details says of the release itself: each fact a label and its
    /// value, left out when the release states none. `albumYear` is the
    /// year the release shares with its album unless its own read says
    /// another.
    func facts(albumYear: Int?) -> [ReleaseFact] {
        let separator = localizedCoreString("core.label.list_separator")
        let year = distinctYear.map(Int.init) ?? albumYear
        return [
            ReleaseFact(
                label: "Label",
                value: labels.flatMap(\.names).joined(separator: separator)
            ),
            ReleaseFact(
                label: "Catalog number",
                value: labels.flatMap(\.catalogNumbers)
                    .joined(separator: separator)
            ),
            ReleaseFact(label: "Country", value: PressingText.line(areaTerms)),
            ReleaseFact(
                label: "Released",
                value: year.map { PressingText.year($0) } ?? ""
            ),
            ReleaseFact(
                label: "Medium",
                value: PressingText.line(mediaTerms)
            ),
            ReleaseFact(label: "Length", value: totalDuration?.text ?? ""),
            ReleaseFact(label: "Audio", value: sourceAudio?.text ?? ""),
        ]
        .filter { !$0.value.isEmpty }
    }
}

/// A fact of a release: what it is, and its value as the viewer reads it.
struct ReleaseFact: Equatable {
    let label: LocalizedStringKey
    let value: String
}
