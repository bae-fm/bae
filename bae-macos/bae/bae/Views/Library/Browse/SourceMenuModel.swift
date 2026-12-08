import BaeKit
import SwiftUI

extension SourceMenuModel {
    /// What the pop-up of a field lists: a row for each source with its value
    /// under its name, a source with nothing for the field or that needs a
    /// key dimmed, one line that names the sources core could not reach, and
    /// a spinner until core has answered (`model` is `nil`).
    static func popUpEntries(
        _ model: SourceMenuModel?,
        offline: (String) -> String,
        none: String
    ) -> [MacPopUpEntry<BridgePersonSource?>] {
        guard let model else { return [.waiting] }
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
        if let unreachable = model.unreachable {
            entries.append(.note(offline(unreachable.named())))
        }
        return entries
    }
}

extension SourceMenuModel {
    /// The source the menu checks for a field whose value came from
    /// `checked`: that source once it has answered, and none while it asks.
    static func marked(
        _ checked: BridgePersonSource?,
        in model: SourceMenuModel?
    ) -> BridgePersonSource? {
        let asking =
            model?.rows
            .contains { row in
                guard row.source == checked, case .asking = row.line else {
                    return false
                }
                return true
            } ?? false
        return asking ? nil : checked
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
