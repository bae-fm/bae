import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Observation

/// The cast the person started last, while it connects. There is one for the
/// app, not one per place that lists receivers: the picker and the Casting
/// settings page show the same start, and closing the one that began it leaves
/// it connecting. A newer start calls off the one before it, and replaces
/// what the apps show of it, also once it has connected. A start that
/// connects shows as `started`; a place that began one closes itself when
/// `started` is the `Attempt` it was given, so a place opened later never
/// closes for a start it did not ask for.
///
/// An AirPlay 2 receiver that holds the cast while its owner decides whether
/// to accept bae marks `connecting` as `ownerDeciding`, which the places that
/// list the receiver say on its row.
///
/// An AirPlay receiver that wants a PIN or a password asks the person through
/// `codeSheet`, which the app shows over its main window while it is set: the
/// person's code goes back with `pair(code:)`, and `cancelCode()` calls the
/// cast off. A receiver that refuses the cast says why as `refusal`; any other
/// failed start says why through `report`, wherever the person is by then.
@MainActor
@Observable
public final class CastStart {
    /// Views observe the values computed from this, each on its own, and not
    /// this itself (`move(to:)`).
    @ObservationIgnored
    private var last = LastCast.idle
    private var attempts = 0
    private let cast: Cast
    /// Where each start counts.
    private let commandCount: UnansweredCount?
    private let report: @MainActor (any Error) -> Void
    private let task = CancellableTaskSlot()

    /// Starts go through `cast`. Why one failed goes to `report`, the app's
    /// place for errors, which shows nothing for an error core gives no line:
    /// a cast called off by stopping casting, turning it off, or another cast.
    /// Each start counts in `commandCount`.
    public init(
        cast: Cast,
        counting commandCount: UnansweredCount?,
        report: @escaping @MainActor (any Error) -> Void
    ) {
        self.cast = cast
        self.commandCount = commandCount
        self.report = report
    }

    /// One call to `cast(to:)`. `started` equals it once that start connects.
    public struct Attempt: Equatable, Sendable {
        fileprivate let number: Int
    }

    /// A cast while it connects: its receiver, and whether the receiver holds
    /// it while its owner decides whether to accept bae, which core says once
    /// the receiver has held bae's request for five seconds, and again once
    /// it answers.
    public struct Connecting: Equatable, Sendable {
        public let receiver: BridgeCastReceiver
        public fileprivate(set) var ownerDeciding: Bool

        public init(receiver: BridgeCastReceiver, ownerDeciding: Bool) {
            self.receiver = receiver
            self.ownerDeciding = ownerDeciding
        }
    }

    /// What the open sheet asks: the receiver, core's request, and whether
    /// the person's code is out, so the sheet shows Pairing… until core asks
    /// again or the cast ends. One cast's sheet keeps its identity across its
    /// requests, so it stays open between a wrong code and the next.
    public struct CodeSheet: Equatable, Identifiable {
        fileprivate let attempt: Attempt
        public let receiver: BridgeCastReceiver
        public let request: BridgeAirPlayCodeRequest
        public let pairing: Bool

        public var id: Int { attempt.number }
    }

    /// A receiver's refusal of a cast: the receiver's name, which the alert's
    /// title names, and core's line.
    public struct Refusal: Equatable, Identifiable {
        public let receiver: String
        public let error: DisplayError
        fileprivate let attempt: Attempt

        public var id: Int { attempt.number }
    }

    /// The cast connecting, while one is.
    public var connecting: Connecting? {
        access(keyPath: \.connecting)
        return last.casting?.connecting
    }

    /// The latest start, once it has reached playback on its receiver.
    public var started: Attempt? {
        access(keyPath: \.started)
        return last.started
    }

    /// Why the receiver of the last start refused it, until the person
    /// dismisses it or casts again.
    public var refusal: Refusal? {
        access(keyPath: \.refusal)
        return last.refusal
    }

    /// The sheet that asks for the code the receiver of the cast connecting
    /// wants, while it is open.
    public var codeSheet: CodeSheet? {
        access(keyPath: \.codeSheet)
        return last.codeSheet
    }

    /// Whether `attempt`, what a place was given when it asked, is the start
    /// that connected. A place that asked nothing, or asked an earlier start
    /// that a later one replaced, gets false.
    public func didStart(_ attempt: Attempt?) -> Bool {
        attempt != nil && attempt == started
    }

