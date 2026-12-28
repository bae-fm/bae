import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import ShotsHarness

/// Starting a cast: one start for the app, which outlives the picker or page
/// that began it.
@MainActor
@Suite("Cast start")
struct CastStartTests {
    private struct Refused: Error {}

    private func receiver(_ id: String) -> BridgeCastReceiver {
        BridgeCastReceiver(
            id: id,
            name: id,
            kind: .cast,
            model: nil,
            address: "192.168.1.40",
            takesVolume: true
        )
    }

    @Test("a cast connects with no place open, and its failure is reported")
    func failureIsReported() async {
        let (answers, answer) = AsyncStream.makeStream(of: Bool.self)
        let cast = Cast(castTo: { _, _ in
            for await accepted in answers {
                guard accepted else { throw Refused() }
                return
            }
        })
        let (reports, reported) = AsyncStream.makeStream(of: (any Error).self)
        let start = CastStart(
            cast: cast,
            counting: nil,
            report: { reported.yield($0) }
        )

        start.cast(to: receiver("kitchen"))
        #expect(start.connecting?.receiver.id == "kitchen")

        answer.yield(false)
        var errors = reports.makeAsyncIterator()
        let error = await errors.next()
        #expect(error is Refused)
        #expect(start.connecting == nil)
        #expect(start.started == nil)
    }

    @Test("a newer cast calls off the one still connecting")
    func newerCastCallsOffOlder() async throws {
        // Never answers: the kitchen's connect ends only when it is called off.
        let (silence, keepSilent) = AsyncStream.makeStream(of: Void.self)
        let (answers, answer) = AsyncStream.makeStream(of: Void.self)
        let (ends, ended) = AsyncStream.makeStream(of: String.self)
        let cast = Cast(castTo: { id, _ in
            if id == "kitchen" {
                for await _ in silence {}
                ended.yield(id)
                throw CancellationError()
            }
            for await _ in answers { return }
        })
        let start = CastStart(
            cast: cast,
            counting: nil,
            report: { Issue.record("a called-off cast reported \($0)") }
        )

        let kitchen = start.cast(to: receiver("kitchen"))
        let den = start.cast(to: receiver("den"))

        var endings = ends.makeAsyncIterator()
        #expect(await endings.next() == "kitchen")
        #expect(start.connecting?.receiver.id == "den")

        answer.yield(())
        try await Wait.until { start.connecting == nil }
        #expect(start.started == den)
        #expect(start.started != kitchen)
        keepSilent.finish()
    }

    @Test(
        "a receiver that holds the cast for its owner is marked until it answers"
    )
    func receiverHoldingCastForOwner() async throws {
        let (answers, answer) = AsyncStream.makeStream(of: Void.self)
        let cast = Cast(castTo: { _, prompt in
            await prompt.ownerDeciding(deciding: true)
            for await _ in answers { break }
            await prompt.ownerDeciding(deciding: false)
            for await _ in answers { return }
        })
        let start = CastStart(
            cast: cast,
            counting: nil,
            report: { Issue.record("the cast reported \($0)") }
        )

        start.cast(to: receiver("kitchen"))
        try await Wait.until { start.connecting?.ownerDeciding == true }
        #expect(start.connecting?.receiver.id == "kitchen")

        answer.yield(())
        try await Wait.until { start.connecting?.ownerDeciding == false }
        answer.yield(())
        try await Wait.until { start.connecting == nil }
    }

    @Test("a cast that connects closes only the place that asked for it")
    func onlyTheAskerSeesItStart() async throws {
        let (answers, answer) = AsyncStream.makeStream(of: Void.self)
        let cast = Cast(castTo: { _, _ in
            for await _ in answers { return }
        })
        let start = CastStart(cast: cast, counting: nil, report: { _ in })

        // A picker asks, is closed, and a second opens before the connect
        // finishes: the second asked nothing.
        let firstPickerAsked: CastStart.Attempt? = start.cast(
            to: receiver("kitchen")
        )
        let secondPickerAsked: CastStart.Attempt? = nil
        #expect(!start.didStart(firstPickerAsked))

        answer.yield(())
        try await Wait.until { start.connecting == nil }

        #expect(start.didStart(firstPickerAsked))
        #expect(!start.didStart(secondPickerAsked))
    }

    @Test("a later cast ends the earlier start")
    func aLaterCastEndsTheEarlierStart() async throws {
        let (answers, answer) = AsyncStream.makeStream(of: Void.self)
        let cast = Cast(castTo: { _, _ in
            for await _ in answers { return }
        })
        let start = CastStart(
            cast: cast,
            counting: nil,
            report: { Issue.record("the cast reported \($0)") }
        )

        let desk = start.cast(to: receiver("desk"))
        answer.yield(())
        try await Wait.until { start.connecting == nil }
        #expect(start.didStart(desk))

        let kitchen = start.cast(to: receiver("kitchen"))
        #expect(start.connecting?.receiver.id == "kitchen")
        #expect(start.started == nil)
        #expect(!start.didStart(desk))
        #expect(!start.didStart(kitchen))

        answer.yield(())
        try await Wait.until { start.connecting == nil }
        #expect(start.didStart(kitchen))
        #expect(!start.didStart(desk))
    }
}

