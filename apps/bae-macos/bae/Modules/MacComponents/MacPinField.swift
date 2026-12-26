import AppKit
import BaeKit
import BaeKitViews
import FormFields
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("MacPinField")

/// A PIN the person reads off a receiver's screen and types: one box per
/// digit, each showing its digit as it is typed. While the field has focus,
/// the box where the next digit goes is ringed in the accent. The field takes
/// digits only, keeps leading zeros and stops at `digits`. With an `error`,
/// every box is red and the error is the line under them. Disabled, the field
/// dims and takes nothing. A field that `focusesWhenOn` takes the keyboard as
/// it appears and again each time it turns back on, with its digits selected,
/// so typing replaces them.
public struct MacPinField: View {
    @CountsBody(MacPinField.self)
    private var countsBody

    /// How many digits the PIN has, as core states it.
    let digits: Int
    /// The digits typed so far.
    @Binding
    var value: String
    /// What is wrong with the PIN, under the boxes.
    var error: String?
    /// Take the keyboard whenever the field is on.
    var focusesWhenOn = false

    @Environment(\.isEnabled)
    private var isEnabled
    @Environment(BugReports.self)
    private var bugReports
    /// Whether the field's editor has the keyboard.
    @State
    private var focused = false
    @State
    private var focus = FieldFocus()

    public init(
        digits: Int,
        value: Binding<String>,
        error: String? = nil,
        focusesWhenOn: Bool = false
    ) {
        self.digits = digits
        _value = value
        self.error = error
        self.focusesWhenOn = focusesWhenOn
    }

    /// A box's size, as the design draws it.
    private static let cellSize = CGSize(width: 40, height: 48)

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            PinBoxes(digits: digits, value: value) { digit, isNext in
                cell(digit, isNext: isNext)
            }
            // The line of boxes spans the column, as the board's field does,
            // so a click right of the last box also gives it the keyboard.
            .frame(maxWidth: .infinity, alignment: .leading)
            .overlay {
                PinEditor(
                    text: $value,
                    focused: $focused,
                    digits: digits,
                    focus: focus,
                    bugReporter: bugReports
                )
                .takesKeyboardWhenOn(focusesWhenOn ? focus : nil)
                .onTurnedOff { focused = false }
            }
            if let error {
                MacErrorLine(error)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .opacity(isEnabled ? 1 : ThemeOpacity.off)
        .countsLayout(countsBody)
    }

    /// One digit's box. The box for the next digit is ringed while the field
    /// has focus and the PIN is not marked wrong.
    private func cell(_ digit: String, isNext: Bool) -> some View {
        Text(verbatim: digit)
            .themeText(.figure)
            .monospacedDigit()
            .foregroundStyle(Theme.textPrimary)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .modifier(
                FieldChrome(
                    focused: focused && error == nil && isNext,
                    style: .boxed,
                    invalid: error != nil
                )
            )
            .frame(width: Self.cellSize.width, height: Self.cellSize.height)
    }
}

/// The text field a PIN is typed into: as large as the line of boxes, which
/// spans the column, it lies over and not drawn, so a click on any box gives it the keyboard and the
/// boxes show what it holds. It drops anything but digits and stops at `digits`.
private struct PinEditor: NSViewRepresentable {
    @Binding
    var text: String
    @Binding
    var focused: Bool
    let digits: Int
    let focus: FieldFocus
    let bugReporter: BugReports
    /// Shows the person the bug of a rewrite that lost their edit.
    @Environment(UiStore.self)
    private var uiStore: UiStore?

    func makeCoordinator() -> Coordinator {
        Coordinator(self)
    }

    func makeNSView(context: Context) -> EditingTextField {
        let coordinator = context.coordinator
        let field = EditingTextField()
        field.onEditingChange = { [coordinator] editing in
            if coordinator.parent.focused != editing {
                coordinator.parent.focused = editing
            }
        }
        let bugs = EditBugs(
            reportingTo: bugReporter,
            onBug: { [coordinator] in
                coordinator.parent.uiStore?.showError($0)
            }
        )
        // For its setter of a screen reader's value.
        field.useEditedCell(
            EditedTextFieldCell(
                accent: context.environment.accentChoice,
                bugs: bugs
            )
        )
        field.alphaValue = 0
        field.isBordered = false
        field.isBezeled = false
        field.drawsBackground = false
        field.focusRingType = .none
        field.cell?.isScrollable = true
        field.cell?.wraps = false
        field.setAccessibilityLabel(String(localized: "PIN"))
        field.delegate = coordinator
        field.rewrite = TextRewrite(
            takingDigits: digits,
            bugs: bugs
        )
        field.stringValue = text
        field.isEnabled = context.environment.isEnabled
        field.focus = focus
        return field
    }

    func updateNSView(_ field: EditingTextField, context: Context) {
        context.coordinator.parent = self
        if field.stringValue != text {
            field.stringValue = text
        }
        field.isEnabled = context.environment.isEnabled
    }

    /// Exactly the size of the line of boxes, which spans the column.
    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView: EditingTextField,
        context: Context
    ) -> CGSize? {
        proposal.replacingUnspecifiedDimensions(by: .zero)
    }

    @MainActor
    final class Coordinator: NSObject, NSTextFieldDelegate {
        var parent: PinEditor

        init(_ parent: PinEditor) {
            self.parent = parent
        }

        func controlTextDidChange(_ notification: Notification) {
            // Only the field this coordinator is the delegate of sends it.
            // Anything else is a bug that leaves the field as it was.
            guard let field = notification.object as? NSTextField else {
                let bug = logger.reportBug(
                    operation: "edit a PIN",
                    detail: AppBug(
                        "a PIN edit came from another object",
                        localDetail: String(describing: notification.object)
                    ),
                    to: parent.bugReporter
                )
                parent.uiStore?.showError(bug)
                return
            }
            parent.text = field.stringValue
        }
    }
}
