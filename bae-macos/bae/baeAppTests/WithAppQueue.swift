import BaeKit
import SwiftUI

@testable import bae

/// Gives `content` the app's own queue service, which its window installs.
struct WithAppQueue<Content: View>: View {
    @Environment(Queue.self)
    private var queue
    let content: (Queue) -> Content

    var body: some View { content(queue) }
}
