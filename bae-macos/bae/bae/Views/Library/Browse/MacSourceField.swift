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
    /// What the open pop-up lists; `nil` while the sources have not answered.
    var menu: SourceMenu?
    /// The source the value came from, checked in the menu.
    var checked: BridgeFetchedSource?
    /// What a source with nothing for the field says in the menu.
    var none: LocalizedStringKey
    @Binding
    var isOpen: Bool
    let onPick: (BridgeFetchedSource) -> Void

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
                    menu: menu,
                    checked: checked,
                    none: none
                ) { source in
                    onPick(source)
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
            isOpen.toggle()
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
