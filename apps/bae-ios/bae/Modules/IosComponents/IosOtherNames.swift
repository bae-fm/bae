import BaeKit
import BaeKitViews
import SwiftUI

/// The names a person's credits print other than their own, in the editor:
/// each name in a field with Remove after it, then the field that adds a
/// name with Add, off until the field holds one. Renaming a name or removing
/// it changes every credit that prints it.
public struct IosOtherNames: View {
    @CountsBody(IosOtherNames.self)
    private var countsBody

    /// One name the editor lists: a stored name or one added here.
    public struct Name: Identifiable {
        public let id: String
        let text: Binding<String>
        let remove: () -> Void

        public init(
            id: String,
            text: Binding<String>,
            remove: @escaping () -> Void
        ) {
            self.id = id
            self.text = text
            self.remove = remove
        }
    }

    let names: [Name]
    @Binding
    var typed: String
    let add: () -> Void

    public init(
        names: [Name],
        typed: Binding<String>,
        add: @escaping () -> Void
    ) {
        self.names = names
        _typed = typed
        self.add = add
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            ForEach(names) { name in
                row(
                    IosTextField(
                        text: name.text,
                        placeholder: Text(verbatim: ""),
                        title: Text("Other name")
                    ),
                    Text("Remove"),
                    action: name.remove
                )
            }
            row(
                IosTextField(
                    text: $typed,
                    placeholder: Text(verbatim: ""),
                    title: Text("Another name")
                ),
                Text("+ Add"),
                off: typed.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty,
                action: add
            )
        }
        .countsLayout(countsBody)
    }

    private func row(
        _ field: IosTextField,
        _ button: Text,
        off: Bool = false,
        action: @escaping () -> Void
    ) -> some View {
        HStack(spacing: ThemeSpace.related) {
            field
            IosButton(button, kind: .tinted, off: off, action: action)
        }
    }
}
