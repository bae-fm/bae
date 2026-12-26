import Testing

@testable import MacComponents

/// What the field states about itself: the pause that ends the typing.
@Suite("Committed text field")
struct CommittedTextFieldTests {
    @MainActor
    @Test("the pause that counts as done typing is stated once")
    func commitDelayIsStated() {
        #expect(CommittedTextField.commitDelay == .milliseconds(400))
    }
}
