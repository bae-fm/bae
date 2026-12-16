import BaeKit
import BaeKitServices
import BaeKitViews
import FormFields
import SwiftUI

/// A person's other names in the editor: each name the person's credits
/// print as a field with Remove after it, then a field that adds a name with
/// + Add, off until the field holds one. Renaming or removing a name changes
/// every credit that prints it. The changes go into `draft`, which Save
/// writes.
struct MacOtherNames: View {
    @CountsBody(MacOtherNames.self)
    private var countsBody

    let names: [BridgeOtherName]
    @Bindable
    var draft: PersonEditDraft
    @State
    private var typed = ""

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            ForEach(names, id: \.key) { name in
                if !draft.removed.contains(name.key) {
                    row(
                        text: Binding(
                            get: { draft.renamed[name.key] ?? name.name },
                            set: { draft.renamed[name.key] = $0 }
                        ),
                        remove: { draft.removed.insert(name.key) }
                    )
                }
            }
            ForEach($draft.added) { $added in
                row(
                    text: $added.text,
                    remove: { draft.added.removeAll { $0.id == added.id } }
                )
            }
            HStack(spacing: ThemeSpace.related) {
                BoxedField(placeholder: "Another name", text: $typed)
                MacButton("+ Add", action: add)
                    .disabled(trimmed.isEmpty)
            }
        }
        .countsLayout(countsBody)
    }

    private var trimmed: String {
        typed.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private func row(
        text: Binding<String>,
        remove: @escaping () -> Void
    ) -> some View {
        HStack(spacing: ThemeSpace.related) {
            BoxedField(text: text)
                // The board's hidden label names each name's field.
                .accessibilityLabel(Text("Other name"))
            MacButton("Remove", action: remove)
        }
    }

    private func add() {
        draft.added.append(AddedName(text: trimmed))
        typed = ""
    }
}
