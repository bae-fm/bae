import BaeKit
import BaeKitStore

/// The progress of one release's transfer that the stream hands a native
/// view: its upload, its download to be kept, or its download into the
/// person's folder as it moves to This Mac.
public enum ReleaseProgressSource {
    case upload(LatestSource<BridgeReleaseUploadTransfer>)
    case pin(LatestSource<BridgeDownloadTransferProgress>)
    case moveToThisDevice(LatestSource<BridgeMoveToThisDeviceProgress>)
}
