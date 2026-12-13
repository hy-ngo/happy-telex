package dev.gethappy.happytelex.typing

import kotlin.math.abs
import kotlin.math.hypot
import kotlin.math.max

/** A letter key's touch area, in the keyboard's own coordinates. */
class KeyCell(val letter: Char, val left: Float, val top: Float, val right: Float, val bottom: Float) {
    /** How far the point is outside this area; 0 inside. */
    fun distanceTo(x: Float, y: Float): Float =
        hypot(max(0f, max(left - x, x - right)), max(0f, max(top - y, y - bottom)))

    fun distanceToCenter(x: Float, y: Float): Float = hypot(abs(x - (left + right) / 2), abs(y - (top + bottom) / 2))
}

/**
 * Which keys a tap may have meant (D74). Only where the finger landed counts
 * here; whether a neighbour makes sense in the word is the engine's decision.
 */
object NearKeys {
    /** How close to the edge a tap must be for the key across it to count, in dp. */
    const val EDGE_DP = 4

    /**
     * [touched], then the other letters whose area is within [edge] of the
     * point, nearest key centre first. Just [touched] for a tap well inside.
     */
    fun around(touched: Char, x: Float, y: Float, cells: List<KeyCell>, edge: Float): List<Char> =
        listOf(touched) + cells
            .filter { it.letter != touched && it.distanceTo(x, y) <= edge }
            .sortedBy { it.distanceToCenter(x, y) }
            .map { it.letter }
}
