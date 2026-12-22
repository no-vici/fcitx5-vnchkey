#pragma once

#include <fcitx/addonfactory.h>
#include <fcitx/addoninstance.h>
#include <fcitx/addonmanager.h>
#include <fcitx/inputmethodengine.h>
#include <fcitx/inputcontext.h>
#include <fcitx/inputpanel.h>
#include <fcitx/text.h>
#include <fcitx/event.h>
#include <fcitx/action.h>
#include <fcitx/menu.h>
#include <fcitx/statusarea.h>
#include <fcitx/instance.h>
#include <fcitx/userinterfacemanager.h>
#include <fcitx-utils/signals.h>
#include <fcitx-utils/textformatflags.h>
#include <fcitx/candidatelist.h>
#include <fcitx-utils/event.h>
#if __has_include(<fcitx-utils/eventloopinterface.h>)
#include <fcitx-utils/eventloopinterface.h>
#endif
#include <cstdint>
#include <cstddef>
#include <chrono>
#include <string>
#include <vector>
#include <unordered_map>
#include <memory>

// C-ABI declarations exported from Rust (crates/fcitx5-vnchkey-ffi)
extern "C" {
    void* fcitx5_vnchkey_init();
    void* fcitx5_vnchkey_init_with_method(uint32_t method);
    void fcitx5_vnchkey_free(void* ctx);
    int fcitx5_vnchkey_process_key(
        void* ctx,
        uint32_t key_char,
        double timestamp_ms,
        size_t* out_backspaces,
        char** out_commit
    );
    void fcitx5_vnchkey_reset(void* ctx);
    bool fcitx5_vnchkey_handle_backspace(void* ctx);
    bool fcitx5_vnchkey_edit_at_caret(void* ctx, size_t caret_back, uint32_t ch, size_t* out_backspaces, size_t* out_forward_deletes, char** out_commit, size_t* out_new_caret_back);
    bool fcitx5_vnchkey_edit_at_surrounding_text(void* ctx, const char* before_caret, const char* after_caret, uint32_t ch, size_t* out_backspaces, size_t* out_forward_deletes, char** out_commit);
    char* fcitx5_vnchkey_export_test_case(void* ctx);
    void fcitx5_vnchkey_load_macros(void* ctx, const char* path);
    void fcitx5_vnchkey_set_clipboard_text(void* ctx, const char* text);
    void fcitx5_vnchkey_load_dictionary(void* ctx, const char* path);
    char* fcitx5_vnchkey_inspect_state(const void* ctx);
    void fcitx5_vnchkey_free_string(char* s);
    void fcitx5_vnchkey_set_method(void* ctx, uint32_t method);
    uint32_t fcitx5_vnchkey_get_method(void* ctx);
    void fcitx5_vnchkey_set_auto_restore(void* ctx, bool enabled);
    bool fcitx5_vnchkey_get_auto_restore(void* ctx);
    void fcitx5_vnchkey_set_spell_check(void* ctx, bool enabled);
    bool fcitx5_vnchkey_get_spell_check(void* ctx);
    void fcitx5_vnchkey_set_dictionary_enabled(void* ctx, bool enabled);
    bool fcitx5_vnchkey_get_dictionary_enabled(void* ctx);
    void fcitx5_vnchkey_set_macro_enabled(void* ctx, bool enabled);
    bool fcitx5_vnchkey_get_macro_enabled(void* ctx);
    void fcitx5_vnchkey_set_bracket_transform(void* ctx, bool enabled);
    void fcitx5_vnchkey_set_quick_telex(void* ctx, bool enabled);
    void fcitx5_vnchkey_set_quick_start_consonant(void* ctx, bool enabled);
    void fcitx5_vnchkey_set_quick_end_consonant(void* ctx, bool enabled);
    void fcitx5_vnchkey_set_w2u(void* ctx, uint32_t mode);
    void fcitx5_vnchkey_set_tone_style(void* ctx, uint32_t style);
    void fcitx5_vnchkey_set_auto_capitalize(void* ctx, bool enabled);
    void fcitx5_vnchkey_set_auto_space_after_punctuation(void* ctx, bool enabled);
    bool fcitx5_vnchkey_get_auto_space_after_punctuation(const void* ctx);
    void fcitx5_vnchkey_set_user_vietnamese_words(void* ctx, const char* words_csv);
    void fcitx5_vnchkey_set_backspace_by_syllable(void* ctx, bool enabled);
    void fcitx5_vnchkey_set_macro_preview(void* ctx, bool enabled);
    uint32_t fcitx5_vnchkey_get_tone_style(void* ctx);
    void fcitx5_vnchkey_set_charset(void* ctx, uint32_t charset);
    void fcitx5_vnchkey_set_idle_timeout(void* ctx, uint64_t ms);
    uint64_t fcitx5_vnchkey_get_idle_timeout(void* ctx);
    void fcitx5_vnchkey_set_habit_learning_enabled(void* ctx, bool enabled);
    bool fcitx5_vnchkey_get_habit_learning_enabled(void* ctx);
    void fcitx5_vnchkey_set_habit_promote_threshold(void* ctx, uint32_t threshold);
    uint32_t fcitx5_vnchkey_get_habit_promote_threshold(void* ctx);
    void fcitx5_vnchkey_unlearn_word(void* ctx, const char* word);
    void fcitx5_vnchkey_set_initial_case_anchor(void* ctx, bool enabled);
    bool fcitx5_vnchkey_get_initial_case_anchor(void* ctx);
    void fcitx5_vnchkey_set_developer_mode(void* ctx, bool enabled);
    bool fcitx5_vnchkey_get_developer_mode(void* ctx);
    void fcitx5_vnchkey_set_allow_vietnamese_in_backtick(void* ctx, bool enabled);
    bool fcitx5_vnchkey_get_allow_vietnamese_in_backtick(const void* ctx);
    void fcitx5_vnchkey_set_sentence_momentum(void* ctx, bool enabled);
    void fcitx5_vnchkey_set_allow_foreign_consonants(void* ctx, bool enabled);
    bool fcitx5_vnchkey_get_sentence_momentum(const void* ctx);
    void fcitx5_vnchkey_set_math_context(void* ctx, bool enabled);
    bool fcitx5_vnchkey_get_math_context(const void* ctx);
    void fcitx5_vnchkey_set_collision_prefers_vietnamese(void* ctx, bool enabled);
    bool fcitx5_vnchkey_get_collision_prefers_vietnamese(const void* ctx);
    void fcitx5_vnchkey_set_frequency_disambiguation(void* ctx, bool enabled);
    bool fcitx5_vnchkey_get_frequency_disambiguation(const void* ctx);
    void fcitx5_vnchkey_set_debug_logging(void* ctx, bool enabled, const char* log_path);
    char* fcitx5_vnchkey_get_debug_logs(void* ctx);

    char* fcitx5_vnchkey_get_current_word(void* ctx);
    char* fcitx5_vnchkey_get_completed_word(void* ctx);
    bool fcitx5_vnchkey_has_active_word(void* ctx);
    int fcitx5_vnchkey_flip_word(void* ctx, size_t* out_backspaces, char** out_commit);
    int fcitx5_vnchkey_undo_macro(void* ctx, size_t* out_backspaces, char** out_commit);
    int fcitx5_vnchkey_undo_escape(void* ctx, size_t* out_backspaces, char** out_commit);
    int fcitx5_vnchkey_rescue_sentence(void* ctx, const char* text, char** out_rescued);
    int fcitx5_vnchkey_apply_accent_to_selection(void* ctx, const char* selection, uint32_t ch, char** out_transformed);
    int fcitx5_vnchkey_cycle_word_case(void* ctx, size_t* out_backspaces, char** out_commit);
    int fcitx5_vnchkey_cycle_text_case(const char* text, char** out_cased);
    char* fcitx5_vnchkey_search_symbols(const char* query, uint32_t limit);
}

