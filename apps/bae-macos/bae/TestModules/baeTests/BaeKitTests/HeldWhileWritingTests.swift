import Testing

@testable import BaeKit

@Suite("HeldWhileWriting")
struct HeldWhileWritingTests {
    @Test("a started write holds its value until it ends")
    func startThenEnd() {
        var held: HeldWhileWriting<String>?
        HeldWhileWriting.start(&held, holding: "a")
        #expect(held?.value == "a")

        HeldWhileWriting.end(&held)
        #expect(held == nil)
    }

    @Test("an earlier write's end leaves the later write's value held")
    func overlappingWrites() {
        var held: HeldWhileWriting<String>?
        HeldWhileWriting.start(&held, holding: "a")
        HeldWhileWriting.start(&held, holding: "b")
        #expect(held?.value == "b")

        HeldWhileWriting.end(&held)
        #expect(held?.value == "b")

        HeldWhileWriting.end(&held)
        #expect(held == nil)
    }

    @Test("a retried write counts itself, so it ends no later write's count")
    func retriedWrite() {
        var held: HeldWhileWriting<String>?
        HeldWhileWriting.show(&held, "a")
        // The first run of the work fails and ends.
        HeldWhileWriting.start(&held, holding: "a")
        HeldWhileWriting.end(&held)
        #expect(held == nil)

        // A later tap's write is running when the retry runs the work again.
        HeldWhileWriting.show(&held, "b")
        HeldWhileWriting.start(&held, holding: "b")
        HeldWhileWriting.start(&held, holding: "a")
        HeldWhileWriting.end(&held)
        #expect(held?.value == "a")
        HeldWhileWriting.end(&held)
        #expect(held == nil)
    }

    @Test("show draws a value at once and keeps the count")
    func showKeepsCount() {
        var held: HeldWhileWriting<String>?
        HeldWhileWriting.show(&held, "a")
        #expect(held?.value == "a")

        HeldWhileWriting.start(&held, holding: "a")
        HeldWhileWriting.start(&held, holding: "a")
        HeldWhileWriting.show(&held, "b")
        #expect(held?.value == "b")

        // Two writes still run, so the first end releases nothing.
        HeldWhileWriting.end(&held)
        #expect(held?.value == "b")
        HeldWhileWriting.end(&held)
        #expect(held == nil)
    }
}
