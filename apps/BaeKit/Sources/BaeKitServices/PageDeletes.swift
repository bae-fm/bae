/// The deletes that a page asked for. A read answers with what a delete
/// leaves before the delete returns, so while a delete is unanswered the page
/// shows what it showed. `Read` names each of the page's reads.
@MainActor
public final class PageDeletes<Read: Hashable> {
    private var unanswered = 0
    /// What shows the latest answer of each read that answered while a delete
    /// was unanswered.
    private var held: [Read: @MainActor () -> Void] = [:]

    public init() {}

    /// Calls `show`, which shows what `read` answered, now when no delete is
    /// unanswered, and else once none is.
    public func show(_ read: Read, _ show: @escaping @MainActor () -> Void) {
        if unanswered == 0 {
            show()
        }
        else {
            held[read] = show
        }
    }

    /// Runs `write`, which deletes what the page shows. A delete that succeeds
    /// calls `closePage` with what `write` answered, which closes the page if
    /// it is still open. One that fails throws, and the page shows what the
    /// reads answered once no delete is unanswered.
    public func delete<Answer: Sendable>(
        _ write: @Sendable () async throws -> Answer,
        closingPage closePage: (Answer) -> Void
    ) async throws {
        unanswered += 1
        let answer: Answer
        do {
            answer = try await write()
        }
        catch {
            unanswered -= 1
            if unanswered == 0 {
                let answered = held.values
                held = [:]
                for show in answered {
                    show()
                }
            }
            throw error
        }
        unanswered -= 1
        held = [:]
        closePage(answer)
    }
}