class VnchkeyEngine : public fcitx::InputMethodEngineV2 {
public:
    explicit VnchkeyEngine(fcitx::AddonManager* manager);
    ~VnchkeyEngine() override;

    void keyEvent(const fcitx::InputMethodEntry &entry, fcitx::KeyEvent &keyEvent) override;
    void reset(const fcitx::InputMethodEntry &entry, fcitx::InputContextEvent &event) override;
    void activate(const fcitx::InputMethodEntry &entry, fcitx::InputContextEvent &event) override;
    void deactivate(const fcitx::InputMethodEntry &entry, fcitx::InputContextEvent &event) override;
    void reloadConfig() override;

private:
    void* getContext(const std::string& entryName);
    void loadConfig();
    void saveConfig();
    void loadAppModes();
    void saveAppModes();
    std::string getOutputModeForContext(fcitx::InputContext* ic);
    void setOutputModeForContext(fcitx::InputContext* ic, const std::string& mode);
    void checkDirectHealth(fcitx::InputContext* ic, void* ctx);
    void publishStatus(fcitx::InputContext* ic, const std::string& mode, const std::string& reason);
    void recordTrace(fcitx::InputContext* ic, bool sensitive, uint32_t sym, const std::string& mode, const std::string& note);
    void saveTrace();
    void setupStatusMenu();
    void updateActionState(fcitx::InputContext* ic = nullptr);

    fcitx::AddonManager* manager_;
    void* ctx_auto_ = nullptr;
    void* ctx_telex_ = nullptr;
    void* ctx_vni_ = nullptr;

    std::string config_method_ = "Auto";
    std::string config_charset_ = "Unicode";
    std::string config_output_mode_ = "Direct";
    std::string config_flip_shortcut_ = "Ctrl+Shift+Z";
    std::string config_case_converter_shortcut_ = "Ctrl+Shift+U";
    bool config_remember_app_mode_ = true;
    bool config_preedit_tooltip_ = true;
    bool config_persistent_guard_ = true;
    int config_direct_delay_ms_ = 0; // 0 = auto (0ms for editors, 4ms for web browsers)
    uint64_t config_idle_timeout_ms_ = 0; // 0 = disabled (default), >0 = timeout in ms
    std::unordered_map<std::string, std::string> app_output_modes_;

