package fm.bae.app.ui.settings

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.LocalPickedImageDispatcher
import fm.bae.app.ui.components.RowIcon
import fm.bae.app.ui.components.face
import fm.bae.app.ui.components.readPickedImage
import fm.bae.app.ui.rememberScreenScope
import kotlinx.coroutines.launch
import uniffi.bae_bridge_settings.BridgeProfile
import java.io.IOException

private val logger = BaeLogger("bae.PictureRows")

/**
 * The Picture row, which opens the system's photo picker, and, while the person has a picture, the Remove picture row
 * under it. Both draw the current picture and do nothing until the write of a chosen picture returns.
 */
@Composable
fun PictureRows(
    you: YouActions,
    profile: BridgeProfile,
) {
    val scope = rememberScreenScope()
    val context = LocalContext.current
    val pictureDispatcher = LocalPickedImageDispatcher.current
    val unreadable = stringResource(R.string.people_picture_unreadable)
    var saving by remember { mutableStateOf(false) }

    fun save(read: suspend () -> ByteArray?) {
        saving = true
        scope.launch {
            try {
                // A picked file that cannot be read is the person's to hear of, not a bug.
                val bytes =
                    try {
                        read()
                    } catch (e: IOException) {
                        logger.error("could not read the picked picture", e)
                        you.show(DisplayError(line = unreadable, detail = e.message))
                        return@launch
                    }
                you.setAvatar(bytes)
            } finally {
                saving = false
            }
        }
    }
    val picker =
        rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri ->
            if (uri != null) save { readPickedImage(context, uri, pictureDispatcher) }
        }
    AndroidRow(
        title = stringResource(R.string.people_picture),
        avatar = profile.face(),
        icon = RowIcon.EDIT,
        enabled = !saving,
        onClick = { picker.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) },
    )
    if (profile.avatarVersion != null) {
        AndroidRow(
            title = stringResource(R.string.people_picture_remove),
            destructive = true,
            enabled = !saving,
            onClick = { save { null } },
        )
    }
}
