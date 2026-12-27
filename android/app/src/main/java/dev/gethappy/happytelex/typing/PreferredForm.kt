package dev.gethappy.happytelex.typing

import dev.gethappy.happytelex.core.Engine
import dev.gethappy.happytelex.core.LearnedWord

/**
 * How a learned word looks in its preferred form, for the settings screen: the
 * word itself for English, its Telex output for Vietnamese (`last` gives
 * "lát"). [scratch] must not be the keyboard's engine: its learned list and
 * its word are replaced. Same as `LearnedEditing.preferredForm` in the Mac shell.
 */
fun preferredForm(word: LearnedWord, scratch: Engine): String {
    if (word.reading != LearnedWord.Reading.VIETNAMESE) return word.word
    scratch.reset()
    scratch.loadLearned(listOf(word))
    val mirror = WordMirror()
    for (c in word.word) mirror.apply(scratch.feedKey(c.code), c.code)
    mirror.applyBoundary(scratch.feedBoundary(' '.code), ' '.code)
    scratch.reset()
    return mirror.lastWordAndBoundary?.dropLast(1) ?: word.word
}
