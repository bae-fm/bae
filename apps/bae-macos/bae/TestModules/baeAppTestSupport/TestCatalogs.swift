import Foundation
import Network
import Testing
import os

/// The catalogs as a hosted test answers them: a server on this Mac, which the
/// app sends every outbound request to (bae-app-base's `outbound_http`),
/// whatever host it names. The run's script picks the server's address
/// (app-tests-library.py), and requests made while no test serves there fail.
enum TestCatalogs {
    /// What one request is answered with.
    struct Answer: Sendable {
        /// A part of the request's decoded path and query.
        let part: String
        let json: String
    }

    private static let log = Logger(
        subsystem: "fm.bae.desktop",
        category: "test-catalogs"
    )

    /// The connections that failed while the server served.
    private typealias Failures = OSAllocatedUnfairLock<[String]>

    /// Serves `answers` for the length of `body`. The first answer whose part
    /// a request holds answers it, and a request that holds none is answered
    /// 404, as a catalog answers for a record it does not have. Each
    /// connection that fails is recorded as an issue of the test once `body`
    /// ends.
    @MainActor
    static func serving<Value>(
        _ answers: [Answer],
        _ body: () async throws -> Value
    ) async throws -> Value {
        let parameters = NWParameters.tcp
        // The port serves again as soon as an earlier test stops serving.
        parameters.allowLocalEndpointReuse = true
        parameters.requiredLocalEndpoint = .hostPort(
            host: .ipv4(.loopback),
            port: try port()
        )
        let listener = try NWListener(using: parameters)
        let queue = DispatchQueue(label: "fm.bae.test-catalogs")
        let failures = Failures(initialState: [])
        listener.newConnectionHandler = { connection in
            connection.start(queue: queue)
            answer(connection, with: answers, after: Data(), failures)
        }
        let (states, continuation) = AsyncStream.makeStream(
            of: NWListener.State.self
        )
        listener.stateUpdateHandler = { continuation.yield($0) }
        listener.start(queue: queue)
        var changes = states.makeAsyncIterator()
        listening: while let state = await changes.next() {
            switch state {
            case .ready: break listening
            case .failed(let error), .waiting(let error): throw error
            default: continue
            }
        }
        let result: Result<Value, any Error>
        do { result = .success(try await body()) }
        catch { result = .failure(error) }
        listener.cancel()
        while let state = await changes.next() {
            if case .cancelled = state { break }
        }
        for failure in failures.withLock({ $0 }) {
            Issue.record(Comment(rawValue: failure))
        }
        return try result.get()
    }

    /// The port of the address the run's script wrote in the run's bae folder.
    private static func port() throws -> NWEndpoint.Port {
        guard let home = ProcessInfo.processInfo.environment["HOME"] else {
            preconditionFailure("HOME is unset")
        }
        let origin = try String(
            contentsOfFile: "\(home)/.bae/host-test-catalog-server",
            encoding: .utf8
        )
        guard let number = URL(string: origin)?.port,
            let port = NWEndpoint.Port(rawValue: UInt16(number))
        else {
            preconditionFailure("\(origin) names no port")
        }
        return port
    }

    /// Reads the request's head from `connection`, `received` being what has
    /// arrived of it, and then answers it.
    private static func answer(
        _ connection: NWConnection,
        with answers: [Answer],
        after received: Data,
        _ failures: Failures
    ) {
        connection.receive(
            minimumIncompleteLength: 1,
            maximumLength: 65_536
        ) { data, _, isComplete, error in
            var head = received
            if let data { head.append(data) }
            guard head.range(of: Data("\r\n\r\n".utf8)) != nil else {
                if let error {
                    fail(
                        "receiving a request, after \(head.count) bytes of its head: \(error)",
                        failures
                    )
                    connection.cancel()
                }
                else if !isComplete {
                    answer(connection, with: answers, after: head, failures)
                }
                else if head.isEmpty {
                    // A client may open a connection it sends nothing on.
                    log.info("a connection closed before any request")
                    connection.cancel()
                }
                else {
                    fail(
                        "a connection closed after \(head.count) bytes of a request's head",
                        failures
                    )
                    connection.cancel()
                }
                return
            }
            connection.send(
                content: response(to: head, with: answers),
                completion: .contentProcessed { error in
                    if let error {
                        fail("sending an answer: \(error)", failures)
                    }
                    connection.cancel()
                }
            )
        }
    }

    private static func fail(_ failure: String, _ failures: Failures) {
        log.error("\(failure, privacy: .public)")
        failures.withLock { $0.append("the test's catalog server: \(failure)") }
    }

    private static func response(to head: Data, with answers: [Answer]) -> Data
    {
        let words = String(bytes: head, encoding: .utf8)?
            .prefix { $0 != "\r\n" }
            .split(separator: " ")
        guard let words, words.count > 1,
            // A query writes its spaces as plus signs.
            let target = words[1].replacingOccurrences(of: "+", with: " ")
                .removingPercentEncoding
        else {
            preconditionFailure("a request with no request line")
        }
        let status: String
        let body: Data
        if let found = answers.first(where: { target.contains($0.part) }) {
            status = "200 OK"
            body = Data(found.json.utf8)
        }
        else {
            status = "404 Not Found"
            body = Data()
        }
        let lines = [
            "HTTP/1.1 \(status)",
            "Content-Type: application/json",
            "Content-Length: \(body.count)",
            "Connection: close",
            "", "",
        ]
        return Data(lines.joined(separator: "\r\n").utf8) + body
    }
}
