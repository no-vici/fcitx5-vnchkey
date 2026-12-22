import Cocoa
import CoreGraphics

/// Cấu hình Phím tắt toàn cục tự do để Bật / Tắt chế độ gõ Tiếng Việt (tinh thần Tự Do)
/// Người dùng có thể tự chọn bất kỳ tổ hợp Modifier (⌃ Control, ⌥ Option, ⇧ Shift, ⌘ Command)
/// kết hợp với bất kỳ phím nào trên bàn phím, hoặc chỉ dùng tổ hợp Modifier-only (nhấn rồi thả).
public struct CustomToggleShortcut: Equatable {
    public var useControl: Bool
    public var useOption: Bool
    public var useShift: Bool
    public var useCommand: Bool
    /// Mã phím vật lý macOS (`CGKeyCode`), hoặc `-1` nếu chỉ dùng tổ hợp phím Modifier (nhấn rồi thả như Ctrl+Shift)
    public var keyCode: Int64
    /// Nhãn hiển thị của phím chính (ví dụ: `"Space"`, `"Z"`, `"V"`, `""` nếu chỉ dùng Modifier)
    public var keyDisplay: String
    /// Đang bật hay tắt phím tắt chuyển nhanh
    public var isEnabled: Bool

    public static let defaultShortcut = CustomToggleShortcut(
        useControl: true,
        useOption: false,
        useShift: true,
        useCommand: false,
        keyCode: -1,
        keyDisplay: "",
        isEnabled: true
    )

    public var isModifierOnly: Bool {
        return keyCode < 0
    }

    public var hasAnyModifier: Bool {
        return useControl || useOption || useShift || useCommand
    }

    /// Ký hiệu ngắn gọn trên Menu Bar (ví dụ: `⌃⇧`, `⌘⇧Z`, `⌥Space`)
    public var shortBadge: String {
        guard isEnabled, hasAnyModifier else { return "" }
        var s = ""
        if useControl { s += "⌃" }
        if useOption  { s += "⌥" }
        if useShift   { s += "⇧" }
        if useCommand { s += "⌘" }
        if !isModifierOnly && !keyDisplay.isEmpty {
            s += keyDisplay
        }
        return s
    }

    /// Mô tả đầy đủ dễ đọc trong Bảng Điều Khiển
    public var fullDescription: String {
        guard isEnabled, hasAnyModifier else { return "Đã tắt phím tắt chuyển nhanh" }
        var parts: [String] = []
        if useControl { parts.append("⌃ Control") }
        if useOption  { parts.append("⌥ Option") }
        if useShift   { parts.append("⇧ Shift") }
        if useCommand { parts.append("⌘ Command") }
        if !isModifierOnly && !keyDisplay.isEmpty {
            parts.append(keyDisplay)
        }
        return parts.joined(separator: " + ")
    }

    /// Chuyển mã `keyCode` của macOS sang tên phím dễ đọc
    public static func keyName(for keyCode: Int64, fallbackChar: String? = nil) -> String {
        switch keyCode {
        case 49: return "Space"
        case 36: return "Return"
        case 48: return "Tab"
        case 51: return "Delete"
        case 53: return "Esc"
        case 50: return "`"
        case 27: return "-"
        case 24: return "="
        case 33: return "["
        case 30: return "]"
        case 42: return "\\"
        case 41: return ";"
        case 39: return "'"
        case 43: return ","
        case 47: return "."
        case 44: return "/"
        case 0:  return "A"
        case 11: return "B"
        case 8:  return "C"
        case 2:  return "D"
        case 14: return "E"
        case 3:  return "F"
        case 5:  return "G"
        case 4:  return "H"
        case 34: return "I"
        case 38: return "J"
        case 40: return "K"
        case 37: return "L"
        case 46: return "M"
        case 45: return "N"
        case 31: return "O"
        case 35: return "P"
        case 12: return "Q"
        case 15: return "R"
        case 1:  return "S"
        case 17: return "T"
        case 32: return "U"
        case 9:  return "V"
        case 13: return "W"
        case 7:  return "X"
        case 16: return "Y"
        case 6:  return "Z"
        case 29: return "0"
        case 18: return "1"
        case 19: return "2"
        case 20: return "3"
        case 21: return "4"
        case 23: return "5"
        case 22: return "6"
        case 26: return "7"
        case 28: return "8"
        case 25: return "9"
        case 122: return "F1"
        case 120: return "F2"
        case 99:  return "F3"
        case 118: return "F4"
        case 96:  return "F5"
        case 97:  return "F6"
        case 98:  return "F7"
        case 100: return "F8"
        case 101: return "F9"
        case 109: return "F10"
        case 103: return "F11"
        case 111: return "F12"
        default:
            if let fb = fallbackChar?.uppercased(), !fb.isEmpty {
                return fb
            }
            return "Key(\(keyCode))"
        }
    }
}

public class KeyTapManager {
    private let axInjector = AXTextInjector()
    private var caretBack: Int = 0
    private var engine: OpaquePointer?
    private var eventTap: CFMachPort?
    private var runLoopSource: CFRunLoopSource?

    /// Giá trị định danh gắn vào CGEventUserData để phân biệt phím do vnchKey phát ra
    /// với phím vật lý người dùng bấm (tránh vòng lặp re-entrancy làm lỗi dau61 -> dâấ)
    private let VNCHKEY_SYNTHETIC_TAG: Int64 = 0x564E4348 // "VNCH"

    public var isEnabled: Bool = true {
        didSet {
            if !isEnabled {
                resetEngine()
            }
        }
    }

    public var escRestoreEnabled: Bool = true
    public var customShortcut: CustomToggleShortcut = .defaultShortcut
    public var onToggleEnabledByShortcut: (() -> Void)?

    /// Chế độ thu phím tắt trực tiếp từ bàn phím người dùng (Live Key Recorder)
    public var isRecordingShortcut: Bool = false
    private let eventSource = CGEventSource(stateID: .privateState)
    public var onShortcutRecorded: ((CustomToggleShortcut) -> Void)?
    private var recordedModifiersPeak: CGEventFlags = []