    /// Switch playback to `receiver`, calling off the start an earlier call
    /// began. Returns the attempt `started` becomes once playback is on the
    /// receiver.
    @discardableResult
    public func cast(to receiver: BridgeCastReceiver) -> Attempt {
        task.cancel()
        attempts += 1
        let attempt = Attempt(number: attempts)
        move(
            to: .connecting(
                Casting(
                    id: attempt,
                    connecting: Connecting(
                        receiver: receiver,
                        ownerDeciding: false
                    )
                )
            )
        )
        let cast = cast
        // Core holds the prompt for the whole cast, so the prompt holds only
        // the end of the channel this start reads its requests from.
        let (asks, asker) = AsyncStream.makeStream(of: CodeAsk.self)
        let prompt = CastCodePrompt(asks: asker)
        task.replace(counting: commandCount) { [self] in
            // Made inside the cast's command, so that the command `take`
            // shows a request in is the one that waits for the person.
            let showing = Task {
                for await ask in asks {
                    take(ask, of: attempt)
                }
            }
            let outcome: Result<Void, any Error>
            do {
                try await cast.castTo(receiver.id, prompt)
                outcome = .success(())
            }
            catch {
                outcome = .failure(error)
            }
            // Every request the cast sent is shown before its sheet closes.
            asker.finish()
            await showing.value
            end(attempt, outcome)
        }
        return attempt
    }

    /// Hand core the code the person entered in the open sheet. The sheet
    /// shows Pairing… until core asks again or the cast ends.
    public func pair(code entered: String) {
        guard var casting = last.casting, let answer = casting.code?.answer
        else { return }
        casting.code?.answer = nil
        move(to: .connecting(casting))
        answer.resume(returning: .entered(code: entered))
    }

    /// The person cancelled the open sheet: close it and call off the cast
    /// it asks for, which casts nothing.
    public func cancelCode() {
        guard last.casting?.code != nil else { return }
        task.cancel()
        move(to: .idle)
    }

    /// The person dismissed the refusal.
    public func dismissRefusal() {
        guard last.refusal != nil else { return }
        move(to: .idle)
    }

    /// Replace the last cast's state with `next`, and redraw the views that
    /// read a value this changes. Leaving a cast cancels a request of its
    /// sheet still open.
    private func move(to next: LastCast) {
        if var left = last.casting, left.id != next.casting?.id {
            left.closeCodeSheet()
        }
        let connecting = last.casting?.connecting != next.casting?.connecting
        mutating(\.connecting, if: connecting) {
            mutating(\.started, if: last.started != next.started) {
                mutating(\.refusal, if: last.refusal != next.refusal) {
                    mutating(\.codeSheet, if: last.codeSheet != next.codeSheet)
                    {
                        last = next
                    }
                }
            }
        }
    }

    /// Run `change`, as a change of the value at `keyPath` if `changes`.
    private func mutating<Value>(
        _ keyPath: KeyPath<CastStart, Value>,
        if changes: Bool,
        _ change: () -> Void
    ) {
        if changes {
            withMutation(keyPath: keyPath, change)
        }
        else {
            change()
        }
    }

    /// Show what the prompt of the cast `attempt` sent.
    private func take(_ ask: CodeAsk, of attempt: Attempt) {
        guard var casting = last.casting, casting.id == attempt else {
            // A cast that was called off asks and tells nothing more.
            if case .ask(_, let answer) = ask {
                answer.resume(returning: .cancelled)
            }
            return
        }
        switch ask {
        case .ask(let request, let answer):
            casting.closeCodeSheet()
            casting.code = Code(
                request: request,
                answer: CommandContinuation(answer)
            )
        case .ownerDeciding(let deciding):
            casting.connecting.ownerDeciding = deciding
        case .withdrawn:
            casting.closeCodeSheet()
        }
        move(to: .connecting(casting))
    }

    /// Show how the cast `attempt` ended. One that a newer start or Cancel
    /// called off shows nothing.
    private func end(_ attempt: Attempt, _ outcome: Result<Void, any Error>) {
        guard last.casting?.id == attempt else { return }
        switch outcome {
        case .success:
            move(to: .started(attempt))
        case .failure(let error):
            if let refused = receiverRefusal(error, attempt: attempt) {
                move(to: .refused(refused))
            }
            else {
                move(to: .idle)
                report(error)
            }
        }
    }

    /// `error` as a receiver's refusal of `attempt`, when core says it is
    /// one.
    private func receiverRefusal(
        _ error: any Error,
        attempt: Attempt
    ) -> Refusal? {
        guard let bridgeError = error as? BridgeError,
            let refusal = DisplayError.castRefusal(for: bridgeError)
        else { return nil }
        return Refusal(
            receiver: refusal.receiver,
            error: refusal.error,
            attempt: attempt
        )
    }

