import BaeKit
import SwiftUI

/// A person's other names in the editor: each name the person's credits
/// print as a field with Remove after it, then a field that adds a name with
/// + Add, off until the field holds one. Renaming or removing a name changes
/// every credit that prints it. The changes go into `draft`, which Save
/// writes.
struct MacOtherNames: View {
    let names: [BridgeCreditName]
    @Binding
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
            ForEach(Array(draft.added.enumerated()), id: \.offset) { index, _ in
                row(
                    text: Binding(
                        get: { draft.added[index] },
                        set: { draft.added[index] = $0 }
                    ),
                    remove: { draft.added.remove(at: index) }
                )
            }
            HStack(spacing: ThemeSpace.related) {
                BoxedField(placeholder: "Another name", text: $typed)
                MacButton("+ Add", kind: .fieldAction, action: add)
                    .disabled(trimmed.isEmpty)
            }
        }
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
            MacButton("Remove", kind: .fieldAction, action: remove)
                .destructive()
        }
    }

    private func add() {
        draft.added.append(trimmed)
        typed = ""
    }
}
