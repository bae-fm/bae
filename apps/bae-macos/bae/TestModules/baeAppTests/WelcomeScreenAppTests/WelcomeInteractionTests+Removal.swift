import BaeKit
import FakeCore
import Testing

@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWelcomeTestSupport
@testable import baeWorkBudgets

extension WelcomeInteractionTests {
    private static let removalNotice = "Could not remove the library"

    /// What the last removal left unfinished, with files still on this Mac.
    private static func filesLeft(
        _ category: BridgeErrorCategory,
        canRetry: Bool
    ) -> BridgeUnfinishedRemoval {
        BridgeUnfinishedRemoval(
            error: .Diagnostic(category: category, detail: "The files remain"),
            filesRemain: true,
            canRetry: canRetry
        )
    }

    @Test("Retry on a removal that left files deletes them")
    func aRemovalThatLeftFilesOffersRetry() async throws {
        try await WelcomeWindow.with(
            prepare: { host in
                host.leftRemoval.change {
                    $0 = Self.filesLeft(.network, canRetry: true)
                }
            },
            launch: { $0.loadInitialState() }
        ) { welcome in
            try await welcome.settle {
                try welcome.control("Retry") != nil
            }
            try await welcome.withKeyFocus {
                try await welcome.countPress(
                    .welcomeRecovery(.finishLeftFiles),
                    "Retry"
                ) {
                    try !welcome.shows(Self.removalNotice)
                }
            }
            #expect(welcome.calls("finishRemovals").count == 1)
        }
    }

    @Test("A removal that another try can't finish offers no Retry")
    func aRemovalThatCannotBeRetriedOffersNoRetry() async throws {
        try await WelcomeWindow.with(
            prepare: { host in
                host.leftRemoval.change {
                    $0 = Self.filesLeft(.databaseDamaged, canRetry: false)
                }
            },
            launch: { $0.loadInitialState() }
        ) { welcome in
            try await welcome.settle {
                try welcome.shows(Self.removalNotice)
            }
            #expect(try welcome.control("Retry") == nil)
        }
    }
}
