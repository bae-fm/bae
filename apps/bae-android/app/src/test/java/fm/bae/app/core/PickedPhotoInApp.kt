package fm.bae.app.core

import android.app.Activity
import android.content.Intent
import android.net.Uri
import org.robolectric.Shadows.shadowOf
import java.io.ByteArrayInputStream

/** Gives the system picker an in-memory image after [openPicker] launches it. */
internal fun InAppRule.pickPhoto(
    bytes: ByteArray,
    openPicker: () -> Unit,
) {
    val uri = Uri.parse("content://fm.bae.app.test/picked.jpg")
    shadowOf(activity.contentResolver).registerInputStreamSupplier(uri) { ByteArrayInputStream(bytes) }
    openPicker()
    runOnUiThread {
        val picker = shadowOf(activity)
        picker.receiveResult(picker.nextStartedActivityForResult.intent, Activity.RESULT_OK, Intent().setData(uri))
    }
}
