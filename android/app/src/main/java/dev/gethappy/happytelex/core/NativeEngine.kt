package dev.gethappy.happytelex.core

/**
 * The Rust core (`core/`) through the C interface and a thin JNI layer
 * (`app/src/main/cpp/happy_telex_jni.c`). Use from one thread only: the
 * keyboard calls it on the main thread. Never logs what is typed.
 */
class NativeEngine private constructor(private var handle: Long) : Engine, AutoCloseable {
    // Filled in by each call; allocated once so a key costs no allocation in C.
    private val meta = IntArray(3)
    private val text = ByteArray(MAX_ACTION_BYTES)

    override fun feedKey(codePoint: Int) = run { NativeBridge.feedKey(handle, codePoint, meta, text) }

    override fun feedBoundary(codePoint: Int) = run { NativeBridge.feedBoundary(handle, codePoint, meta, text) }

    override fun feedDelete() = run { NativeBridge.feedDelete(handle, meta, text) }

    override fun chooseKey(codePoints: IntArray): Int =
        if (handle == 0L) 0 else NativeBridge.chooseKey(handle, codePoints)

    override fun reset() {
        if (handle != 0L) NativeBridge.reset(handle)
    }

    override fun loadLearned(words: List<LearnedWord>): Int =
        if (handle == 0L) 0 else NativeBridge.learnedLoad(handle, LearnedCodec.encode(words))

    override fun takeLearnedChange(): List<LearnedWord>? {
        if (handle == 0L) return null
        val changed = NativeBridge.learnedChanged(handle) ?: return null
        return LearnedCodec.decode(changed)
    }

    override fun close() {
        if (handle != 0L) {
            NativeBridge.free(handle)
            handle = 0L
        }
    }

    private inline fun run(call: () -> Int): EngineAction {
        if (handle == 0L) return EngineAction.PASS
        val rc = call()
        if (rc != HT_OK) {
            // On every error the core leaves a pass-through action. After a
            // caught panic the engine state is unknown: forget the word.
            if (rc == HT_ERR_PANIC) reset()
            return EngineAction.PASS
        }
        val kind = when (meta[0]) {
            HT_ACTION_REPLACE -> EngineAction.Kind.REPLACE
            HT_ACTION_REPLACE_THEN_PASS -> EngineAction.Kind.REPLACE_THEN_PASS
            else -> return EngineAction.PASS
        }
        val len = meta[2].coerceIn(0, MAX_ACTION_BYTES)
        return EngineAction(kind, meta[1], String(text, 0, len, Charsets.UTF_8))
    }

    companion object {
        // Values from core/include/happy_telex.h.
        const val HT_OK = 0
        const val HT_ERR_PANIC = -4
        const val HT_ACTION_REPLACE = 1
        const val HT_ACTION_REPLACE_THEN_PASS = 2
        const val MAX_ACTION_BYTES = 128

        /** Null when the native library is missing or the engine cannot be made. */
        fun create(): NativeEngine? = try {
            val h = NativeBridge.create()
            if (h == 0L) null else NativeEngine(h)
        } catch (e: UnsatisfiedLinkError) {
            null
        }
    }
}

/** The JNI functions. Names must match happy_telex_jni.c. */
internal object NativeBridge {
    init {
        System.loadLibrary("happytelex_jni")
    }

    @JvmStatic external fun create(): Long
    @JvmStatic external fun free(handle: Long)
    @JvmStatic external fun feedKey(handle: Long, code: Int, meta: IntArray, text: ByteArray): Int
    @JvmStatic external fun feedBoundary(handle: Long, code: Int, meta: IntArray, text: ByteArray): Int
    @JvmStatic external fun feedDelete(handle: Long, meta: IntArray, text: ByteArray): Int
    @JvmStatic external fun chooseKey(handle: Long, codes: IntArray): Int
    @JvmStatic external fun reset(handle: Long)
    @JvmStatic external fun learnedLoad(handle: Long, encoded: String): Int
    @JvmStatic external fun learnedChanged(handle: Long): String?
}