    #if DEBUG
        /// A start over `Cast.stub()`, whose casts start at once.
        public static func stub() -> CastStart {
            CastStart(cast: .stub(), counting: nil, report: { _ in })
        }

        /// A start whose cast the receiver list shows connecting.
        public static func drawn(connecting: Connecting) -> CastStart {
            let start = stub()
            start.move(
                to: .connecting(
                    Casting(id: Attempt(number: 0), connecting: connecting)
                )
            )
            return start
        }

        /// A start whose cast the receiver refused, as core reports it.
        public static func drawn(refusal error: BridgeError) -> CastStart {
            let start = stub()
            guard
                let refusal = start.receiverRefusal(
                    error,
                    attempt: Attempt(number: 0)
                )
            else {
                preconditionFailure("The board requires a receiver refusal")
            }
            start.move(to: .refused(refusal))
            return start
        }
    #endif
}

/// The state `CastStart` keeps, and what each state shows the views.
extension CastStart {
    /// Where the cast the person started last is.
    fileprivate enum LastCast {
        /// There is none to show: the person started none, or the last one
        /// was called off, failed with an error that went to `report`, or had
        /// its refusal dismissed.
        case idle
        case connecting(Casting)
        case started(Attempt)
        case refused(Refusal)

        var casting: Casting? {
            guard case .connecting(let casting) = self else { return nil }
            return casting
        }

        var started: Attempt? {
            guard case .started(let attempt) = self else { return nil }
            return attempt
        }

        var refusal: Refusal? {
            guard case .refused(let refusal) = self else { return nil }
            return refusal
        }

        var codeSheet: CodeSheet? {
            guard let casting, let code = casting.code else { return nil }
            return CodeSheet(
                attempt: casting.id,
                receiver: casting.connecting.receiver,
                request: code.request,
                pairing: code.answer == nil
            )
        }
    }

    /// The cast connecting: its attempt, what the places that list receivers
    /// show of it, and the request of its open sheet.
    fileprivate struct Casting {
        let id: Attempt
        var connecting: Connecting
        var code: Code?

        /// Close the sheet, cancelling a request still open.
        mutating func closeCodeSheet() {
            code?.answer?.resume(returning: .cancelled)
            code = nil
        }
    }

    /// What the open sheet asks, and what takes the person's answer to core
    /// until their code is out.
    fileprivate struct Code {
        let request: BridgeAirPlayCodeRequest
        /// The cast's command doesn't count while this is set
        /// (`CommandContinuation`), so that a test's settle ends with the
        /// sheet open and then waits for what the person's answer does.
        var answer: CommandContinuation<BridgeAirPlayCodeAnswer>?
    }
}

#if DEBUG
    extension CastStart.CodeSheet {
        /// The sheet asking `request` of `receiver`, with Pairing… once
        /// `pairing`, as the sheet's pictures draw it.
        public static func drawn(
            _ request: BridgeAirPlayCodeRequest,
            of receiver: BridgeCastReceiver,
            pairing: Bool = false
        ) -> CastStart.CodeSheet {
            CastStart.CodeSheet(
                attempt: CastStart.Attempt(number: 0),
                receiver: receiver,
                request: request,
                pairing: pairing
            )
        }
    }
#endif

/// What a cast's prompt sends its start: a request to show, with what takes
/// the person's code back to core, whether the receiver holds the cast for
/// its owner, or word that core stopped waiting.
private enum CodeAsk: Sendable {
    case ask(
        BridgeAirPlayCodeRequest,
        answer: CheckedContinuation<BridgeAirPlayCodeAnswer, Never>
    )
    case ownerDeciding(Bool)
    case withdrawn
}

/// The prompt one cast asks for its receiver's code through: the sending end
/// of the channel its start shows each request from.
private final class CastCodePrompt: AirPlayCodePromptCallback {
    private let asks: AsyncStream<CodeAsk>.Continuation

    init(asks: AsyncStream<CodeAsk>.Continuation) {
        self.asks = asks
    }

    func code(request: BridgeAirPlayCodeRequest) async
        -> BridgeAirPlayCodeAnswer
    {
        await withTaskCancellationHandler {
            await withCheckedContinuation { answer in
                // A cast already called off, or one whose start stopped
                // reading, asks nothing more.
                guard !Task.isCancelled,
                    case .enqueued = asks.yield(.ask(request, answer: answer))
                else {
                    answer.resume(returning: .cancelled)
                    return
                }
            }
        } onCancel: {
            asks.yield(.withdrawn)
        }
    }

    func ownerDeciding(deciding: Bool) async {
        asks.yield(.ownerDeciding(deciding))
    }
}
