import BaeKit
import BaeKitServices
import BaeKitViews
import FormFields
import SwiftUI

/// The field for a restore code or an invite, typed or pasted: several lines
/// tall and monospaced, showing the code in groups of four with a space
/// between, as Settings shows a restore code.
struct CodeField: View {
    @CountsBody(CodeField.self)
    private var countsBody

    @Bindable
    var form: BootstrapCodeForm
    @State
    private var draft: String

    init(form: BootstrapCodeForm) {
        self.form = form
        _draft = State(initialValue: form.codeInput)
    }

    var body: some View {
        BoxedField(
            placeholder: "Restore code or invite",
            text: $draft,
            font: .mono,
            multiline: true,
            focusesOnAppear: true
        )
        .onChange(of: draft) { _, text in
            guard text != form.codeInput else { return }
            form.edit(code: text)
            draft = form.codeInput
        }
        .onChange(of: form.codeInput) { _, text in draft = text }
        .countsLayout(countsBody)
    }
}