    // Grace Period Focus Tracker for Java IDEs & Wine
    std::chrono::steady_clock::time_point last_focus_out_time_;
    std::string last_focus_out_prog_;
    std::string last_focus_out_entry_;

    // Direct Typing Health Monitor (inspired by NexKey):
    // Auto-switch an application to Preedit if surroundingText mismatches
    // the expected composing word 3 times within 60 seconds.
    std::unordered_map<std::string, std::vector<std::chrono::steady_clock::time_point>> direct_mismatches_;
    std::string last_learned_app_;
    int64_t last_learned_at_ = 0;
    std::string last_status_key_;
    std::chrono::steady_clock::time_point last_status_write_{};

    // In-memory Typing Trace (inspired by MS Key, off by default):
    bool trace_enabled_ = false;
    std::vector<std::string> trace_ring_;
    static constexpr size_t kMaxTraceEntries = 200;

    // Hold-to-English modifier (inspired by MS Key: Off / RightAlt / RightCtrl / RightShift)
    std::string config_hold_english_key_ = "Off";
    bool hold_english_active_ = false;

    bool config_auto_restore_ = true;
    bool config_macro_ = true;
    bool config_spell_check_ = true;
    bool config_dictionary_ = true;
    bool config_modern_style_ = false;
    bool config_bracket_transform_ = false;
    bool config_quick_telex_ = false;
    bool config_quick_start_consonant_ = false;
    bool config_quick_end_consonant_ = false;
    uint32_t config_w2u_ = 0;
    bool config_esc_restore_raw_ = false; // false = Esc passes through to app (Neovim mode), Shift+Esc undos; true = Esc undos to raw
    bool config_select_and_replace_web_ = true;
    bool config_word_rescue_ = true;
    bool config_initial_case_anchor_ = false;
    bool config_developer_mode_ = true;
    bool config_allow_vietnamese_in_backtick_ = false;
    bool config_sentence_momentum_ = false;
    bool config_allow_foreign_consonants_ = true;
    bool config_math_context_ = false;
    bool config_collision_prefers_vietnamese_ = false;
    bool config_frequency_disambiguation_ = false;
    bool config_auto_capitalize_ = false;
    bool config_auto_space_after_punctuation_ = false;
    std::string config_user_vietnamese_words_;
    bool config_backspace_by_syllable_ = false;
    bool config_macro_preview_ = false;
    bool config_debug_logging_ = false;
    std::string config_debug_log_path_;
    bool config_learn_typing_habits_ = false;
    uint32_t config_habit_promote_threshold_ = 0;

    // Rescue Undo Cache (Escape/Backspace immediately after activation rescue)
    std::string last_rescue_raw_;
    std::string last_rescue_converted_;

    // Unix Socket IPC Server for Instant Neovim / Terminal sync (<2ms)


    bool isWebApp(const std::string& prog) const;
    size_t utf8CharCount(const std::string& str) const;

    bool is_forwarding_ = false;
    bool is_reopened_word_ = false;
    size_t caret_back_ = 0;

    // Fcitx5 Tray & Status Menu
    std::unique_ptr<fcitx::SimpleAction> statusAction_;
    std::unique_ptr<fcitx::Menu> statusMenu_;

    std::unique_ptr<fcitx::SimpleAction> actionMethodAuto_;
    std::unique_ptr<fcitx::SimpleAction> actionMethodTelex_;
    std::unique_ptr<fcitx::SimpleAction> actionMethodVni_;

    std::unique_ptr<fcitx::SimpleAction> actionOutputModeDirect_;
    std::unique_ptr<fcitx::SimpleAction> actionOutputModePreedit_;
    std::unique_ptr<fcitx::SimpleAction> actionPreeditTooltip_;

    std::unique_ptr<fcitx::SimpleAction> actionCharsetUnicode_;

    std::unique_ptr<fcitx::SimpleAction> actionAutoRestore_;
    std::unique_ptr<fcitx::SimpleAction> actionMacro_;
    std::unique_ptr<fcitx::SimpleAction> actionSpellCheck_;
    std::unique_ptr<fcitx::SimpleAction> actionDictionary_;

    // Quick Consonants Submenu
    std::unique_ptr<fcitx::SimpleAction> actionQuickMenuParent_;
    std::unique_ptr<fcitx::Menu> quickSubMenu_;
    std::unique_ptr<fcitx::SimpleAction> actionQuickTelex_;
    std::unique_ptr<fcitx::SimpleAction> actionQuickStartConsonant_;
    std::unique_ptr<fcitx::SimpleAction> actionQuickEndConsonant_;

    std::unique_ptr<fcitx::SimpleAction> actionSeparator1_;
    std::unique_ptr<fcitx::SimpleAction> actionSeparator2_;
    std::unique_ptr<fcitx::SimpleAction> actionSeparator3_;
    std::unique_ptr<fcitx::SimpleAction> actionSettings_;

    std::vector<fcitx::Connection> connections_;
};

class VnchkeyEngineFactory : public fcitx::AddonFactory {
public:
    fcitx::AddonInstance *create(fcitx::AddonManager *manager) override;
};
