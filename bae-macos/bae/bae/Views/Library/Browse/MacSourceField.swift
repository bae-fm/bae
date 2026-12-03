import BaeKit
import SwiftUI

/// One field of a person's editor: its label, its value as text the person
/// can't type into, and a pop-up beside it that names the source the value
/// came from. Opening the pop-up asks every linked source for its value as it
/// is now (`menu`); picking a source fills the field with its value.
struct MacSourceField: View {
    let label: LocalizedStringKey
    let value: String
    /// The name of the source the value came from, when it is known.
    var source: String?
    /// What the open pop-up lists; `nil` while core has not answered. The
    /// field calls it only while the pop-up is open, so a view that draws the
    /// field does not read what the menu changes.
    var menu: () -> BridgeFieldMenu? = { nil }
    /// The line that names the sources core could not reach.
    let offline: (String) -> String
    /// The source the value came from, checked in the menu.
    var checked: BridgePersonSource?
    /// What a source with nothing for the field says in the menu.
    var none: LocalizedStringKey
    @Binding
    var isOpen: Bool
    let onPick: (BridgeMenuRow, BridgeFieldValue) -> Void

    var body: some View {
        FieldColumn {
            MacTextField(label) {
                HStack(alignment: .top, spacing: ThemeSpace.related) {
                    Text(verbatim: value)
                        .themeText(.body)
                        .lineLimit(3)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .modifier(
                            FieldChrome(
                                focused: false,
                                style: .boxed,
                                invalid: false
                            )
                        )
                        .textSelection(.enabled)
                    popUp
                }
            }
        }
        // The menu opens over the fields below it.
        .overlay(alignment: .bottomTrailing) {
            if isOpen {
                SourceMenuView(
                    menu: menu(),
                    offline: offline,
                    checked: checked,
                    none: none
                ) { row, value in
                    onPick(row, value)
                    isOpen = false
                }
                .background(
                    Theme.surfaceElevated,
                    in: RoundedRectangle(cornerRadius: ThemeRadius.field)
                )
                .alignmentGuide(.bottom) { $0[.top] - ThemeSpace.inline }
            }
        }
        .zIndex(isOpen ? 1 : 0)
    }

    private var popUp: some View {
        MacButton(kind: .fieldAction) {
            isOpen = !isOpen
        } label: {
            HStack(spacing: ThemeSpace.inline) {
                if let source {
                    Text(verbatim: source)
                }
                else {
                    Text("Source")
                }
                Image(systemName: "chevron.up.chevron.down")
                    .themeIcon(.small)
            }
            .frame(width: 120)
        }
    }
}
