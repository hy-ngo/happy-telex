import CHappyTelex

/// What the shell must do for one event (`HtAction`, D33).
public struct EngineAction: Equatable {
    public enum Kind: Equatable {
        /// Let the key through unchanged.
        case passThrough
        /// Delete, type the text, swallow the key.
        case replace
        /// Delete, type the text, then let the key through.
        case replaceThenPass
    }

    public var kind: Kind
    /// Unicode scalar values to delete first.
    public var backspaces: Int
    /// NFC text to type after deleting.
    public var text: String

    public static let passThrough = EngineAction(kind: .passThrough, backspaces: 0, text: "")

    public init(kind: Kind, backspaces: Int, text: String) {
        self.kind = kind
        self.backspaces = backspaces
        self.text = text
    }
}

/// One learned word (SPEC, Learning). The only typing data ever stored.
public struct LearnedWord: Equatable, Codable {
    public enum Reading: String, Codable {
        case english
        case vietnamese
    }

    /// Lowercase ASCII letters, at most `HT_MAX_WORD_BYTES`.
    public var word: String
    public var reading: Reading

    public init(word: String, reading: Reading) {
        self.word = word
        self.reading = reading
    }
}

/// Owns one core engine. Use from one thread only (the event tap runs on the
/// main run loop). Never logs what is typed.
public final class CoreEngine {
    private let handle: OpaquePointer
    private var action = HtAction()
    /// Room for the whole learned list, allocated once (no allocation per key).
    private var learnedBuffer = [HtLearnedWord](repeating: HtLearnedWord(), count: Int(HT_MAX_LEARNED))

    public init?() {
        guard let h = ht_engine_new() else { return nil }
        handle = h
        // Password fields never reach the engine (Secure Input).
        _ = ht_set_fix_typos(h, 1)
    }

    deinit {
        ht_engine_free(handle)
    }

    /// A letter or digit (`Character.isLetter || isNumber`).
    public func feedKey(_ scalar: Unicode.Scalar) -> EngineAction {
        run { ht_feed_key(handle, scalar.value, &action) }
    }

    /// Space, punctuation, Enter (`\n`) or Tab (`\t`).
    public func feedBoundary(_ scalar: Unicode.Scalar) -> EngineAction {
        run { ht_feed_boundary(handle, scalar.value, &action) }
    }

    /// The Delete (backspace) key.
    public func feedDelete() -> EngineAction {
        run { ht_feed_delete(handle, &action) }
    }

    /// Click, arrow, shortcut, paste, focus or app change (SPEC 6, rule 1).
    public func reset() {
        _ = ht_reset(handle, &action)
    }

    /// Replaces the learned list. Returns how many entries the core kept.
    @discardableResult
    public func loadLearned(_ words: [LearnedWord]) -> Int {
        var raw: [HtLearnedWord] = []
        for w in words.prefix(Int(HT_MAX_LEARNED)) {
            if let r = Self.toC(w) { raw.append(r) }
        }
        var loaded = 0
        let rc = raw.withUnsafeBufferPointer { buf in
            ht_learned_load(handle, buf.baseAddress, buf.count, &loaded)
        }
        return rc == HT_OK ? loaded : 0
    }

    /// The whole learned list as the engine holds it now.
    public func learnedList() -> [LearnedWord] {
        var count = 0
        let capacity = learnedBuffer.count
        let rc = learnedBuffer.withUnsafeMutableBufferPointer { buf in
            ht_learned_get(handle, buf.baseAddress, capacity, &count)
        }
        guard rc == HT_OK else { return [] }
        return learnedBuffer.prefix(count).compactMap(Self.fromC)
    }

    /// Returns the whole list once after learning changed it, else nil.
    /// Call after each event.
    public func takeLearnedChange() -> [LearnedWord]? {
        var count = 0
        let capacity = learnedBuffer.count
        let rc = learnedBuffer.withUnsafeMutableBufferPointer { buf in
            ht_learned_changed(handle, buf.baseAddress, capacity, &count)
        }
        guard rc == 1 else { return nil }
        return learnedBuffer.prefix(count).compactMap(Self.fromC)
    }

    // MARK: - Private

    private func run(_ call: () -> Int32) -> EngineAction {
        let rc = call()
        if rc != HT_OK {
            // On every error the core leaves a pass-through action. After a
            // caught panic the engine state is unknown: forget the word.
            if rc == HT_ERR_PANIC { reset() }
            return .passThrough
        }
        return Self.convert(action)
    }

    static func convert(_ a: HtAction) -> EngineAction {
        let kind: EngineAction.Kind
        switch a.kind {
        case UInt32(HT_ACTION_REPLACE): kind = .replace
        case UInt32(HT_ACTION_REPLACE_THEN_PASS): kind = .replaceThenPass
        default: return .passThrough
        }
        let len = min(Int(a.text_len), Int(HT_MAX_ACTION_BYTES))
        let text = withUnsafeBytes(of: a.text) { raw in
            String(decoding: raw.prefix(len), as: UTF8.self)
        }
        return EngineAction(kind: kind, backspaces: Int(a.backspaces), text: text)
    }

    static func toC(_ w: LearnedWord) -> HtLearnedWord? {
        let bytes = Array(w.word.utf8)
        guard !bytes.isEmpty, bytes.count <= Int(HT_MAX_WORD_BYTES),
              bytes.allSatisfy({ $0 >= UInt8(ascii: "a") && $0 <= UInt8(ascii: "z") })
        else { return nil }
        var out = HtLearnedWord()
        withUnsafeMutableBytes(of: &out.word) { dst in
            dst.copyBytes(from: bytes)
        }
        out.word_len = UInt8(bytes.count)
        out.reading = w.reading == .vietnamese ? UInt8(HT_READING_VIETNAMESE) : UInt8(HT_READING_ENGLISH)
        return out
    }

    static func fromC(_ w: HtLearnedWord) -> LearnedWord? {
        let len = min(Int(w.word_len), Int(HT_MAX_WORD_BYTES))
        guard len > 0 else { return nil }
        let word = withUnsafeBytes(of: w.word) { raw in
            String(decoding: raw.prefix(len), as: UTF8.self)
        }
        let reading: LearnedWord.Reading = w.reading == UInt8(HT_READING_VIETNAMESE) ? .vietnamese : .english
        return LearnedWord(word: word, reading: reading)
    }
}
