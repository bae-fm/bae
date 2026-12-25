import BaeKit
import Foundation
import Testing

@testable import MacComponents

/// The three moments a typed value is sent, and the one rule that keeps a
/// field from fighting the value underneath it.
///
/// The field itself is a SwiftUI view, so what is exercised here is the
/// decision it makes: `commit` sends unless what it holds is already what is
/// stored. The debounce interval is stated once, next to the field.
@Suite("Committed text field")
struct CommittedTextFieldTests {
    @MainActor
    @Test("the pause that counts as done typing is stated once")
    func commitDelayIsStated() {
        #expect(CommittedTextField.commitDelay == .milliseconds(400))
    }

    @MainActor
    @Test("a field that never changed sends nothing when it is left")
    func anUntouchedFieldSendsNothing() async {
        var sent: [String] = []
        let field = CommittedTextField(
            placeholder: "Album title",
            value: "Album Title",
            onCommit: {
                sent.append($0)
                return .stored
            },
        )

        // Leaving the field with what it was handed is not an edit.
        #expect(await field.commit("Album Title")?.latest.value == nil)
        #expect(sent.isEmpty)

        #expect(
            await field.commit("Album Title Two")?.latest.value == .stored
        )
        #expect(sent == ["Album Title Two"])
    }

    @MainActor
    @Test("clearing a field is an edit, not an absence")
    func clearingAFieldIsAnEdit() async {
        var sent: [String] = []
        let field = CommittedTextField(
            placeholder: "Catalog number",
            value: "CAT-1",
            onCommit: {
                sent.append($0)
                return .stored
            },
        )

        #expect(await field.commit("")?.latest.value == .stored)
        #expect(sent == [""])
    }
}
