import BaeKit
import BaeKitServices
import BaeKitViews
import FormFields
import MacComponents
import SwiftUI

/// The step before a library is made: it asks the creator's name, which
/// becomes their profile, then creates the library and goes on with the
/// steps the create runs. Cancel returns to the first screen, and is off while
/// the create runs, which core runs to its end.
struct MacWelcomeCreate: View {
    @CountsBody(MacWelcomeCreate.self)
    private var countsBody

    @State
    private var form: CreateLibraryForm
    let onCancel: () -> Void

    /// The step keeps the first form it is handed for as long as it shows.
    init(form: CreateLibraryForm, onCancel: @escaping () -> Void) {
        _form = State(initialValue: form)
        self.onCancel = onCancel
    }

    var body: some View {
        MacStep(String(localized: "Start a new library")) {
            VStack(spacing: ThemeSpace.section) {
                FieldColumn {
                    MacTextField("Your name", off: form.isRunning) {
                        BoxedField(
                            placeholder:
                                "Appears on your profile, ratings and playlists",
                            text: $form.name,
                            focusesWhenOn: true
                        )
                        .onFieldSubmit { form.create() }
                    }
                }
                .frame(width: 400)
                if let steps = form.steps {
                    MacProgressContainer(steps: steps.steps) { EmptyView() }
                        .frame(maxWidth: StepProgressLayout.width)
                }
                if let error = form.error {
                    MacNotice(error: error)
                        .frame(maxWidth: WelcomeLayout.columnWidth)
                }
                MacStepActions {
                    MacButton("Cancel", kind: .borderless) { onCancel() }
                        .neutral()
                        .keyboardShortcut(.cancelAction)
                        .disabled(form.isRunning)
                    MacButton("Create", kind: .primary) { form.create() }
                        .keyboardShortcut(.defaultAction)
                        .disabled(!form.canCreate)
                }
            }
        }
        // With its Cancel off, the Add library sheet would close on Escape.
        .interactiveDismissDisabled(form.isRunning)
        .onDisappear { form.cancel() }
        .countsLayout(countsBody)
    }
}
