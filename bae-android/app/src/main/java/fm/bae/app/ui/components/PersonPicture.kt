package fm.bae.app.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_shared.BridgeImageRef

/** A person's round picture, or for a person with none an empty round tile filled with [emptyFill]. */
@Composable
fun PersonPicture(
    picture: BridgeImageRef?,
    size: Dp,
    modifier: Modifier = Modifier,
    emptyFill: Color = BaeTheme.surfaces.missingArt,
) {
    if (picture == null) {
        Box(
            modifier
                .size(size)
                .clip(CircleShape)
                .background(emptyFill)
                .countsLayout("PersonPicture"),
        )
    } else {
        Artwork(
            cover = picture,
            cornerRadius = size / 2,
            iconPadding = size / 4,
            modifier = modifier.size(size).countsLayout("PersonPicture"),
        )
    }
}
