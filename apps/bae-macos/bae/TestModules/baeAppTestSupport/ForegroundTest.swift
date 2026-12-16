import HostForeground
import Testing

/// A Mac test that activates its own window outside the grid and settings
/// harnesses. Parameterized tests reserve the foreground per case.
struct ForegroundTest: TestTrait, TestScoping {
    func provideScope(
        for test: Test,
        testCase: Test.Case?,
        performing function: @Sendable () async throws -> Void
    ) async throws {
        try await Self.run(function)
    }

    func scopeProvider(for test: Test, testCase: Test.Case?) -> Self? {
        testCase == nil ? nil : self
    }

    static func run<Result>(
        isolation: isolated (any Actor)? = #isolation,
        _ body: () async throws -> Result
    ) async throws -> Result {
        let turn = try await HostForeground.acquire()
        defer { turn?.closeFile() }
        return try await body()
    }
}

extension Trait where Self == ForegroundTest {
    static var foreground: Self { Self() }
}
