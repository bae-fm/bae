import BaeKit

public struct ActivePreview {
    public let target: BridgePreviewTarget
    public let isPlaying: Bool
}

extension BridgePreviewState {
    public var active: ActivePreview? {
        switch self {
        case .idle:
            nil
        case .playing(let target, _):
            ActivePreview(target: target, isPlaying: true)
        case .paused(let target, _):
            ActivePreview(target: target, isPlaying: false)
        }
    }
}
