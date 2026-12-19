package fm.bae.app.shots

import androidx.compose.foundation.layout.width
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.library.MergeCardShown
import fm.bae.app.ui.library.MergeLine
import fm.bae.app.ui.library.MergePreview
import org.junit.Test

/** The component shots of `MergePreview`: its Android row, in the merge dialog's 312-wide column. */
class MergePreviewShots : BaeBoardShot() {
    @Test
    fun androidComponentMergePreviewAndroid() =
        component("android.component.merge-preview.android") {
            Covers {
                MergePreview(
                    first = card("Mara Quill", true, "Albums" to 24, "Works" to 31, "Guitar" to 14),
                    second = card("Mara Quil", false, "Guitar" to 1, "Producer" to 1),
                    merged = card("Mara Quill", true, "Albums" to 24, "Works" to 31, "Guitar" to 15, "Producer" to 1),
                    modifier = Modifier.width(312.dp),
                )
            }
        }
}

private fun card(
    name: String,
    withPicture: Boolean,
    vararg sections: Pair<String, Int>,
) = MergeCardShown(name, if (withPicture) PreviewData.imageRef(name) else null, sections.map { (title, count) -> MergeLine(title, count) })
