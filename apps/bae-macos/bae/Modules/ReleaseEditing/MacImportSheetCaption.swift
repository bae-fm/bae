import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// A CUE sheet's caption, the design system's MacImportSheetCaption: the
/// side or disc the sheet is on, CUE, the sheet's name as a button that
/// opens it in the viewer, then the audio its FILE lines are bound to. Each
/// surface gives the sheet and runs its commands.
struct MacImportSheetCaption: View {
    @CountsBody(MacImportSheetCaption.self)
    private var countsBody

    let sheet: BridgeSheetGroup
    let actions: SheetCaptionActions

    @Environment(\.layoutDirection)
    private var layoutDirection
    @Environment(BugReports.self)
    private var bugReports
    @State
    private var hoveringName = false
    @State
    private var hoveringBound = false
    @State
    private var menu = SheetLinesMenu()

    var body: some View {
        HStack(spacing: ThemeSpace.related) {
            SheetPlaceMenu(
                choices: sheet.sideChoices,
                assigned: sheet.assigned,
                onAssign: { actions.place(sheet.sheetId, $0) }
            )
            // A format name, so it is not translated.
            Text(verbatim: "CUE")
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
                .fixedSize()
            nameButton
            // The arrow joins the sheet to its audio for the eye; what
            // follows it says what it is.
            Text(verbatim: "→")
                .themeText(.body)
                .foregroundStyle(Theme.textTertiary)
                // The arrow points from the sheet to its audio, so it turns
                // round where the row reads right to left.
                .scaleEffect(x: layoutDirection == .rightToLeft ? -1 : 1)
                .fixedSize()
                .accessibilityHidden(true)
            audio
        }
        // The caption fills its width with no spacer, which the stack would
        // set a gap before and so take from the names' room.
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.vertical, ThemeSpace.related)
        // The board's rule is a border, so it takes its own height above the
        // caption's padding.
        .padding(.top, ThemeSpace.hairline)
        .overlay(alignment: .top) { MacDivider() }
        .countsLayout(countsBody)
    }

    /// The sheet's name opens it in the viewer. It has no layout priority, so
    /// a long name and a long audio name share a narrow caption's room.
    private var nameButton: some View {
        Button {
            actions.open(sheet.name, sheet.sheetId)
        } label: {
            Text(verbatim: sheet.name)
                .themeText(.mono)
                .foregroundStyle(.primary)
                .underline(hoveringName)
                .cutLine(.fileName)
        }
        .buttonStyle(.accentPlain)
        .onHover { hoveringName = $0 }
    }

    /// The audio the sheet's FILE lines are bound to, and the pop-up that
    /// binds the lines that have none.
    @ViewBuilder
    private var audio: some View {
        switch sheet.boundAudio {
        case .none:
            if case .none = sheet.unboundReferences {
                boundText
            }
        case .one, .several:
            boundMenu
        }
        switch sheet.unboundReferences {
        case .none:
            EmptyView()
        case .one, .several:
            ImportSheetUnboundMenu(sheet: sheet, actions: actions)
        }
    }

    private var boundText: some View {
        Text(sheet.bound.descriptionText)
            .themeText(.mono)
            .foregroundStyle(Theme.textSecondary)
            .cutLine(sheet.bound.lineCut)
            .help(sheet.bound.descriptionText)
    }

    /// The summary as a menu for changing a bound line's audio.
    private var boundMenu: some View {
        MacButton(
            kind: .plain,
            isOpen: menu.isOpen,
            menu: {
                menuLines.entries
            },
            opened: { menu.opened($0, of: menuLines) }
        ) {
            boundText
                .hoverPlate(hoveringBound)
        }
        .onHover { hoveringBound = $0 }
        .accessibilityLabel(String(localized: "Audio file"))
        .accessibilityValue(Text(verbatim: sheet.bound.descriptionText))
        // The help tag shows a cut name, which VoiceOver reads whole as
        // the value.
        .accessibilityHint(Text(verbatim: ""))
    }

    private var menuLines: MenuSheetLines {
        MenuSheetLines(
            sheetId: sheet.sheetId,
            lines: sheet.boundAudio,
            actions: actions,
            bugReports: bugReports,
            menu: menu
        )
    }
}
