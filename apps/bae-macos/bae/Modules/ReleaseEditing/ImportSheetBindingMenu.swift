import BaeKit
import BaeKitViews
import SwiftUI

/// The pop-up on the sheet's caption for the CUE FILE references with no
/// audio bound.
struct ImportSheetUnboundMenu: View {
    @CountsBody(ImportSheetUnboundMenu.self)
    private var countsBody

    let sheet: BridgeSheetGroup
    let actions: SheetCaptionActions

    @Environment(BugReports.self)
    private var bugReports
    @State
    private var menu = SheetLinesMenu()
    @State
    private var hovering = false

    var body: some View {
        MacButton(
            kind: .plain,
            isOpen: menu.isOpen,
            menu: {
                menuLines.entries
            },
            opened: { menu.opened($0, of: menuLines) }
        ) {
            Text(localizedCoreString("ui.import.sheet.choose_audio"))
                .themeText(.mono)
                .foregroundStyle(Theme.warning)
                .cutLine(.prose)
                .hoverPlate(hovering)
        }
        .onHover { hovering = $0 }
        .accessibilityLabel(String(localized: "Audio file"))
        .accessibilityValue(
            Text(localizedCoreString("ui.import.sheet.choose_audio"))
        )
        .countsLayout(countsBody)
    }

    private var menuLines: MenuSheetLines {
        MenuSheetLines(
            sheetId: sheet.sheetId,
            lines: sheet.unboundReferences,
            actions: actions,
            bugReports: bugReports,
            menu: menu
        )
    }
}

/// One entry of a FILE line's binding menu. A line's entries are each audio
/// file core offers or refuses for it, in core's order, then binding none.
enum ImportSheetBindingChoice: Hashable {
    /// A file core offers; choosing it binds it to the line.
    case offered(fileId: String, name: String, isBound: Bool)
    /// A file core refuses, with core's reason. It is listed, dimmed, so the
    /// menu explains itself instead of being empty, and is never chosen.
    case refused(name: String, reason: String)
    /// Binding no audio to the line.
    case describesNothing(isBound: Bool)

    static func choices(
        for line: BridgeSheetLine,
        of options: [BridgeSheetBindingOption]
    ) -> [Self] {
        let files: [Self] = options.map { option in
            if let reason = option.offer.refusalLine {
                return .refused(name: option.name, reason: reason)
            }
            return .offered(
                fileId: option.fileId,
                name: option.name,
                isBound: line.bound?.fileId == option.fileId
            )
        }
        return files + [.describesNothing(isBound: line.bound == nil)]
    }
}

/// The items of one FILE line's binding menu, one per
/// `ImportSheetBindingChoice`.
struct ImportSheetBindingItems: MacMenuPart {
    let line: BridgeSheetLine
    let options: [BridgeSheetBindingOption]
    let onBind: (String?) -> Void

    var entries: [MacMenuEntry] {
        var entries: [MacMenuEntry] = []
        let choices = ImportSheetBindingChoice.choices(for: line, of: options)
        for choice in choices {
            switch choice {
            case .offered(let fileId, let name, let isBound):
                entries.append(
                    .item(
                        MacMenuItem(verbatim: name, checked: isBound) {
                            onBind(fileId)
                        }
                    )
                )
            case .refused(let name, let reason):
                entries.append(
                    .item(
                        MacMenuItem(
                            verbatim: "\(name): \(reason)",
                            disabled: true
                        ) {}
                    )
                )
            case .describesNothing(let isBound):
                if !entries.isEmpty { entries.append(.divider) }
                entries.append(
                    .item(
                        MacMenuItem(
                            verbatim: localizedCoreString(
                                "ui.import.sheet.describes_nothing"
                            ),
                            checked: isBound
                        ) { onBind(nil) }
                    )
                )
            }
        }
        return entries
    }
}
