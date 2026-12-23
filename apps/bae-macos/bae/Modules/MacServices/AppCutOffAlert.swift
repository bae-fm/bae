import BaeKitServices
import Foundation
import Observation

/// A question the app's alert asks about a removed device's cut-off.
public struct CutOffQuestion: Identifiable {
    public let id = UUID()
    public let step: DeviceCutOffStep
    /// Tells the library that the person cut off the device with this id.
    public let confirm: @MainActor (UInt64) -> Void
}

/// The app's cut-off alert: the questions about removed devices that the
/// person hasn't answered, oldest first, of which it asks the first. It lasts
/// as long as the app, as `AppErrorAlert` does, so a removal that ends after
/// its library closed still asks.
@Observable
final class AppCutOffAlert: @unchecked Sendable {
    let group = UUID()
    @MainActor
    private var questions: [CutOffQuestion] = []
    /// The window that asks the first of `questions`, none while no window is
    /// open.
    @MainActor
    private var window: ErrorAlertWindow?

    nonisolated init() {}

    /// Asks `question` once the questions before it are answered.
    @MainActor
    func ask(_ question: CutOffQuestion) {
        questions.append(question)
        if questions.count == 1 { window = ErrorAlertWindow.frontmost() }
    }

    /// The question `window`'s alert asks now.
    @MainActor
    func asked(in window: ErrorAlertWindow) -> CutOffQuestion? {
        self.window == window ? questions.first : nil
    }

    /// Gives a window to the question to ask when it arrived with every window
    /// closed.
    @MainActor
    func placePending() {
        guard !questions.isEmpty, window == nil else { return }
        window = ErrorAlertWindow.frontmost()
    }

    /// Ends the alert of the question with `id`, and asks the next one waiting.
    @MainActor
    func dismiss(_ id: UUID) {
        guard questions.first?.id == id else { return }
        questions.removeFirst()
        window = ErrorAlertWindow.frontmost()
    }
}
