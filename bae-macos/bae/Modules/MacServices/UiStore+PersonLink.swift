import BaeKit

extension UiStore {
    /// Open the page a name links to: one page shows any person, whichever
    /// list they are in.
    public func navigate(to link: BridgePersonLink) {
        switch link {
        case .artist(let id), .composer(let id): openPerson(id)
        }
    }
}
