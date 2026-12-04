import BaeKit
import Foundation

@testable import bae

/// Values a test's stand-in core records from any thread.
final class CallLog<Value>: Sendable {
    private let values = Recorded<[Value]>([])

    var all: [Value] { values.value }

    func record(_ value: Value) {
        values.change { $0.append(value) }
    }
}
