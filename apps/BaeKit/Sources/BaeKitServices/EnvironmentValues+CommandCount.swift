import BaeKitStore
import SwiftUI

extension EnvironmentValues {
    /// The count that the library's host gives the screens, in which a view
    /// counts each command it sends core (`UnansweredCommand`).
    @Entry
    public var commandCount: UnansweredCount?
}
