import BaeKit
import BaeKitStore
import FakeCore
import Foundation
import SwiftUI

@testable import MacServices

extension LibraryNameStore {
    /// A store whose name is `name` once a screen follows it, for
    /// shots.
    static func stub(name: String) -> LibraryNameStore {
        LibraryNameStore(
            subscribe: {
                PulledValues(FixedSubscription(value: name), unanswered: nil)
            },
            current: { name },
            showError: { _ in }
        )
    }
}
