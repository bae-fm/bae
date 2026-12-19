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
    let draft: PersonEditDraft
    @State
    private var typed: String

    /// `typed` is what the field that adds a name holds at first.
    init(names: [BridgeOtherName], draft: PersonEditDraft, typed: String = "") {
        self.names = names
        self.draft = draft
        _typed = State(initialValue: typed)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            ForEach(names, id: \.key) { name in
                if !draft.removed.contains(name.key) {
                    row(
                        text: Binding(
                            get: { draft.renamed[name.key] ?? name.name },
                            set: { draft.rename(name.key, to: $0) }
                        ),
                        remove: { draft.remove(name.key) }
                    )
                }
            }
            ForEach(draft.added) { added in
                row(
                    text: Binding(
                        get: {
                            draft.added.first { $0.id == added.id }?.text
                                ?? added.text
                        },
                        set: { draft.renameAdded(added.id, to: $0) }
                    ),
                    remove: { draft.removeAdded(added.id) }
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
        draft.add(trimmed)
        typed = ""
    }
}
