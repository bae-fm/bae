import MacServices
import Testing

@testable import MacComponents

/// What a committed field's text does with each order of its events.
@Suite("Committed text")
struct CommittedTextTests {
    @Test
    func eachValueShowsWithNoEditOpen() {
        var text = text(over: "old")
        #expect(text.shown == "old")
        text.take("new")
        #expect(text.shown == "new")
        text.take("old")
        #expect(text.shown == "old")
    }

    @Test
    func aValueThatArrivesDuringAnEditShowsOnceItIsLeft() {
        var text = text(over: "old")
        text.edit()
        text.take("new")
        #expect(text.shown == "old")
        #expect(text.leave()?.text == nil)
        #expect(text.shown == "new")
    }

    /// Another write set the value back before the read of the typed text, so
    /// no new value reaches the field.
    @Test
    func aStoredTextSetBackBeforeItsReadShowsTheStoredValue() throws {
        var text = text(over: "old")
        text.type("typed")
        let writeSent = text.leave()
        let write = try #require(writeSent)
        text.answered(write.id, .stored)
        #expect(text.shown == "old")
    }

    /// The read of the typed text arrives before core's answer.
    @Test
    func theEarlierTextIsSentAfterAStoredOne() throws {
        var text = text(over: "old")
        text.type("typed")
        let writeSent = text.leave()
        let write = try #require(writeSent)
        text.take("typed")
        text.answered(write.id, .stored)
        #expect(text.shown == "typed")
        text.type("old")
        #expect(text.leave()?.text == "old")
    }

    @Test(arguments: [false, true])
    func textTypedOverASentOneIsSentOnceItIsLeft(readCame: Bool) throws {
        var text = text(over: "old")
        text.type("typed")
        let firstSent = text.send()
        let first = try #require(firstSent)
        text.type("typed again")
        if readCame { text.take("typed") }
        text.answered(first.id, .stored)
        #expect(text.shown == "typed again")
        #expect(text.leave()?.text == "typed again")
    }

    @Test
    func theNewestValueShowsAfterALateAnswer() throws {
        var text = text(over: "old")
        text.type("typed")
        let writeSent = text.leave()
        let write = try #require(writeSent)
        text.take("first")
        text.edit()
        text.take("second")
        #expect(text.leave()?.text == nil)
        text.answered(write.id, .stored)
        #expect(text.shown == "second")
        text.edit()
        #expect(text.leave()?.text == nil)
    }

    @Test
    func aValueThatArrivesDuringAWriteShowsOnceTheTextIsStored() throws {
        var text = text(over: "old")
        text.type("typed")
        let writeSent = text.leave()
        let write = try #require(writeSent)
        text.take("new")
        #expect(text.shown == "typed")
        text.answered(write.id, .stored)
        #expect(text.shown == "new")
    }

    enum SendAgain: CaseIterable {
        case request, editAndLeave
    }

    @Test(arguments: SendAgain.allCases)
    func aRefusedTextStaysOverANewValueUntilItIsSentAgain(
        by way: SendAgain
    ) throws {
        var text = text(over: "old")
        text.type("typed")
        let firstSent = text.leave()
        let first = try #require(firstSent)
        text.answered(first.id, .notStored)
        text.take("new")
        #expect(text.shown == "typed")

        let again: CommittedText.Write?
        switch way {
        case .request:
            again = text.finish()
        case .editAndLeave:
            text.edit()
            again = text.leave()
        }
        #expect(again?.text == "typed")
        #expect(again?.id != first.id)
    }

    @Test
    func aRemovalSendsOnlyTextThatNoWriteHas() throws {
        var text = text(over: "old")
        text.type("typed")
        let writeSent = text.sendUnsent()
        let write = try #require(writeSent)
        #expect(text.sendUnsent()?.text == nil)
        text.answered(write.id, .notStored)
        #expect(text.sendUnsent()?.text == nil)
        text.type("typed again")
        #expect(text.sendUnsent()?.text == "typed again")
    }

    @Test
    func anAnswerToAReplacedWriteChangesNoText() throws {
        var text = text(over: "old")
        text.type("typed")
        let firstSent = text.send()
        let first = try #require(firstSent)
        text.type("typed again")
        #expect(text.send()?.text == "typed again")
        text.answered(first.id, .stored)
        #expect(text.waits)
        #expect(text.leave()?.text == nil)
        #expect(text.shown == "typed again")
    }

    /// Core stores the replaced write's text and refuses the text that the
    /// edit began with, typed back over it, so the store no longer has that
    /// text.
    @Test
    func aRefusedTextTypedBackOverAReplacedWriteIsSentAgain() throws {
        var text = text(over: "old")
        text.type("typed")
        let firstSent = text.send()
        let first = try #require(firstSent)
        text.type("old")
        let secondSent = text.send()
        let second = try #require(secondSent)
        text.take("typed")
        text.answered(first.id, .stored)
        text.answered(second.id, .notStored)
        #expect(text.finish()?.text == "old")
    }

    @Test
    func aRequestAndTheBlurAfterItGiveOneWrite() {
        var text = text(over: "old")
        text.type("typed")
        #expect(text.finish()?.text == "typed")
        #expect(text.leave()?.text == nil)
    }

    @Test
    func theTextTheEditBeganWithGivesNoWriteAfterANewValue() {
        var text = text(over: "old")
        text.edit()
        text.take("new")
        text.type("old")
        #expect(text.leave()?.text == nil)
        #expect(text.shown == "new")
    }

    @Test
    func theEarlierTextIsSentAfterTheArrivedValue() {
        var text = text(over: "old")
        text.edit()
        text.take("new")
        text.type("new")
        #expect(text.send()?.text == nil)
        text.type("old")
        #expect(text.send()?.text == "old")
    }

    @Test
    func zerosInFrontOfTheStoredNumberAreNotSent() {
        var text = text(over: "8080")
        text.type("08080", writing: "8080")
        #expect(text.shown == "08080")
        #expect(text.leave()?.text == nil)
        #expect(text.shown == "8080")
    }

    @Test
    func aSentNumberKeepsItsZerosDuringTheEdit() {
        var text = text(over: "8080")
        text.type("080", writing: "80")
        #expect(text.send()?.text == "80")
        #expect(text.shown == "080")
    }

    @Test(arguments: [false, true])
    func takingAValueDrawsAsTheFieldThatTookIt(typed: Bool) {
        var text = text(over: "old")
        if typed { text.type("typed") }
        let drawn = text.taking("new").shown
        text.take("new")
        #expect(text.shown == drawn)
    }

    /// The text of a field that shows `value`.
    private func text(over value: String) -> CommittedText {
        var text = CommittedText()
        text.take(value)
        return text
    }
}

extension CommittedText {
    /// Types a text that a write sends as it is.
    fileprivate mutating func type(_ typed: String) {
        type(typed, writing: typed)
    }
}
