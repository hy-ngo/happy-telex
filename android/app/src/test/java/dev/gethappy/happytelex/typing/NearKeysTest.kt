package dev.gethappy.happytelex.typing

import org.junit.Assert.assertEquals
import org.junit.Test

/** Three keys, 40 by 54: u and i side by side, j below them both. */
class NearKeysTest {
    private val cells = listOf(
        KeyCell('u', 0f, 0f, 40f, 54f),
        KeyCell('i', 40f, 0f, 80f, 54f),
        KeyCell('j', 20f, 54f, 60f, 108f),
    )

    private fun around(c: Char, x: Float, y: Float) = NearKeys.around(c, x, y, cells, 4f).joinToString("")

    @Test
    fun aTapInTheMiddleMeansTheKeyItHit() {
        assertEquals("u", around('u', 20f, 27f))
        assertEquals("u", around('u', 35f, 27f)) // 5 from the edge
    }

    @Test
    fun aTapNearAnEdgeAddsTheKeyAcrossIt() {
        assertEquals("ui", around('u', 37f, 27f))
        assertEquals("iu", around('i', 43f, 27f))
        assertEquals("uj", around('u', 25f, 52f))
    }

    @Test
    fun atACornerTheNearestCentreComesFirst() {
        assertEquals("jiu", around('j', 41f, 55f))
        assertEquals("jui", around('j', 39f, 55f))
    }
}
