import Foundation

extension String {
    /// The words of a wait on a MusicBrainz that turns everyone away, which
    /// an import's step, an identification, a release editor and a person's
    /// editor each say.
    public static var musicBrainzBusy: String {
        localizedCoreString(bridgeMusicbrainzBusyKey())
    }
}
