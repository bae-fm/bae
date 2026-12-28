import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

extension SourceMenuAnswer {
    /// What the pop-up of a field lists: a row for each source with its value
    /// under its name, a source with nothing for the field or that needs a
    /// key dimmed, one line that says a busy MusicBrainz keeps the sources
    /// asking, one line that names the sources core could not reach, last
    /// Discogs' data notice as a link that `open` opens while a row shows a
    /// value from Discogs. The pop-up of a person who links no record is one
    /// line that says so, and a spinner until core has answered (`answer` is
    /// `nil`).
    static func popUpEntries(
        _ answer: SourceMenuAnswer?,
        offline: (String) -> String,
        none: String,
        open: @escaping (URL) -> Void
    ) -> [MacPopUpEntry<BridgePersonSource?>] {
        let model: SourceMenuModel
        switch answer {
        case nil: return [.waiting]
        case .noLinkedRecord: return [.note(noLinkedRecordLine)]
        case .sources(let sources): model = sources
        }
        var entries = model.rows.map { row in
            MacPopUpEntry.option(
                MacPopUpOption(
                    verbatim: row.source.name,
                    value: Optional(row.source),
                    disabled: !row.line.gives,
                    detail: row.line.detail(none: none),
                    choose: row.line.choose
                )
            )
        }
        if model.musicBrainzBusy {
            entries.append(.note(.musicBrainzBusy))
        }
        if let unreachable = model.unreachable {
            entries.append(.note(offline(unreachable.named())))
        }
        if let page = model.discogsPage {
            entries.append(.divider)
            entries.append(
                .command(.link(bridgeDiscogsDataNotice()) { open(page) })
            )
        }
        return entries
    }
}

extension SourceMenuLine {
    /// The line under the source's name in the menu.
    fileprivate func detail(none: String) -> MacMenuDetail {
        switch self {
        case .asking: .spinner
        case .gives(let shown, _): .text(shown)
        case .nothing: .text(none)
        case .needsKey: .text(String(localized: "Needs a key"))
        }
    }
}
