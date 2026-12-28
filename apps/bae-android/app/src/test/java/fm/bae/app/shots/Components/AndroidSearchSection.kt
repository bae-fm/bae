package fm.bae.app.shots

import fm.bae.app.ui.components.AndroidSearchSection
import org.junit.Test

/** The component shots of `AndroidSearchSection`, one for each row of its preview. */
class AndroidSearchSectionShots : BaeBoardShot() {
    @Test
    fun androidComponentSearchSectionDefault() =
        component("android.component.search-section.default") {
            AndroidSearchSection("Albums")
        }

    @Test
    fun androidComponentSearchSectionCount() =
        component("android.component.search-section.count") {
            AndroidSearchSection("Works", count = { 2 })
        }

    @Test
    fun androidComponentSearchSectionSomeNotInTheLibrary() =
        component("android.component.search-section.some-not-in-the-library") {
            AndroidSearchSection("Works", count = { 2 }, inLibrary = { 1 })
        }

    @Test
    fun androidComponentSearchSectionSeeAll() =
        component("android.component.search-section.see-all") {
            AndroidSearchSection("Albums", count = { 24 }, onSeeAll = {})
        }
}
