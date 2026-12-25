import BaeKitStore
import UIKit
import XCTest

@testable import IosApp

/// The begin and end calls of background tasks, recorded in place of iOS's,
/// for a test to read or wait for.
@MainActor
final class BackgroundTaskCalls {
    private let begunNames = Recorded<[String]>([])
    private let endedNames = Recorded<[String]>([])
    private var expirations: [@MainActor @Sendable () -> Void] = []

    /// The name of each task begun, in order.
    var begun: [String] { begunNames.value }
    /// The name of each task ended, in the order they ended.
    var ended: [String] { endedNames.value }

    var tasks: BackgroundTasks {
        BackgroundTasks(
            begin: { [self] name, expired in
                begunNames.change { $0.append(name) }
                expirations.append(expired)
                return UIBackgroundTaskIdentifier(rawValue: begun.count)
            },
            end: { [self] identifier in
                let name = begun[identifier.rawValue - 1]
                endedNames.change { $0.append(name) }
            }
        )
    }

    /// Expire the task begun last, as iOS does when its time runs out.
    func expire() throws {
        try XCTUnwrap(expirations.last)()
    }
}
