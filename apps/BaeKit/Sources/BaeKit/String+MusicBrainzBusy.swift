import Foundation

extension String {
    /// The words of a wait on a MusicBrainz that turns everyone away.
    public static var musicBrainzBusy: String {
        localizedCoreString(bridgeMusicbrainzBusyKey())
    }
}
