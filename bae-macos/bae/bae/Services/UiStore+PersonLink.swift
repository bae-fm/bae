import BaeKit

extension UiStore {
    /// Open the page a name links to.
    func navigate(to link: BridgePersonLink) {
        switch link {
        case .artist(let id): navigateToArtist(id)
        case .composer(let id): navigateToComposer(id)
        }
    }
}
