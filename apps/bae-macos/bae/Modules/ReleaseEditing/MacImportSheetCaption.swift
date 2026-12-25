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
    @State
    private var hoveringName = false
    @State
    private var hoveringBound = false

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

    private func bind(
        _ reference: BridgeSheetReferenceOptions,
        to fileId: String?
    ) {
        actions.bind(sheet.sheetId, reference.fileReference, fileId)
    }

    private func items(
        _ reference: BridgeSheetReferenceOptions
    ) -> ImportSheetBindingItems {
        ImportSheetBindingItems(
            reference: reference,
            onBind: { bind(reference, to: $0) }
        )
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
        case .one(let reference):
            boundMenu { items(reference) }
        case .several(let references):
            boundMenu { submenus(references) }
        }
        switch sheet.unboundReferences {
        case .none:
            EmptyView()
        case .one(let reference):
            ImportSheetUnboundMenu { items(reference) }
        case .several(let references):
            ImportSheetUnboundMenu { submenus(references) }
        }
    }

    /// A submenu of its choices for each reference.
    @MacMenuBuilder
    private func submenus(
        _ references: [BridgeSheetReferenceOptions]
    ) -> [MacMenuEntry] {
        for reference in references {
            MacMenuSubmenu(verbatim: referenceTitle(reference)) {
                items(reference)
            }
        }
    }

    private var boundText: some View {
        Text(sheet.bound.descriptionText)
            .themeText(.mono)
            .foregroundStyle(Theme.textSecondary)
            .cutLine(sheet.bound.lineCut)
            .help(sheet.bound.descriptionText)
    }

    /// The summary as a menu for changing a bound reference's audio.
    private func boundMenu(
        @MacMenuBuilder _ items: @escaping () -> [MacMenuEntry]
    ) -> some View {
        MacButton(kind: .plain, menu: items) {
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

    /// A reference as its submenu names it: what the sheet asked for, and
    /// the audio it plays; a reference that plays none is named alone, as
    /// the unbound menu names it.
    private func referenceTitle(
        _ reference: BridgeSheetReferenceOptions
    ) -> String {
        guard let bound = reference.bound else {
            return reference.fileReference
        }
        return String(
            localized: "\(reference.fileReference) → \(bound.name)"
        )
    }
}
