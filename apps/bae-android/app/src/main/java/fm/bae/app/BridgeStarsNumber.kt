package fm.bae.app

import uniffi.bae_bridge_shared.BridgeStars

/** How many stars this is, one to five: bae-bridge declares BridgeStars in order from one star to five, so the
 *  ordinal plus one is the count. */
val BridgeStars.number: Int
    get() = ordinal + 1
