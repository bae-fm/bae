import BaeKit
import Testing

@testable import MacServices

/// A reset that failed offers Sign in again when core says the provider
/// refused the sign-in the reset started from, and offers it for nothing
/// else. It offers Retry when resetting again can get past the failure.
struct ResetFailureOfferTests {
    @Test("a reset whose kept sign-in Dropbox refused offers Sign in again")
    func signedOut() throws {
        let failure = try #require(
            LoadError(
                resetOf: "library",
                from: .cloud,
                notice: nil,
                failedWith: BridgeError.Diagnostic(
                    category: .signedOut(provider: .dropbox),
                    detail: "x"
                )
            )
        )
        #expect(
            failure.step
                == .deviceReset(
                    libraryId: "library",
                    from: .cloud,
                    notice: nil,
                    offersSignIn: true
                )
        )
        #expect(failure.offersSignIn)
    }

    @Test("a reset that failed another way offers no sign-in")
    func network() throws {
        let failure = try #require(
            LoadError(
                resetOf: "library",
                from: .cloud,
                notice: nil,
                failedWith: BridgeError.Diagnostic(
                    category: .network,
                    detail: "x"
                )
            )
        )
        #expect(
            failure.step
                == .deviceReset(
                    libraryId: "library",
                    from: .cloud,
                    notice: nil,
                    offersSignIn: false
                )
        )
        #expect(!failure.offersSignIn)
    }

    @Test("a reset that failed on the network offers Retry")
    func retriesNetwork() throws {
        let failure = try #require(
            LoadError(
                resetOf: "library",
                from: .cloud,
                notice: nil,
                failedWith: BridgeError.Diagnostic(
                    category: .network,
                    detail: "x"
                )
            )
        )
        #expect(failure.offersRetry)
    }

    @Test("a reset that failed on a damaged database offers no Retry")
    func damagedOffersNoRetry() throws {
        let failure = try #require(
            LoadError(
                resetOf: "library",
                from: .cloud,
                notice: nil,
                failedWith: BridgeError.Diagnostic(
                    category: .databaseDamaged,
                    detail: "x"
                )
            )
        )
        #expect(!failure.offersRetry)
    }
}