    // Trạng thái theo dõi tổ hợp phím chỉ gồm Modifier (ví dụ Ctrl+Shift, Cmd+Shift, Ctrl+Option...)
    private var modifierChordArmed: Bool = false
    private var otherKeyPressedDuringChord: Bool = false

    public init(method: UInt32 = 0) { // 0: Auto, 1: Telex, 2: VNI, 3: SimpleTelex
        self.engine = fcitx5_vnchkey_init_with_method(method)
        ensureDefaultConfigFiles()
    }

    deinit {
        stop()
        if let engine = self.engine {
            fcitx5_vnchkey_free(engine)
        }
    }

    // MARK: - Quản lý thư mục cấu hình (~/.config/vnchkey/)

    public func configDirPath() -> String {
        let home = FileManager.default.homeDirectoryForCurrentUser.path
        return "\(home)/.config/vnchkey"
    }

    public func macrosFilePath() -> String {
        return "\(configDirPath())/macros.conf"
    }

    public func dictionaryFilePath() -> String {
        return "\(configDirPath())/dictionary.conf"
    }

    public func habitLogFilePath() -> String {
        return "\(configDirPath())/vnchkey-habit.log"
    }

    public func ensureDefaultConfigFiles() {
        let fm = FileManager.default
        let dir = configDirPath()
        if !fm.fileExists(atPath: dir) {
            try? fm.createDirectory(atPath: dir, withIntermediateDirectories: true)
        }

        let macroFile = macrosFilePath()
        if !fm.fileExists(atPath: macroFile) {
            let defaultMacros = """
            # Bảng Gõ Tắt (Macros) mặc định của vnchKey
            # Cú pháp: viết_tắt=cụm_từ_đầy_đủ
            # Hỗ trợ biến động: $DATE, $TIME, $YEAR, $NOW, $DATETIME, $WEEKDAY, $CLIPBOARD
            # Bạn có thể tự do thêm, sửa hoặc xóa bất kỳ dòng nào dưới đây.
            bvi=bệnh viện
            cbi=chuẩn bị
            ck=chuyển khoản
            cntt=Công Nghệ Thông Tin
            cso=cuộc sống
            cv=công việc
            cx=cũng
            dc=được
            hn=hôm nay
            hp=Hạnh Phúc
            idk=tui hông biết
            kbi=không biết
            kd=Kinh Doanh
            ko=không
            kt=kinh tế
            mb=Miền Bắc
            mn=Miền Nam
            mng=mọi người
            mst=mã số thuế
            mt=Miền Tây
            ng=người
            nk=nhập khẩu
            nt=nhắn tin
            nv=Người Việt
            sg=Sài Gòn
            sdt=số điện thoại
            stk=số tài khoản
            td=Tự Do
            tn=tin nhắn
            tvi=Tiếng Việt
            vc=vợ chồng
            vn=Việt Nam
            xk=xuất khẩu
            xl=xin lỗi
            """
            try? defaultMacros.write(toFile: macroFile, atomically: true, encoding: .utf8)
        }

        let dictFile = dictionaryFilePath()
        if !fm.fileExists(atPath: dictFile) {
            let defaultDict = """
            # Từ Điển Cá Nhân (Custom English / Bypass Words)
            # Mỗi từ trên 1 dòng. Khi gõ các từ này, vnchKey sẽ giữ nguyên Tiếng Anh.
            macbook
            xcode
            swift
            github
            terminal
            """
            try? defaultDict.write(toFile: dictFile, atomically: true, encoding: .utf8)
        }

        reloadMacrosAndDictionary()
    }

    /// Đọc danh sách các cặp Gõ Tắt (viết_tắt, cụm_từ) từ macros.conf
    public func readMacrosList() -> [(String, String)] {
        ensureDefaultConfigFiles()
        guard let content = try? String(contentsOfFile: macrosFilePath(), encoding: .utf8) else {
            return []
        }
        var result: [(String, String)] = []
        for line in content.components(separatedBy: .newlines) {
            let trimmed = line.trimmingCharacters(in: .whitespaces)
            if trimmed.isEmpty || trimmed.hasPrefix("#") { continue }
            if let eqRange = trimmed.range(of: "=") {
                let trigger = String(trimmed[..<eqRange.lowerBound]).trimmingCharacters(in: .whitespaces)
                let expansion = String(trimmed[eqRange.upperBound...]).trimmingCharacters(in: .whitespaces)
                if !trigger.isEmpty && !expansion.isEmpty {
                    result.append((trigger, expansion))
                }
            }
        }
        return result
    }

    /// Lưu danh sách Gõ Tắt vào macros.conf và nạp lại vào Engine
    public func saveMacrosList(_ list: [(String, String)]) {
        var lines: [String] = [
            "# Bảng Gõ Tắt (Macros) của vnchKey",
            "# Cú pháp: viết_tắt=cụm_từ_đầy_đủ",
            "# Hỗ trợ biến động: $DATE, $TIME, $YEAR, $NOW, $DATETIME"
        ]
        var seen = Set<String>()
        for (k, v) in list {
            let key = k.trimmingCharacters(in: .whitespaces)
            let val = v.trimmingCharacters(in: .whitespaces)
            let norm = key.lowercased()
            if !norm.isEmpty && !val.isEmpty && !seen.contains(norm) {
                seen.insert(norm)
                lines.append("\(key)=\(val)")
            }
        }
        let output = lines.joined(separator: "\n") + "\n"
        try? output.write(toFile: macrosFilePath(), atomically: true, encoding: .utf8)
        reloadMacrosAndDictionary()
    }

    /// Thêm hoặc cập nhật 1 mục Gõ Tắt rồi nạp lại ngay lập tức
    public func addOrUpdateMacro(trigger: String, expansion: String) {
        let cleanTrigger = trigger.trimmingCharacters(in: .whitespaces)
        let cleanExpansion = expansion.trimmingCharacters(in: .whitespaces)
        guard !cleanTrigger.isEmpty, !cleanExpansion.isEmpty else { return }

        var list = readMacrosList()
        if let idx = list.firstIndex(where: { $0.0.lowercased() == cleanTrigger.lowercased() }) {
            list[idx] = (cleanTrigger, cleanExpansion)
        } else {
            list.append((cleanTrigger, cleanExpansion))
        }
        saveMacrosList(list)
    }

