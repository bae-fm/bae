package fm.bae.app.playback

import uniffi.bae_bridge_sync.BridgeSync
import uniffi.bae_bridge_sync.NoHandle

/** The baeium edition's bridge has no sync calls of its own. */
internal abstract class EditionFakeSync : BridgeSync(NoHandle)