/// The code an AirPlay receiver asks for, the refusal of one, and what counts
/// while a cast waits.
extension CastStartTests {
    private func pinRequest(
        _ lastTry: BridgeAirPlayCodeRefused? = nil
    ) -> BridgeAirPlayCodeRequest {
        BridgeAirPlayCodeRequest(
            code: .pin,
            why: .firstPairing,
            lastTry: lastTry
        )
    }

    @Test("a receiver's ask opens the sheet, and Pair hands back the code")
    func askOpensTheSheetAndPairAnswers() async throws {
        let (codes, entered) = AsyncStream.makeStream(
            of: BridgeAirPlayCodeAnswer.self
        )
        let (answers, answer) = AsyncStream.makeStream(of: Void.self)
        let request = pinRequest()
        let wrong = pinRequest(.wrongCode)
        let cast = Cast(castTo: { _, prompt in
            entered.yield(await prompt.code(request: request))
            entered.yield(await prompt.code(request: wrong))
            for await _ in answers { return }
        })
        let start = CastStart(
            cast: cast,
            counting: nil,
            report: { Issue.record("the cast reported \($0)") }
        )

        start.cast(to: receiver("kitchen"))
        try await Wait.until { start.codeSheet != nil }
        #expect(start.codeSheet?.request == request)
        #expect(start.codeSheet?.pairing == false)

        start.pair(code: "0482")
        #expect(start.codeSheet?.pairing == true)
        var typed = codes.makeAsyncIterator()
        #expect(await typed.next() == .entered(code: "0482"))

        try await Wait.until { start.codeSheet?.request == wrong }
        #expect(start.codeSheet?.pairing == false)
        start.pair(code: "1234")
        #expect(await typed.next() == .entered(code: "1234"))

        answer.yield(())
        try await Wait.until { start.connecting == nil }
        #expect(start.codeSheet == nil)
    }

    @Test("Cancel closes the sheet and calls the cast off")
    func cancelCallsTheCastOff() async throws {
        let (ends, ended) = AsyncStream.makeStream(
            of: BridgeAirPlayCodeAnswer.self
        )
        let request = pinRequest()
        let cast = Cast(castTo: { _, prompt in
            ended.yield(await prompt.code(request: request))
            throw CancellationError()
        })
        let start = CastStart(
            cast: cast,
            counting: nil,
            report: { Issue.record("a cancelled cast reported \($0)") }
        )

        start.cast(to: receiver("kitchen"))
        try await Wait.until { start.codeSheet != nil }
        start.cancelCode()

        #expect(start.codeSheet == nil)
        #expect(start.connecting == nil)
        var endings = ends.makeAsyncIterator()
        #expect(await endings.next() == .cancelled)
        #expect(start.started == nil)
    }

    @Test("a receiver's refusal shows titled with the receiver, not reported")
    func refusalNamesTheReceiver() async throws {
        let cast = Cast(castTo: { _, _ in
            throw BridgeError.Diagnostic(
                category: .airPlayLockedOut(receiver: "Kitchen"),
                detail: "pair-setup M2: MaxTries"
            )
        })
        let start = CastStart(
            cast: cast,
            counting: nil,
            report: { Issue.record("a refusal was reported as \($0)") }
        )

        start.cast(to: receiver("kitchen"))
        try await Wait.until { start.connecting == nil }

        #expect(start.refusal?.receiver == "Kitchen")
        start.dismissRefusal()
        #expect(start.refusal == nil)
    }

    @Test("a cast counts except while its sheet waits for the person")
    func doesNotCountWhileTheSheetWaits() async throws {
        let line = OwedAnswers()
        let request = pinRequest()
        let wrong = pinRequest(.wrongCode)
        let cast = Cast(castTo: { _, prompt in
            _ = await prompt.code(request: request)
            _ = await prompt.code(request: wrong)
            throw CancellationError()
        })
        let start = CastStart(
            cast: cast,
            counting: line.unanswered,
            report: { Issue.record("a cancelled cast reported \($0)") }
        )

        start.cast(to: receiver("kitchen"))
        try await Wait.until { start.codeSheet != nil }
        #expect(line.unanswered.commandsRunning == 0)

        // Counted in the press's turn, before core takes the code.
        start.pair(code: "0482")
        #expect(line.unanswered.commandsRunning == 1)

        try await Wait.until { start.codeSheet?.request == wrong }
        #expect(line.unanswered.commandsRunning == 0)

        start.cancelCode()
        #expect(line.unanswered.commandsRunning == 1)
        try await Wait.until { line.unanswered.commandsRunning == 0 }
    }

    @Test("a cast counts from the press until its end shows")
    func countsFromThePress() async throws {
        let line = OwedAnswers()
        let start = CastStart(
            cast: Cast(castTo: { _, _ in }),
            counting: line.unanswered,
            report: { Issue.record("the cast reported \($0)") }
        )
        let attempt = start.cast(to: receiver("kitchen"))
        #expect(line.unanswered.commandsRunning == 1)

        try await Wait.until { line.unanswered.commandsRunning == 0 }
        #expect(start.didStart(attempt))
    }
}