    /// Xoá 1 mục Gõ Tắt theo từ viết tắt
    public func removeMacro(trigger: String) {
        let norm = trigger.trimmingCharacters(in: .whitespaces).lowercased()
        let list = readMacrosList().filter { $0.0.lowercased() != norm }
        saveMacrosList(list)
    }

    /// Đọc danh sách các từ trong Từ Điển Cá Nhân (dictionary.conf)
    public func readDictionaryWords() -> [String] {
        ensureDefaultConfigFiles()
        guard let content = try? String(contentsOfFile: dictionaryFilePath(), encoding: .utf8) else {
            return []
        }
        var words: [String] = []
        for line in content.components(separatedBy: .newlines) {
            let trimmed = line.trimmingCharacters(in: .whitespaces)
            if !trimmed.isEmpty && !trimmed.hasPrefix("#") {
                words.append(trimmed)
            }
        }
        return words
    }

    /// Lưu danh sách Từ Điển Cá Nhân vào dictionary.conf và nạp lại vào Engine
    public func saveDictionaryWords(_ words: [String]) {
        var lines: [String] = [
            "# Từ Điển Cá Nhân (Custom English / Bypass Words)",
            "# Mỗi từ trên 1 dòng. Khi gõ các từ này, vnchKey sẽ giữ nguyên Tiếng Anh."
        ]
        var seen = Set<String>()
        for w in words {
            let clean = w.trimmingCharacters(in: .whitespaces)
            let norm = clean.lowercased()
            if !norm.isEmpty && !seen.contains(norm) {
                seen.insert(norm)
                lines.append(clean)
            }
        }
        let output = lines.joined(separator: "\n") + "\n"
        try? output.write(toFile: dictionaryFilePath(), atomically: true, encoding: .utf8)
        reloadMacrosAndDictionary()
    }

    /// Thêm 1 từ mới vào Từ Điển Cá Nhân rồi nạp lại ngay lập tức
    public func addDictionaryWord(_ word: String) {
        let clean = word.trimmingCharacters(in: .whitespaces)
        guard !clean.isEmpty else { return }
        var words = readDictionaryWords()
        if !words.contains(where: { $0.lowercased() == clean.lowercased() }) {
            words.append(clean)
            saveDictionaryWords(words)
        }
    }

    /// Xoá 1 từ khỏi Từ Điển Cá Nhân
    public func removeDictionaryWord(_ word: String) {
        let norm = word.trimmingCharacters(in: .whitespaces).lowercased()
        let words = readDictionaryWords().filter { $0.lowercased() != norm }
        saveDictionaryWords(words)
        unlearnWord(norm)
    }

    public func reloadMacrosAndDictionary() {
        guard let engine = self.engine else { return }
        let macroPath = macrosFilePath()
        let dictPath = dictionaryFilePath()
        macroPath.withCString { ptr in
            fcitx5_vnchkey_load_macros(engine, ptr)
        }
        dictPath.withCString { ptr in
            fcitx5_vnchkey_load_dictionary(engine, ptr)
        }
    }

    // MARK: - Các hàm Cấu Hình Engine (Getters / Setters)

