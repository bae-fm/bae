/// A probe answers each read with the next value from this feed. A test
/// emits the values, and the read takes them in order.
final class Feed<Value: Sendable>: @unchecked Sendable {
    private let stream: AsyncStream<Result<Value, any Error>>
    private let continuation:
        AsyncStream<Result<Value, any Error>>.Continuation
    private var iterator: AsyncStream<Result<Value, any Error>>.AsyncIterator

    init() {
        (stream, continuation) = AsyncStream.makeStream()
        iterator = stream.makeAsyncIterator()
    }

    func emit(_ value: Value) { continuation.yield(.success(value)) }

    /// Fail one read with `error`, as a failed run of a live query does: the
    /// feed answers the reads after it as before.
    func fail(_ error: any Error) { continuation.yield(.failure(error)) }

    func next() async throws -> Value {
        guard let result = await iterator.next() else {
            throw CancellationError()
        }
        return try result.get()
    }
}
