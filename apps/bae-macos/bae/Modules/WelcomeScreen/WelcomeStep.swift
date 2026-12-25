import Observation

/// Which step one welcome shows: the first screen's, or the Add library
/// sheet's. The welcome's buttons change it, as the app's menu commands do.
@MainActor
@Observable
public final class WelcomeStep: Identifiable {
    public var mode: WelcomeView.Mode

    public init(mode: WelcomeView.Mode = .choose) {
        self.mode = mode
    }
}