    public func setMethod(_ method: UInt32) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_method(engine, method)
            fcitx5_vnchkey_reset(engine)
        }
    }

    public func getMethod() -> UInt32 {
        guard let engine = self.engine else { return 0 }
        return fcitx5_vnchkey_get_method(engine)
    }

    public func setSpellCheck(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_spell_check(engine, enabled)
        }
    }

    public func getSpellCheck() -> Bool {
        guard let engine = self.engine else { return true }
        return fcitx5_vnchkey_get_spell_check(engine)
    }

    public func setAutoRestore(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_auto_restore(engine, enabled)
        }
    }

    public func getAutoRestore() -> Bool {
        guard let engine = self.engine else { return true }
        return fcitx5_vnchkey_get_auto_restore(engine)
    }

    public func setMacroEnabled(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_macro_enabled(engine, enabled)
        }
    }

    public func getMacroEnabled() -> Bool {
        guard let engine = self.engine else { return true }
        return fcitx5_vnchkey_get_macro_enabled(engine)
    }

    public func setDictionaryEnabled(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_dictionary_enabled(engine, enabled)
        }
    }

    public func getDictionaryEnabled() -> Bool {
        guard let engine = self.engine else { return true }
        return fcitx5_vnchkey_get_dictionary_enabled(engine)
    }

    public func setToneStyle(_ style: UInt32) { // 0: Modern (oà, uý), 1: Classic (hòa, ủy)
        if let engine = self.engine {
            fcitx5_vnchkey_set_tone_style(engine, style)
        }
    }

    public func getToneStyle() -> UInt32 {
        guard let engine = self.engine else { return 0 }
        return fcitx5_vnchkey_get_tone_style(engine)
    }

    public func setCharset(_ charset: UInt32) { // 0: Unicode NFC, 1: Composite NFD
        if let engine = self.engine {
            fcitx5_vnchkey_set_charset(engine, charset)
        }
    }

    public func setBracketTransform(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_bracket_transform(engine, enabled)
        }
    }

    public func setInitialCaseAnchor(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_initial_case_anchor(engine, enabled)
        }
    }

    public func getInitialCaseAnchor() -> Bool {
        guard let engine = self.engine else { return false }
        return fcitx5_vnchkey_get_initial_case_anchor(engine)
    }

    public func setDeveloperMode(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_developer_mode(engine, enabled)
        }
    }

    public func getDeveloperMode() -> Bool {
        guard let engine = self.engine else { return true }
        return fcitx5_vnchkey_get_developer_mode(engine)
    }

    public func setAllowVietnameseInBacktick(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_allow_vietnamese_in_backtick(engine, enabled)
        }
    }

    public func getAllowVietnameseInBacktick() -> Bool {
        guard let engine = self.engine else { return false }
        return fcitx5_vnchkey_get_allow_vietnamese_in_backtick(engine)
    }

    public func setSentenceMomentum(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_sentence_momentum(engine, enabled)
        }
    }

    public func setAllowForeignConsonants(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_allow_foreign_consonants(engine, enabled)
        }
    }

    public func getSentenceMomentum() -> Bool {
        guard let engine = self.engine else { return false }
        return fcitx5_vnchkey_get_sentence_momentum(engine)
    }

    public func setMathContext(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_math_context(engine, enabled)
        }
    }

    public func getMathContext() -> Bool {
        guard let engine = self.engine else { return false }
        return fcitx5_vnchkey_get_math_context(engine)
    }

    public func setCollisionPrefersVietnamese(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_collision_prefers_vietnamese(engine, enabled)
        }
    }

    public func getCollisionPrefersVietnamese() -> Bool {
        guard let engine = self.engine else { return false }
        return fcitx5_vnchkey_get_collision_prefers_vietnamese(engine)
    }

    public func setFrequencyDisambiguation(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_frequency_disambiguation(engine, enabled)
        }
    }

    public func getFrequencyDisambiguation() -> Bool {
        guard let engine = self.engine else { return false }
        return fcitx5_vnchkey_get_frequency_disambiguation(engine)
    }

    private var autoCapitalizeEnabled = false

    public func setAutoCapitalize(_ enabled: Bool) {
        self.autoCapitalizeEnabled = enabled
        if let engine = self.engine {
            fcitx5_vnchkey_set_auto_capitalize(engine, enabled)
        }
    }

    public func setDebugLogging(_ enabled: Bool, customPath: String? = nil) {
        if let engine = self.engine {
            let trimmed = (customPath ?? UserDefaults.standard.string(forKey: "vnchkey.debugLogPath") ?? "")
                .trimmingCharacters(in: .whitespacesAndNewlines)
            let logPath = trimmed.isEmpty ? "\(NSHomeDirectory())/vnchkey-debug.log" : trimmed
            logPath.withCString { ptr in
                fcitx5_vnchkey_set_debug_logging(engine, enabled, ptr)
            }
        }
    }

    public func getAutoCapitalize() -> Bool {
        return self.autoCapitalizeEnabled
    }

    public func setUserVietnameseWords(_ wordsCsv: String) {
        if let engine = self.engine {
            wordsCsv.withCString { cstr in
                fcitx5_vnchkey_set_user_vietnamese_words(engine, cstr)
            }
        }
    }

    public func setW2U(_ mode: UInt32) { // 0: NonStart, 1: Always, 2: Disabled
        if let engine = self.engine {
            fcitx5_vnchkey_set_w2u(engine, mode)
        }
    }

    public func setIdleTimeout(_ ms: UInt64) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_idle_timeout(engine, ms)
        }
    }

    public func getIdleTimeout() -> UInt64 {
        guard let engine = self.engine else { return 0 }
        return fcitx5_vnchkey_get_idle_timeout(engine)
    }

    public func setQuickTelex(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_quick_telex(engine, enabled)
        }
    }

    public func setQuickStartConsonant(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_quick_start_consonant(engine, enabled)
        }
    }

    public func setQuickEndConsonant(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_quick_end_consonant(engine, enabled)
        }
    }

    public func setHabitLearningEnabled(_ enabled: Bool) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_habit_learning_enabled(engine, enabled)
        }
    }

    public func getHabitLearningEnabled() -> Bool {
        guard let engine = self.engine else { return true }
        return fcitx5_vnchkey_get_habit_learning_enabled(engine)
    }

    public func setHabitPromoteThreshold(_ threshold: UInt32) {
        if let engine = self.engine {
            fcitx5_vnchkey_set_habit_promote_threshold(engine, threshold)
        }
    }

    public func getHabitPromoteThreshold() -> UInt32 {
        guard let engine = self.engine else { return 4 }
        return fcitx5_vnchkey_get_habit_promote_threshold(engine)
    }

    public func unlearnWord(_ word: String) {
        guard let engine = self.engine else { return }
        word.withCString { ptr in
            fcitx5_vnchkey_unlearn_word(engine, ptr)
        }
    }

    public func flipWord() -> Bool {
        guard let engine = self.engine else { return false }
        var backspaces: Int = 0
        var outCommit: UnsafeMutablePointer<CChar>? = nil
        if fcitx5_vnchkey_flip_word(engine, &backspaces, &outCommit) == 1 {
            emitOutput(backspaces: backspaces, commitPtr: outCommit, clearSelection: false)
            return true
        }
        return false
    }

    public func cycleWordCase() -> Bool {
        guard let engine = self.engine else { return false }
        var backspaces: Int = 0
        var outCommit: UnsafeMutablePointer<CChar>? = nil
        if fcitx5_vnchkey_cycle_word_case(engine, &backspaces, &outCommit) == 1 {
            emitOutput(backspaces: backspaces, commitPtr: outCommit, clearSelection: false)
            return true
        }
        return false
    }

    public func resetEngine() {
        caretBack = 0
        if let engine = self.engine {
            fcitx5_vnchkey_reset(engine)
        }
    }

    // MARK: - Quản lý Quyền Accessibility & CGEventTap

    public func checkAccessibilityPermission(prompt: Bool = false) -> Bool {
        let options: NSDictionary = [kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String: prompt]
        return AXIsProcessTrustedWithOptions(options)
    }

    public func start() -> Bool {
        // Chỉ khởi tạo event tap nếu hệ thống đã xác nhận có quyền (không tự động popup ở đây)
        guard checkAccessibilityPermission(prompt: false) else {
            return false
        }

        let eventMask = (1 << CGEventType.keyDown.rawValue) |
                        (1 << CGEventType.flagsChanged.rawValue) |
                        (1 << CGEventType.leftMouseDown.rawValue) |
                        (1 << CGEventType.rightMouseDown.rawValue)

        let observer = UnsafeMutableRawPointer(Unmanaged.passUnretained(self).toOpaque())

        self.eventTap = CGEvent.tapCreate(
            tap: .cgSessionEventTap,
            place: .headInsertEventTap,
            options: .defaultTap,
            eventsOfInterest: CGEventMask(eventMask),
            callback: { (proxy, type, event, refcon) -> Unmanaged<CGEvent>? in
                guard let refcon = refcon else { return Unmanaged.passRetained(event) }
                let manager = Unmanaged<KeyTapManager>.fromOpaque(refcon).takeUnretainedValue()

                // Phục hồi tự động khi macOS ngắt tap do quá tải hoặc timeout
                if type == .tapDisabledByTimeout || type == .tapDisabledByUserInput {
                    if let tap = manager.eventTap {
                        CGEvent.tapEnable(tap: tap, enable: true)
                    }
                    return Unmanaged.passRetained(event)
                }

                // Khi click chuột ở vị trí mới, reset lại trạng thái từ đang gõ
                if type == .leftMouseDown || type == .rightMouseDown {
                    manager.resetEngine()
                    return Unmanaged.passRetained(event)
                }

                return manager.handleKeyEvent(proxy: proxy, type: type, event: event)
            },
            userInfo: observer
        )

        guard let tap = self.eventTap else {
            print("❌ [vnchKey] Không thể khởi tạo CGEventTap.")
            return false
        }

        self.runLoopSource = CFMachPortCreateRunLoopSource(kCFAllocatorDefault, tap, 0)
        CFRunLoopAddSource(CFRunLoopGetMain(), self.runLoopSource, .commonModes)
        CGEvent.tapEnable(tap: tap, enable: true)
        print("✅ [vnchKey] Hook bàn phím CGEventTap đã hoạt động.")
        return true
    }

    public func stop() {
        if let tap = self.eventTap {
            CGEvent.tapEnable(tap: tap, enable: false)
            if let src = self.runLoopSource {
                CFRunLoopRemoveSource(CFRunLoopGetMain(), src, .commonModes)
            }
            self.eventTap = nil
            self.runLoopSource = nil
        }
    }

    public func startRecordingShortcut() {
        recordedModifiersPeak = []
        isRecordingShortcut = true
    }

    public func stopRecordingShortcut() {
        isRecordingShortcut = false
        recordedModifiersPeak = []
    }

    private func handleFlagsChanged(event: CGEvent) {
        let flags = event.flags
        let ctrl = flags.contains(.maskControl)
        let shift = flags.contains(.maskShift)
        let cmd = flags.contains(.maskCommand)
        let opt = flags.contains(.maskAlternate)

        // Nếu đang ở chế độ "Thu phím tắt trực tiếp":
        // Cho phép người dùng nhấn tổ hợp chỉ gồm >= 2 phím Modifier (ví dụ Ctrl+Shift, Cmd+Option...) rồi thả ra!
        if isRecordingShortcut {
            if ctrl  { recordedModifiersPeak.insert(.maskControl) }
            if shift { recordedModifiersPeak.insert(.maskShift) }
            if cmd   { recordedModifiersPeak.insert(.maskCommand) }
            if opt   { recordedModifiersPeak.insert(.maskAlternate) }

            if !ctrl && !shift && !cmd && !opt {
                let pCtrl  = recordedModifiersPeak.contains(.maskControl)
                let pShift = recordedModifiersPeak.contains(.maskShift)
                let pCmd   = recordedModifiersPeak.contains(.maskCommand)
                let pOpt   = recordedModifiersPeak.contains(.maskAlternate)
                let modCount = [pCtrl, pShift, pCmd, pOpt].filter { $0 }.count

                if modCount >= 2 {
                    let newSc = CustomToggleShortcut(
                        useControl: pCtrl,
                        useOption: pOpt,
                        useShift: pShift,
                        useCommand: pCmd,
                        keyCode: -1,
                        keyDisplay: "",
                        isEnabled: true
                    )
                    isRecordingShortcut = false
                    recordedModifiersPeak = []
                    customShortcut = newSc
                    DispatchQueue.main.async { [weak self] in
                        self?.onShortcutRecorded?(newSc)
                    }
                    return
                }
                recordedModifiersPeak = []
            }
            return
        }

        guard customShortcut.isEnabled, customShortcut.isModifierOnly, customShortcut.hasAnyModifier else {
            modifierChordArmed = false
            otherKeyPressedDuringChord = false
            return
        }

        let targetArmed = (ctrl == customShortcut.useControl) &&
                          (shift == customShortcut.useShift) &&
                          (cmd == customShortcut.useCommand) &&
                          (opt == customShortcut.useOption)

        if targetArmed {
            modifierChordArmed = true
        } else {
            // Khi tất cả các phím modifier được thả ra hoàn toàn sau khi đã nhấn đúng tổ hợp mục tiêu
            if !ctrl && !shift && !cmd && !opt {
                if modifierChordArmed && !otherKeyPressedDuringChord {
                    isEnabled.toggle()
                    DispatchQueue.main.async { [weak self] in
                        self?.onToggleEnabledByShortcut?()
                    }
                }
                modifierChordArmed = false
                otherKeyPressedDuringChord = false
            }
        }
    }

    private func matchesKeyDownToggleShortcut(keyCode: Int64, flags: CGEventFlags) -> Bool {
        guard customShortcut.isEnabled, !customShortcut.isModifierOnly else {
            return false
        }
        let ctrl = flags.contains(.maskControl)
        let shift = flags.contains(.maskShift)
        let cmd = flags.contains(.maskCommand)
        let opt = flags.contains(.maskAlternate)

        return keyCode == customShortcut.keyCode &&
               ctrl == customShortcut.useControl &&
               shift == customShortcut.useShift &&
               cmd == customShortcut.useCommand &&
               opt == customShortcut.useOption
    }

    private func handleKeyEvent(proxy: CGEventTapProxy, type: CGEventType, event: CGEvent) -> Unmanaged<CGEvent>? {
        // QUAN TRỌNG: Bỏ qua các phím giả lập do chính vnchKey vừa phát ra!
        // Điều này ngăn chặn lỗi gõ VNI dau61 -> dâấ do phím Backspace/Unicode bị bắt lại vào Engine.
        if event.getIntegerValueField(.eventSourceUserData) == VNCHKEY_SYNTHETIC_TAG {
            return Unmanaged.passRetained(event)
        }

        if type == .flagsChanged {
            handleFlagsChanged(event: event)
            return Unmanaged.passRetained(event)
        }

        let flags = event.flags
        let keyCode = event.getIntegerValueField(.keyboardEventKeycode)

        // Nếu người dùng đang bấm nút "Thu phím tắt mới..." trên Bảng Điều Khiển
        if isRecordingShortcut {
            // Bấm Esc một mình sẽ huỷ thu phím tắt
            let ctrl = flags.contains(.maskControl)
            let shift = flags.contains(.maskShift)
            let cmd = flags.contains(.maskCommand)
            let opt = flags.contains(.maskAlternate)

            if keyCode == 53 && !ctrl && !shift && !cmd && !opt {
                stopRecordingShortcut()
                DispatchQueue.main.async { [weak self] in
                    guard let self = self else { return }
                    self.onShortcutRecorded?(self.customShortcut)
                }
                return nil
            }

            // Yêu cầu có ít nhất 1 phím Modifier (hoặc phím F1..F12) để không chặn phím gõ chữ bình thường
            let isFunctionKey = [122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111].contains(keyCode)
            if ctrl || shift || cmd || opt || isFunctionKey {
                var length: Int = 0
                var chars = [UniChar](repeating: 0, count: 4)
                event.keyboardGetUnicodeString(maxStringLength: 4, actualStringLength: &length, unicodeString: &chars)
                let fallback = (length > 0 && UnicodeScalar(chars[0]) != nil) ? String(UnicodeScalar(chars[0])!) : nil
                let disp = CustomToggleShortcut.keyName(for: keyCode, fallbackChar: fallback)

                let newSc = CustomToggleShortcut(
                    useControl: ctrl,
                    useOption: opt,
                    useShift: shift,
                    useCommand: cmd,
                    keyCode: keyCode,
                    keyDisplay: disp,
                    isEnabled: true
                )
                stopRecordingShortcut()
                customShortcut = newSc
                DispatchQueue.main.async { [weak self] in
                    self?.onShortcutRecorded?(newSc)
                }
                return nil
            }
            return nil
        }

        // Nếu có phím thường được bấm trong lúc đang giữ tổ hợp modifier, huỷ kích hoạt chord
        if modifierChordArmed {
            otherKeyPressedDuringChord = true
        }

        // Kiểm tra phím tắt Bật/Tắt nhanh dạng tổ hợp có phím ký tự
        if matchesKeyDownToggleShortcut(keyCode: keyCode, flags: flags) {
            isEnabled.toggle()
            DispatchQueue.main.async { [weak self] in
                self?.onToggleEnabledByShortcut?()
            }
            return nil // Chặn tổ hợp phím tắt không cho truyền xuống ứng dụng đang mở
        }

        guard isEnabled, let engine = self.engine else {
            return Unmanaged.passRetained(event)
        }

        // Bỏ qua nếu đang bấm các phím tổ hợp Command, Control hoặc Option
        // Ngoại lệ: Cho phép tổ hợp Đảo từ (Ctrl+Shift+Z hoặc custom flip shortcut)
        let isCtrl = flags.contains(.maskControl)
        let isShift = flags.contains(.maskShift)
        let isCmd = flags.contains(.maskCommand)
        let isOpt = flags.contains(.maskAlternate)

        // Hỗ trợ đảo từ bằng Ctrl+Shift+Z (không đụng chạm Cmd+Shift+Z Redo của macOS,
        // và chỉ kích hoạt khi trong bộ đệm thực sự đang có từ gõ dở!)
        if isCtrl && isShift && !isCmd && !isOpt && keyCode == 6 { // 6 = 'Z'
            if fcitx5_vnchkey_has_active_word(engine) && flipWord() {
                return nil
            }
            resetEngine()
            return Unmanaged.passRetained(event)
        }

        // Hỗ trợ Chuyển đổi HOA / thường theo cấu hình phím tắt khi đang có từ gõ dở
        let caseShortcut = UserDefaults.standard.string(forKey: "vnchkey.case_converter_shortcut") ?? "Ctrl+Shift+U"
        let caseTriggered: Bool = {
            switch caseShortcut {
            case "Ctrl+Shift+C": return isCtrl && isShift && !isCmd && !isOpt && keyCode == 8
            case "Alt+C": return !isCtrl && !isShift && !isCmd && isOpt && keyCode == 8
            case "Ctrl+Alt+U": return isCtrl && !isShift && !isCmd && isOpt && keyCode == 32
            case "Disabled": return false
            default: return isCtrl && isShift && !isCmd && !isOpt && keyCode == 32 // Ctrl+Shift+U
            }
        }()
        if caseTriggered {
            if fcitx5_vnchkey_has_active_word(engine) && cycleWordCase() {
                return nil
            }
            resetEngine()
            return Unmanaged.passRetained(event)
        }

        if isCmd || isCtrl || isOpt {
            resetEngine()
            return Unmanaged.passRetained(event)
        }

        // Xử lý phím điều hướng khác (Up, Down, Home, End, PageUp, PageDown, Tab, Return/Enter): Reset từ đang gõ
        if [125, 126, 115, 119, 116, 121, 48, 36, 76].contains(keyCode) {
            caretBack = 0
            resetEngine()
            return Unmanaged.passRetained(event)
        }

                // Xử lý phím Escape (kVK_Escape = 53): hoàn nguyên từ thô về Dokey style
        if keyCode == 53 {
            if escRestoreEnabled {
                var backspaces: Int = 0
                var outCommit: UnsafeMutablePointer<CChar>? = nil
                if fcitx5_vnchkey_undo_escape(engine, &backspaces, &outCommit) == 1 {
                    emitOutput(backspaces: backspaces, commitPtr: outCommit, clearSelection: false)
                    return nil
                }
            }
            resetEngine()
            return Unmanaged.passRetained(event)
        }

        // Xử lý phím Delete/Backspace (kVK_Delete = 51)
        if keyCode == 51 {
            if caretBack > 0 {
                caretBack = 0
                fcitx5_vnchkey_reset(engine)
                return Unmanaged.passRetained(event)
            }
            var backspaces: Int = 0
            var outCommit: UnsafeMutablePointer<CChar>? = nil
            if fcitx5_vnchkey_undo_macro(engine, &backspaces, &outCommit) == 1 {
                emitOutput(backspaces: backspaces, commitPtr: outCommit, clearSelection: false)
                return nil
            }
            fcitx5_vnchkey_handle_backspace(engine)
            return Unmanaged.passRetained(event)
        }

        // Lấy ký tự Unicode từ sự kiện phím vật lý
        var length: Int = 0
        var chars = [UniChar](repeating: 0, count: 4)
        event.keyboardGetUnicodeString(maxStringLength: 4, actualStringLength: &length, unicodeString: &chars)

        // Track Left (123) / Right (124) arrow keys for LabanKey-style caret editing
        if keyCode == 123 || keyCode == 124 {
            let mods = event.flags.intersection([.maskShift, .maskCommand, .maskControl, .maskAlternate])
            let isComposing = fcitx5_vnchkey_has_active_word(engine)
            if mods.isEmpty && !isComposing {
                if keyCode == 123 {
                    caretBack += 1
                } else {
                    caretBack = max(0, caretBack - 1)
                }
            } else {
                caretBack = 0
                fcitx5_vnchkey_reset(engine)
            }
            return Unmanaged.passRetained(event)
        }

        guard length > 0, let scalar = UnicodeScalar(chars[0]) else {
            return Unmanaged.passRetained(event)
        }

        if caretBack > 0 {
            var editBs: Int = 0
            var editFwd: Int = 0
            var editCommit: UnsafeMutablePointer<CChar>? = nil
            var newCaretBack: Int = 0
            if fcitx5_vnchkey_edit_at_caret(
                engine,
                caretBack,
                scalar.value,
                &editBs,
                &editFwd,
                &editCommit,
                &newCaretBack
            ) {
                caretBack = newCaretBack
                if editFwd > 0 {
                    for _ in 0..<editFwd {
                        postVirtualKey(src: eventSource, keyCode: 117) // Forward Delete
                    }
                }
                emitOutput(backspaces: editBs, commitPtr: editCommit, clearSelection: false)
                return nil
            }
            caretBack = 0
            fcitx5_vnchkey_reset(engine)
        } else if !fcitx5_vnchkey_has_active_word(engine) {
            if let (beforeCaret, afterCaret) = Self.readAXSurroundingText() {
                var editBs: Int = 0
                var editFwd: Int = 0
                var editCommit: UnsafeMutablePointer<CChar>? = nil
                let matched = beforeCaret.withCString { beforePtr in
                    afterCaret.withCString { afterPtr in
                        fcitx5_vnchkey_edit_at_surrounding_text(
                            engine,
                            beforePtr,
                            afterPtr,
                            scalar.value,
                            &editBs,
                            &editFwd,
                            &editCommit
                        )
                    }
                }
                if matched {
                    if editFwd > 0 {
                        for _ in 0..<editFwd {
                            postVirtualKey(src: eventSource, keyCode: 117) // Forward Delete
                        }
                    }
                    emitOutput(backspaces: editBs, commitPtr: editCommit, clearSelection: false)
                    return nil
                }
            }
        }

        var backspaces: Int = 0
        var outCommit: UnsafeMutablePointer<CChar>? = nil
        let timestamp = Date().timeIntervalSince1970 * 1000.0

        let ch = Character(scalar)
        if !ch.isLetter && !ch.isNumber {
            if let clip = NSPasteboard.general.string(forType: .string) {
                let capped = clip.count > 2048 ? String(clip.prefix(2048)) : clip
                capped.withCString { cstr in
                    fcitx5_vnchkey_set_clipboard_text(engine, cstr)
                }
            } else {
                fcitx5_vnchkey_set_clipboard_text(engine, "")
            }
        }

        let handled = fcitx5_vnchkey_process_key(
            engine,
            scalar.value,
            timestamp,
            &backspaces,
            &outCommit
        )

        if isTracingEnabled {
            let state = inspectState()
            traceLog.append("[key=0x\(String(scalar.value, radix: 16))] \(state)")
            if traceLog.count > 200 {
                traceLog.removeFirst(traceLog.count - 200)
            }
        }

        if handled == 1 {
            emitOutput(backspaces: backspaces, commitPtr: outCommit)
            return nil // Chặn phím gốc
        }

        return Unmanaged.passRetained(event)
    }

    var isTracingEnabled: Bool = false
    private var traceLog: [String] = []

    func getTraceLog() -> String {
        return traceLog.joined(separator: "\n")
    }

    func clearTraceLog() {
        traceLog.removeAll()
    }

    func getStatsSummary() -> String {
        guard let engine = engine else { return "Thống kê: Engine chưa sẵn sàng" }
        var words: UInt64 = 0
        var enRestored: UInt64 = 0
        var macros: UInt64 = 0
        var saved: UInt64 = 0
        fcitx5_vnchkey_get_stats(engine, &words, &enRestored, &macros, &saved)
        return "Từ đã gõ: \(words) | Khôi phục EN: \(enRestored) | Macro: \(macros) | Phím tiết kiệm: \(saved)"
    }

    func inspectState() -> String {
        guard let engine = engine, let ptr = fcitx5_vnchkey_inspect_state(engine) else {
            return "Engine not initialized"
        }
        let str = String(cString: ptr)
        fcitx5_vnchkey_free_string(ptr)
        return str
    }

    private func emitOutput(backspaces: Int, commitPtr: UnsafeMutablePointer<CChar>?, clearSelection: Bool = true) {
        let commitStr: String
        if let commitPtr = commitPtr {
            commitStr = String(cString: commitPtr)
            fcitx5_vnchkey_free_string(commitPtr)
        } else {
            commitStr = ""
        }

        let frontBundleID = NSWorkspace.shared.frontmostApplication?.bundleIdentifier
        if AXTextInjector.shouldUseAX(for: frontBundleID) {
            if axInjector.injectReplacement(backspaces: backspaces, commitText: commitStr) {
                return
            }
        } else {
            axInjector.resetCache()
        }

        let src = eventSource
        let isBrowser = Self.browserBundleIDs.contains(frontBundleID ?? "")

        // 1. Giả lập phím Backspace để xóa ký tự cũ
        if backspaces > 0 {
            // Chrome/Browser Omnibox inline-autocomplete selects the suggested suffix;
            // the first Backspace only clears that selection (causing "ọp" -> "oọp").
            if clearSelection && isBrowser && Self.focusedElementHasSelection() {
                postVirtualKey(src: src, keyCode: 51)
            }
            for _ in 0..<backspaces {
                postVirtualKey(src: src, keyCode: 51) // 51 = macOS Backspace
            }
            if isBrowser && !commitStr.isEmpty {
                usleep(1500)
            }
        }

        // 2. Chèn chuỗi commit mới (hỗ trợ đặt con trỏ tại {cursor} hoặc $|)
        if !commitStr.isEmpty {
            var textToInsert = commitStr
            var moveLeftCount = 0
            if let range = textToInsert.range(of: "{cursor}") {
                moveLeftCount = textToInsert[range.upperBound...].count
                textToInsert.removeSubrange(range)
            } else if let range = textToInsert.range(of: "$|") {
                moveLeftCount = textToInsert[range.upperBound...].count
                textToInsert.removeSubrange(range)
            }
            if !textToInsert.isEmpty {
                postUnicodeString(src: src, string: textToInsert)
            }
            if moveLeftCount > 0 {
                for _ in 0..<moveLeftCount {
                    postVirtualKey(src: src, keyCode: 123) // 123 = macOS Left Arrow
                }
            }
        }
    }

    private static let browserBundleIDs: Set<String> = [
        "com.google.Chrome",
        "org.chromium.Chromium",
        "com.brave.Browser",
        "com.microsoft.edgemac",
        "org.mozilla.firefox",
        "com.apple.Safari",
        "company.thebrowser.Browser",
        "com.operasoftware.Opera",
        "com.vivaldi.Vivaldi",
    ]

    private static func focusedElementHasSelection() -> Bool {
        let systemWide = AXUIElementCreateSystemWide()
        var focusedRef: CFTypeRef?
        guard AXUIElementCopyAttributeValue(systemWide, kAXFocusedUIElementAttribute as CFString, &focusedRef) == .success,
              let focused = focusedRef else {
            return false
        }
        var rangeRef: CFTypeRef?
        guard AXUIElementCopyAttributeValue(focused as! AXUIElement, kAXSelectedTextRangeAttribute as CFString, &rangeRef) == .success,
              let ref = rangeRef else {
            return false
        }
        var range = CFRange(location: 0, length: 0)
        guard AXValueGetValue(ref as! AXValue, .cfRange, &range) else {
            return false
        }
        return range.length > 0
    }

    private func postVirtualKey(src: CGEventSource?, keyCode: CGKeyCode) {
        if let down = CGEvent(keyboardEventSource: src, virtualKey: keyCode, keyDown: true),
           let up = CGEvent(keyboardEventSource: src, virtualKey: keyCode, keyDown: false) {
            down.setIntegerValueField(.eventSourceUserData, value: VNCHKEY_SYNTHETIC_TAG)
            up.setIntegerValueField(.eventSourceUserData, value: VNCHKEY_SYNTHETIC_TAG)
            down.post(tap: .cghidEventTap)
            up.post(tap: .cghidEventTap)
        }
    }

    private func postUnicodeString(src: CGEventSource?, string: String) {
        let utf16 = Array(string.utf16)
        if let down = CGEvent(keyboardEventSource: src, virtualKey: 0, keyDown: true),
           let up = CGEvent(keyboardEventSource: src, virtualKey: 0, keyDown: false) {
            down.setIntegerValueField(.eventSourceUserData, value: VNCHKEY_SYNTHETIC_TAG)
            up.setIntegerValueField(.eventSourceUserData, value: VNCHKEY_SYNTHETIC_TAG)
            down.keyboardSetUnicodeString(stringLength: utf16.count, unicodeString: utf16)
            up.keyboardSetUnicodeString(stringLength: utf16.count, unicodeString: utf16)
            down.post(tap: .cghidEventTap)
            up.post(tap: .cghidEventTap)
        }
    }

    private static func readAXSurroundingText() -> (String, String)? {
        let systemWide = AXUIElementCreateSystemWide()
        var focusedObj: CFTypeRef?
        guard AXUIElementCopyAttributeValue(systemWide, kAXFocusedUIElementAttribute as CFString, &focusedObj) == .success,
              let focused = focusedObj else {
            return nil
        }
        let element = focused as! AXUIElement
        var rangeObj: CFTypeRef?
        guard AXUIElementCopyAttributeValue(element, kAXSelectedTextRangeAttribute as CFString, &rangeObj) == .success,
              let rangeVal = rangeObj else {
            return nil
        }
        var cfRange = CFRange(location: 0, length: 0)
        guard AXValueGetValue(rangeVal as! AXValue, .cfRange, &cfRange), cfRange.length == 0 else {
            return nil
        }
        var valueObj: CFTypeRef?
        guard AXUIElementCopyAttributeValue(element, kAXValueAttribute as CFString, &valueObj) == .success,
              let text = valueObj as? String else {
            return nil
        }
        let utf16 = text.utf16
        let loc = max(0, min(cfRange.location, utf16.count))
        let startLoc = max(0, loc - 32)
        let endLoc = min(utf16.count, loc + 32)
        guard let startIdx = utf16.index(utf16.startIndex, offsetBy: startLoc, limitedBy: utf16.endIndex),
              let caretIdx = utf16.index(utf16.startIndex, offsetBy: loc, limitedBy: utf16.endIndex),
              let endIdx = utf16.index(utf16.startIndex, offsetBy: endLoc, limitedBy: utf16.endIndex),
              let before = String(utf16[startIdx..<caretIdx]),
              let after = String(utf16[caretIdx..<endIdx]) else {
            return nil
        }
        return (before, after)
    }
}
