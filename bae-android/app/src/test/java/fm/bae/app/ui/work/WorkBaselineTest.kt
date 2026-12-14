package fm.bae.app.ui.work

import android.app.Application
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * What Compose itself does with a composable that has no work of its own, in each container the app's counted
 * composables are in. The budgets' defaults ([WorkBudgets]) come from these counts.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class, qualifiers = "w411dp-h914dp")
class WorkBaselineTest {
    @get:Rule
    val compose = createComposeRule()

    private var shown by mutableStateOf(false)
    private var height by mutableStateOf(10)

    @After
    fun stopCounting() {
        WorkCounter.stop()
    }

    /** The work of one step: the probe's counts and the window's layout frames. */
    private fun counted(step: () -> Unit): String {
        val counter = WorkCounter.start { compose.mainClock.currentTime }
        step()
        compose.waitForIdle()
        WorkCounter.stop()
        return "c=${counter.compositions("Probe")} m=${counter.measures("Probe")} p=${counter.placements("Probe")} " +
            "i=${counter.intrinsics("Probe")} f=${counter.layoutFrames()}"
    }

    /**
     * The counts as [container] first shows the probe, and then as a sibling's height changes, which [container]
     * lays out again.
     */
    private fun measure(container: @Composable () -> Unit): String {
        compose.setContent { TestTheme { if (shown) container() } }
        compose.waitForIdle()
        val opened = counted { shown = true }
        val grown = counted { height = 20 }
        return "open: $opened; change: $grown"
    }

    @Composable
    private fun Sibling() {
        Box(Modifier.size(10.dp, height.dp))
    }

    @Test
    fun column() =
        assertEquals(
            "open: c=1 m=1 p=1 i=0 f=1; change: c=0 m=1 p=1 i=0 f=1",
            measure {
                Column {
                    Sibling()
                    Probe()
                }
            },
        )

    @Test
    fun row() =
        assertEquals(
            "open: c=1 m=1 p=1 i=0 f=1; change: c=0 m=0 p=0 i=0 f=0",
            measure {
                Row {
                    Sibling()
                    Probe()
                }
            },
        )

    @Test
    fun lazyColumn() =
        assertEquals(
            "open: c=1 m=1 p=1 i=0 f=1; change: c=0 m=0 p=0 i=0 f=0",
            measure {
                LazyColumn {
                    item { Sibling() }
                    item { Probe() }
                }
            },
        )

    @Test
    fun lazyVerticalGrid() =
        assertEquals(
            "open: c=1 m=1 p=1 i=0 f=1; change: c=0 m=0 p=0 i=0 f=0",
            measure {
                LazyVerticalGrid(GridCells.Fixed(1)) {
                    item { Sibling() }
                    item { Probe() }
                }
            },
        )

    @Test
    fun scaffold() =
        assertEquals(
            "open: c=1 m=1 p=1 i=0 f=1; change: c=0 m=1 p=1 i=0 f=1",
            measure {
                Scaffold(topBar = { Sibling() }) { padding -> Box(Modifier.padding(padding)) { Probe() } }
            },
        )

    @Test
    fun rootChain() =
        assertEquals(
            "open: c=1 m=1 p=1 i=0 f=1; change: c=0 m=1 p=1 i=0 f=1",
            measure {
                Surface(Modifier.fillMaxSize()) {
                    Box {
                        Column {
                            Sibling()
                            Probe()
                        }
                    }
                }
            },
        )

    @Test
    fun dialog() =
        assertEquals(
            "open: c=1 m=2 p=1 i=0 f=1; change: c=0 m=3 p=2 i=0 f=1",
            measure {
                Dialog(onDismissRequest = {}) {
                    Surface {
                        Column {
                            Sibling()
                            Probe()
                        }
                    }
                }
            },
        )

    @OptIn(ExperimentalMaterial3Api::class)
    @Test
    fun bottomSheet() =
        assertEquals(
            "open: c=1 m=1 p=1 i=0 f=1; change: c=0 m=1 p=1 i=0 f=1",
            measure {
                ModalBottomSheet(onDismissRequest = {}) {
                    Sibling()
                    Probe()
                }
            },
        )

    @Test
    fun menu() =
        assertEquals(
            "open: c=1 m=1 p=1 i=2 f=1; change: c=0 m=1 p=1 i=2 f=1",
            measure {
                Box {
                    DropdownMenu(expanded = true, onDismissRequest = {}) {
                        Sibling()
                        Probe()
                    }
                }
            },
        )

    /** The frames a tap takes as [content] shows the probe it asked for. */
    private fun tapped(content: @Composable () -> Unit): String {
        compose.setContent {
            TestTheme {
                Column {
                    Box(Modifier.testTag("button").size(48.dp).clickable { shown = true })
                    if (shown) content()
                }
            }
        }
        compose.waitForIdle()
        return counted { compose.onNodeWithTag("button").performClick() }
    }

    @Test
    fun aTapThatShowsContent() = assertEquals("c=1 m=1 p=1 i=0 f=1", tapped { Probe() })

    @Test
    fun aTapThatOpensADialog() = assertEquals("c=1 m=2 p=1 i=0 f=1", tapped { Dialog(onDismissRequest = {}) { Surface { Probe() } } })

    @Test
    fun aTapThatOpensAMenu() =
        assertEquals("c=1 m=1 p=1 i=2 f=1", tapped { Box { DropdownMenu(expanded = true, onDismissRequest = {}) { Probe() } } })

    @OptIn(ExperimentalMaterial3Api::class)
    @Test
    fun aTapThatOpensASheet() = assertEquals("c=1 m=1 p=1 i=0 f=1", tapped { ModalBottomSheet(onDismissRequest = {}) { Probe() } })

    /** Each change a screen shows, as an answer from core makes one, lays the window out in frames of its own. */
    @Test
    fun framesForThreeAnswers() {
        var answer by mutableStateOf(0)
        compose.setContent {
            TestTheme {
                Column {
                    Box(Modifier.size(10.dp, (10 + answer).dp))
                    Probe()
                }
            }
        }
        compose.waitForIdle()
        assertEquals(
            "c=0 m=3 p=3 i=0 f=3",
            counted {
                repeat(3) {
                    answer += 1
                    compose.waitForIdle()
                }
            },
        )
    }
}

@Composable
private fun Probe() {
    // The node the counter counts is the end of the root's chain, as in the app, so an intrinsic question reaches it.
    Box(Modifier.countsLayout("Probe")) { Box(Modifier.size(10.dp)) }
}
