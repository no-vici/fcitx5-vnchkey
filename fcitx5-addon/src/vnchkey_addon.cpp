#include "vnchkey_addon.h"
#include <fcitx-utils/keysym.h>
#include <fcitx-utils/key.h>
#include <fcitx-utils/misc.h>
#include <fcitx/inputcontext.h>
#include <fcitx/inputcontextmanager.h>
#include <fcitx/statusarea.h>
#include <fcitx/userinterfacemanager.h>
#include <fcitx/instance.h>
#include <chrono>
#include <thread>
#include <string>
#include <fstream>
#include <cstdlib>
#include <unistd.h>
#include <spawn.h>
#include <sstream>
#include <cstring>
#include <cctype>
#include <sys/socket.h>
#include <sys/un.h>
#include <sys/stat.h>
#include <fcntl.h>
#include <filesystem>

extern char **environ;

class SymbolCandidateWord : public fcitx::CandidateWord {
public:
    SymbolCandidateWord(void* engine_ctx, std::string symbol, std::string shortcode)
        : engine_ctx_(engine_ctx), symbol_(std::move(symbol)) {
        setText(fcitx::Text(symbol_ + " " + shortcode));
    }

    void select(fcitx::InputContext *ic) const override {
        if (!ic) return;
        if (engine_ctx_) {
            fcitx5_vnchkey_reset(engine_ctx_);
        }
        if (!symbol_.empty()) {
            ic->commitString(symbol_);
        }
        ic->inputPanel().reset();
        ic->updatePreedit();
        ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
    }

    const std::string& symbol() const { return symbol_; }

private:
    void* engine_ctx_;
    std::string symbol_;
};

static void updateSymbolCandidates(fcitx::InputContext* ic, void* ctx, const char* cur_word) {
    if (!ic) return;
    if (!cur_word || cur_word[0] != ':' || std::strlen(cur_word) <= 1) {
        ic->inputPanel().setCandidateList(nullptr);
        return;
    }

    char* results = fcitx5_vnchkey_search_symbols(cur_word, 5);
    if (!results || results[0] == '\0') {
        if (results) fcitx5_vnchkey_free_string(results);
        ic->inputPanel().setCandidateList(nullptr);
        return;
    }

    auto candidateList = std::make_unique<fcitx::CommonCandidateList>();
    candidateList->setLayoutHint(fcitx::CandidateLayoutHint::Vertical);
    candidateList->setPageSize(5);

    std::stringstream ss(results);
    std::string line;
    while (std::getline(ss, line)) {
        if (line.empty()) continue;
        auto tab_pos = line.find('\t');
        if (tab_pos != std::string::npos) {
            std::string sym = line.substr(0, tab_pos);
            std::string code = line.substr(tab_pos + 1);
            candidateList->append(std::make_unique<SymbolCandidateWord>(ctx, sym, code));
        }
    }
    fcitx5_vnchkey_free_string(results);

    if (candidateList->totalSize() > 0) {
        static const std::vector<fcitx::Key> selKeys = {
            fcitx::Key{FcitxKey_1},
            fcitx::Key{FcitxKey_2},
            fcitx::Key{FcitxKey_3},
            fcitx::Key{FcitxKey_4},
            fcitx::Key{FcitxKey_5},
        };
        candidateList->setSelectionKey(selKeys);
        ic->inputPanel().setCandidateList(std::move(candidateList));
    } else {
        ic->inputPanel().setCandidateList(nullptr);
    }
}

static void launchVnchkeySettings() {
    const char* candidates[] = {
        "/usr/bin/fcitx5-vnchkey-settings",
        "/usr/local/bin/fcitx5-vnchkey-settings",
        nullptr,
    };
    std::string chosen;
    for (int i = 0; candidates[i] != nullptr; ++i) {
        if (::access(candidates[i], X_OK) == 0) {
            chosen = candidates[i];
            break;
        }
    }
    if (chosen.empty()) {
        if (const char* home = std::getenv("HOME")) {
            std::string local = std::string(home) + "/.local/bin/fcitx5-vnchkey-settings";
            if (::access(local.c_str(), X_OK) == 0) {
                chosen = local;
            }
        }
    }
    if (chosen.empty()) {
        chosen = "fcitx5-vnchkey-settings";
    }

    // Use posix_spawnp (multi-thread safe, no fork() deadlock in Fcitx5 daemon).
    pid_t pid = 0;
    char* const args[] = {const_cast<char*>(chosen.c_str()), nullptr};
    posix_spawnattr_t attr;
    posix_spawnattr_init(&attr);
    posix_spawnattr_setflags(&attr, POSIX_SPAWN_SETSID);
    int rc = ::posix_spawnp(&pid, chosen.c_str(), nullptr, &attr, args, environ);
    posix_spawnattr_destroy(&attr);
    if (rc != 0) {
        fcitx::startProcess({chosen});
    }
}

VnchkeyEngine::VnchkeyEngine(fcitx::AddonManager* manager)
    : manager_(manager) {
    // 0: Auto (Telex & VNI), 1: Telex, 2: VNI
    ctx_auto_ = fcitx5_vnchkey_init_with_method(0);
    ctx_telex_ = fcitx5_vnchkey_init_with_method(1);
    ctx_vni_ = fcitx5_vnchkey_init_with_method(2);
    loadConfig();
    setupStatusMenu();

    // Register all actions with Fcitx5 UserInterfaceManager for Status Area and Main Menu
    if (manager_ && manager_->instance()) {
        auto& uiMgr = manager_->instance()->userInterfaceManager();
        if (statusAction_) uiMgr.registerAction("vnchkey-status", statusAction_.get());
        if (actionMethodAuto_) uiMgr.registerAction("vnchkey-method-auto", actionMethodAuto_.get());
        if (actionMethodTelex_) uiMgr.registerAction("vnchkey-method-telex", actionMethodTelex_.get());
        if (actionMethodVni_) uiMgr.registerAction("vnchkey-method-vni", actionMethodVni_.get());
        if (actionOutputModeDirect_) uiMgr.registerAction("vnchkey-mode-direct", actionOutputModeDirect_.get());
        if (actionOutputModePreedit_) uiMgr.registerAction("vnchkey-mode-preedit", actionOutputModePreedit_.get());
        if (actionPreeditTooltip_) uiMgr.registerAction("vnchkey-preedit-tooltip", actionPreeditTooltip_.get());
        if (actionAutoRestore_) uiMgr.registerAction("vnchkey-autorestore", actionAutoRestore_.get());
        if (actionMacro_) uiMgr.registerAction("vnchkey-macro", actionMacro_.get());
        if (actionSpellCheck_) uiMgr.registerAction("vnchkey-spellcheck", actionSpellCheck_.get());
        if (actionDictionary_) uiMgr.registerAction("vnchkey-dictionary", actionDictionary_.get());
        if (actionSettings_) uiMgr.registerAction("vnchkey-settings", actionSettings_.get());
    }
}

VnchkeyEngine::~VnchkeyEngine() {
    if (manager_ && manager_->instance()) {
        auto& uiMgr = manager_->instance()->userInterfaceManager();
        if (statusAction_) uiMgr.unregisterAction(statusAction_.get());
        if (actionMethodAuto_) uiMgr.unregisterAction(actionMethodAuto_.get());
        if (actionMethodTelex_) uiMgr.unregisterAction(actionMethodTelex_.get());
        if (actionMethodVni_) uiMgr.unregisterAction(actionMethodVni_.get());
        if (actionOutputModeDirect_) uiMgr.unregisterAction(actionOutputModeDirect_.get());
        if (actionOutputModePreedit_) uiMgr.unregisterAction(actionOutputModePreedit_.get());
        if (actionPreeditTooltip_) uiMgr.unregisterAction(actionPreeditTooltip_.get());
        if (actionAutoRestore_) uiMgr.unregisterAction(actionAutoRestore_.get());
        if (actionMacro_) uiMgr.unregisterAction(actionMacro_.get());
        if (actionSpellCheck_) uiMgr.unregisterAction(actionSpellCheck_.get());
        if (actionDictionary_) uiMgr.unregisterAction(actionDictionary_.get());
        if (actionSettings_) uiMgr.unregisterAction(actionSettings_.get());
    }
    connections_.clear();
    if (ctx_auto_) {
        fcitx5_vnchkey_free(ctx_auto_);
        ctx_auto_ = nullptr;
    }
    if (ctx_telex_) {
        fcitx5_vnchkey_free(ctx_telex_);
        ctx_telex_ = nullptr;
    }
    if (ctx_vni_) {
        fcitx5_vnchkey_free(ctx_vni_);
        ctx_vni_ = nullptr;
    }
}

void VnchkeyEngine::setupStatusMenu() {
    // Main Status Action on Status Area: shows current method (Auto, Telex, VNI)
    statusAction_ = std::make_unique<fcitx::SimpleAction>();
    statusAction_->setIcon("vnchkey");
    statusAction_->setShortText(config_method_);
    statusAction_->setLongText("vnchKey (Tự Do Edition)");

    // Clicking the status action directly cycles between Auto -> Telex -> VNI
    connections_.push_back(statusAction_->connect<fcitx::SimpleAction::Activated>([this](fcitx::InputContext* ic) {
        if (config_method_ == "Auto" || config_method_ == "auto") {
            config_method_ = "Telex";
        } else if (config_method_ == "Telex" || config_method_ == "telex") {
            config_method_ = "VNI";
        } else {
            config_method_ = "Auto";
        }
        updateActionState();
        saveConfig();
        if (ic && statusAction_) {
            statusAction_->update(ic);
            ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
        }
    }));

    statusMenu_ = std::make_unique<fcitx::Menu>();
    statusAction_->setMenu(statusMenu_.get());

    // 1. Input Methods at Level 1 in Quick Menu (Fcitx5 status area only reliably routes 1-level menus)
    auto applyMethodSelection = [this](fcitx::InputContext* ic, const char* methodName) {
        if (!ic && manager_ && manager_->instance()) {
            ic = manager_->instance()->inputContextManager().mostRecentInputContext();
            if (!ic) ic = manager_->instance()->inputContextManager().lastFocusedInputContext();
        }
        config_method_ = methodName;
        updateActionState(ic);
        saveConfig();
        if (actionMethodAuto_) actionMethodAuto_->update(ic);
        if (actionMethodTelex_) actionMethodTelex_->update(ic);
        if (actionMethodVni_) actionMethodVni_->update(ic);
        if (statusAction_) statusAction_->update(ic);
        if (ic) {
            ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
        }
    };

    actionMethodAuto_ = std::make_unique<fcitx::SimpleAction>();
    actionMethodAuto_->setCheckable(true);
    actionMethodAuto_->setLongText("Kiểu gõ: Tự Động (Auto Telex & VNI)");
    connections_.push_back(actionMethodAuto_->connect<fcitx::SimpleAction::Activated>(
        [applyMethodSelection](fcitx::InputContext* ic) { applyMethodSelection(ic, "Auto"); }));
    statusMenu_->addAction(actionMethodAuto_.get());

    actionMethodTelex_ = std::make_unique<fcitx::SimpleAction>();
    actionMethodTelex_->setCheckable(true);
    actionMethodTelex_->setLongText("Kiểu gõ: Telex");
    connections_.push_back(actionMethodTelex_->connect<fcitx::SimpleAction::Activated>(
        [applyMethodSelection](fcitx::InputContext* ic) { applyMethodSelection(ic, "Telex"); }));
    statusMenu_->addAction(actionMethodTelex_.get());

    actionMethodVni_ = std::make_unique<fcitx::SimpleAction>();
    actionMethodVni_->setCheckable(true);
    actionMethodVni_->setLongText("Kiểu gõ: VNI");
    connections_.push_back(actionMethodVni_->connect<fcitx::SimpleAction::Activated>(
        [applyMethodSelection](fcitx::InputContext* ic) { applyMethodSelection(ic, "VNI"); }));
    statusMenu_->addAction(actionMethodVni_.get());

    // Separator 1
    actionSeparator1_ = std::make_unique<fcitx::SimpleAction>();
    actionSeparator1_->setSeparator(true);
    statusMenu_->addAction(actionSeparator1_.get());

    // Output Mode (Direct vs Preedit)
    actionOutputModeDirect_ = std::make_unique<fcitx::SimpleAction>();
    actionOutputModeDirect_->setCheckable(true);
    actionOutputModeDirect_->setLongText("Chế độ xuất: Trực tiếp (Direct - Editor/Terminal)");
    connections_.push_back(actionOutputModeDirect_->connect<fcitx::SimpleAction::Activated>([this](fcitx::InputContext* ic) {
        if (!ic && manager_ && manager_->instance()) {
            ic = manager_->instance()->inputContextManager().mostRecentInputContext();
            if (!ic) ic = manager_->instance()->inputContextManager().lastFocusedInputContext();
        }
        setOutputModeForContext(ic, "Direct");
        updateActionState(ic);
        if (actionMethodAuto_) actionMethodAuto_->update(ic);
        if (actionMethodTelex_) actionMethodTelex_->update(ic);
        if (actionMethodVni_) actionMethodVni_->update(ic);
        if (actionOutputModeDirect_) actionOutputModeDirect_->update(ic);
        if (actionOutputModePreedit_) actionOutputModePreedit_->update(ic);
        if (statusAction_) statusAction_->update(ic);
        if (ic) {
            ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
        }
    }));
    statusMenu_->addAction(actionOutputModeDirect_.get());

    actionOutputModePreedit_ = std::make_unique<fcitx::SimpleAction>();
    actionOutputModePreedit_->setCheckable(true);
    actionOutputModePreedit_->setLongText("Chế độ xuất: Gạch chân (Preedit - Web/Google Docs)");
    connections_.push_back(actionOutputModePreedit_->connect<fcitx::SimpleAction::Activated>([this](fcitx::InputContext* ic) {
        if (!ic && manager_ && manager_->instance()) {
            ic = manager_->instance()->inputContextManager().mostRecentInputContext();
            if (!ic) ic = manager_->instance()->inputContextManager().lastFocusedInputContext();
        }
        setOutputModeForContext(ic, "Preedit");
        updateActionState(ic);
        if (actionMethodAuto_) actionMethodAuto_->update(ic);
        if (actionMethodTelex_) actionMethodTelex_->update(ic);
        if (actionMethodVni_) actionMethodVni_->update(ic);
        if (actionOutputModeDirect_) actionOutputModeDirect_->update(ic);
        if (actionOutputModePreedit_) actionOutputModePreedit_->update(ic);
        if (actionPreeditTooltip_) actionPreeditTooltip_->update(ic);
        if (statusAction_) statusAction_->update(ic);
        if (ic) {
            ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
        }
    }));
    statusMenu_->addAction(actionOutputModePreedit_.get());

    actionPreeditTooltip_ = std::make_unique<fcitx::SimpleAction>();
    actionPreeditTooltip_->setCheckable(true);
    actionPreeditTooltip_->setLongText("Khung chữ nổi khi gõ gạch chân (Floating Preedit Tooltip)");
    connections_.push_back(actionPreeditTooltip_->connect<fcitx::SimpleAction::Activated>([this](fcitx::InputContext* ic) {
        config_preedit_tooltip_ = !config_preedit_tooltip_;
        updateActionState(ic);
        saveConfig();
        if (ic) {
            if (actionPreeditTooltip_) actionPreeditTooltip_->update(ic);
            ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
        }
    }));
    statusMenu_->addAction(actionPreeditTooltip_.get());

    // 2. Output Charset (Pure standard Unicode only - TCVN3 removed as requested)
    actionCharsetUnicode_ = std::make_unique<fcitx::SimpleAction>();
    actionCharsetUnicode_->setCheckable(true);
    actionCharsetUnicode_->setChecked(true);
    actionCharsetUnicode_->setLongText("Bảng mã: Unicode Chuẩn");
    statusMenu_->addAction(actionCharsetUnicode_.get());

    // Separator 2
    actionSeparator2_ = std::make_unique<fcitx::SimpleAction>();
    actionSeparator2_->setSeparator(true);
    statusMenu_->addAction(actionSeparator2_.get());

    // 3. Toggles: Restore English, Macro, Chánh Tả, Custom Dictionary (with Lilypad ✔ / ✖ style)
    actionAutoRestore_ = std::make_unique<fcitx::SimpleAction>();
    actionAutoRestore_->setCheckable(true);
    actionAutoRestore_->setLongText("Khôi Phục Tiếng Anh (Restore English)");
    connections_.push_back(actionAutoRestore_->connect<fcitx::SimpleAction::Activated>([this](fcitx::InputContext* ic) {
        config_auto_restore_ = !config_auto_restore_;
        for (void* ctx : {ctx_auto_, ctx_telex_, ctx_vni_}) {
            if (ctx) fcitx5_vnchkey_set_auto_restore(ctx, config_auto_restore_);
        }
        updateActionState();
        saveConfig();
        if (ic && actionAutoRestore_) {
            actionAutoRestore_->update(ic);
            ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
        }
    }));
    statusMenu_->addAction(actionAutoRestore_.get());

    actionMacro_ = std::make_unique<fcitx::SimpleAction>();
    actionMacro_->setCheckable(true);
    actionMacro_->setLongText("Bật Gõ Tắt (Macro)");
    connections_.push_back(actionMacro_->connect<fcitx::SimpleAction::Activated>([this](fcitx::InputContext* ic) {
        config_macro_ = !config_macro_;
        for (void* ctx : {ctx_auto_, ctx_telex_, ctx_vni_}) {
            if (ctx) fcitx5_vnchkey_set_macro_enabled(ctx, config_macro_);
        }
        updateActionState();
        saveConfig();
        if (ic && actionMacro_) {
            actionMacro_->update(ic);
            ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
        }
    }));
    statusMenu_->addAction(actionMacro_.get());

    actionSpellCheck_ = std::make_unique<fcitx::SimpleAction>();
    actionSpellCheck_->setCheckable(true);
    actionSpellCheck_->setLongText("Kiểm Tra Chánh Tả");
    connections_.push_back(actionSpellCheck_->connect<fcitx::SimpleAction::Activated>([this](fcitx::InputContext* ic) {
        config_spell_check_ = !config_spell_check_;
        for (void* ctx : {ctx_auto_, ctx_telex_, ctx_vni_}) {
            if (ctx) fcitx5_vnchkey_set_spell_check(ctx, config_spell_check_);
        }
        updateActionState();
        saveConfig();
        if (ic && actionSpellCheck_) {
            actionSpellCheck_->update(ic);
            ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
        }
    }));
    statusMenu_->addAction(actionSpellCheck_.get());

    actionDictionary_ = std::make_unique<fcitx::SimpleAction>();
    actionDictionary_->setCheckable(true);
    actionDictionary_->setLongText("Từ Điển Cá Nhân (Custom Dictionary)");
    connections_.push_back(actionDictionary_->connect<fcitx::SimpleAction::Activated>([this](fcitx::InputContext* ic) {
        config_dictionary_ = !config_dictionary_;
        for (void* ctx : {ctx_auto_, ctx_telex_, ctx_vni_}) {
            if (ctx) fcitx5_vnchkey_set_dictionary_enabled(ctx, config_dictionary_);
        }
        updateActionState();
        saveConfig();
        if (ic && actionDictionary_) {
            actionDictionary_->update(ic);
            ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
        }
    }));
    statusMenu_->addAction(actionDictionary_.get());

    // 3b. Quick Consonants Submenu (Tùy chọn Tốc ký...)
    actionQuickMenuParent_ = std::make_unique<fcitx::SimpleAction>();
    actionQuickMenuParent_->setShortText("Tốc Ký (Quick Consonants)");
    actionQuickMenuParent_->setLongText("Tùy chọn Tốc ký (Quick Consonants)...");
    quickSubMenu_ = std::make_unique<fcitx::Menu>();
    actionQuickMenuParent_->setMenu(quickSubMenu_.get());

    actionQuickTelex_ = std::make_unique<fcitx::SimpleAction>();
    actionQuickTelex_->setCheckable(true);
    actionQuickTelex_->setLongText("Quick Telex (cc->ch, kk->kh, tt->th...)");
    connections_.push_back(actionQuickTelex_->connect<fcitx::SimpleAction::Activated>([this](fcitx::InputContext* ic) {
        config_quick_telex_ = !config_quick_telex_;
        for (void* ctx : {ctx_auto_, ctx_telex_, ctx_vni_}) {
            if (ctx) fcitx5_vnchkey_set_quick_telex(ctx, config_quick_telex_);
        }
        updateActionState();
        saveConfig();
        if (ic && actionQuickTelex_) {
            actionQuickTelex_->update(ic);
            ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
        }
    }));
    quickSubMenu_->addAction(actionQuickTelex_.get());

    actionQuickStartConsonant_ = std::make_unique<fcitx::SimpleAction>();
    actionQuickStartConsonant_->setCheckable(true);
    actionQuickStartConsonant_->setLongText("Phụ âm đầu nhanh (f->ph, j->gi, w->qu)");
    connections_.push_back(actionQuickStartConsonant_->connect<fcitx::SimpleAction::Activated>([this](fcitx::InputContext* ic) {
        config_quick_start_consonant_ = !config_quick_start_consonant_;
        for (void* ctx : {ctx_auto_, ctx_telex_, ctx_vni_}) {
            if (ctx) fcitx5_vnchkey_set_quick_start_consonant(ctx, config_quick_start_consonant_);
        }
        updateActionState();
        saveConfig();
        if (ic && actionQuickStartConsonant_) {
            actionQuickStartConsonant_->update(ic);
            ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
        }
    }));
    quickSubMenu_->addAction(actionQuickStartConsonant_.get());

    actionQuickEndConsonant_ = std::make_unique<fcitx::SimpleAction>();
    actionQuickEndConsonant_->setCheckable(true);
    actionQuickEndConsonant_->setLongText("Phụ âm cuối nhanh (g->ng, h->nh, k->ch)");
    connections_.push_back(actionQuickEndConsonant_->connect<fcitx::SimpleAction::Activated>([this](fcitx::InputContext* ic) {
        config_quick_end_consonant_ = !config_quick_end_consonant_;
        for (void* ctx : {ctx_auto_, ctx_telex_, ctx_vni_}) {
            if (ctx) fcitx5_vnchkey_set_quick_end_consonant(ctx, config_quick_end_consonant_);
        }
        updateActionState();
        saveConfig();
        if (ic && actionQuickEndConsonant_) {
            actionQuickEndConsonant_->update(ic);
            ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
        }
    }));
    quickSubMenu_->addAction(actionQuickEndConsonant_.get());

    statusMenu_->addAction(actionQuickMenuParent_.get());

    // Separator 3
    actionSeparator3_ = std::make_unique<fcitx::SimpleAction>();
    actionSeparator3_->setSeparator(true);
    statusMenu_->addAction(actionSeparator3_.get());

    // 4. Launch Settings GUI safely without deadlock in multi-threaded event loop
    actionSettings_ = std::make_unique<fcitx::SimpleAction>();
    actionSettings_->setShortText("Cài Đặt");
    actionSettings_->setLongText("Cài Đặt Fcitx5 vnchKey...");
    actionSettings_->setIcon("preferences-system");
    connections_.push_back(actionSettings_->connect<fcitx::SimpleAction::Activated>([](fcitx::InputContext*) {
        launchVnchkeySettings();
    }));
    statusMenu_->addAction(actionSettings_.get());

    updateActionState();
}

void VnchkeyEngine::updateActionState(fcitx::InputContext* ic) {
    if (statusAction_) {
        statusAction_->setShortText(config_method_);
    }

    const bool isAuto = (config_method_ == "Auto" || config_method_ == "auto");
    const bool isTelex = (config_method_ == "Telex" || config_method_ == "telex");
    const bool isVni = (config_method_ == "VNI" || config_method_ == "vni");

    if (actionMethodAuto_) {
        actionMethodAuto_->setChecked(isAuto);
        actionMethodAuto_->setShortText(std::string(isAuto ? "✔ " : "   ") + "Tự Động (Auto)");
    }
    if (actionMethodTelex_) {
        actionMethodTelex_->setChecked(isTelex);
        actionMethodTelex_->setShortText(std::string(isTelex ? "✔ " : "   ") + "Telex");
    }
    if (actionMethodVni_) {
        actionMethodVni_->setChecked(isVni);
        actionMethodVni_->setShortText(std::string(isVni ? "✔ " : "   ") + "VNI");
    }

    std::string current_mode = ic ? getOutputModeForContext(ic) : config_output_mode_;
    const bool isPreedit = (current_mode == "Preedit" || current_mode == "preedit");
    if (actionOutputModeDirect_) {
        actionOutputModeDirect_->setChecked(!isPreedit);
        actionOutputModeDirect_->setShortText(std::string(!isPreedit ? "✔ " : "   ") + "Gõ Trực Tiếp (Direct)");
    }
    if (actionOutputModePreedit_) {
        actionOutputModePreedit_->setChecked(isPreedit);
        actionOutputModePreedit_->setShortText(std::string(isPreedit ? "✔ " : "   ") + "Gõ Gạch Chân (Preedit)");
    }
    if (actionPreeditTooltip_) {
        actionPreeditTooltip_->setChecked(config_preedit_tooltip_);
        actionPreeditTooltip_->setShortText(std::string(config_preedit_tooltip_ ? "✔ " : "✖ ") + "Khung Nổi (Tooltip)");
    }

    if (actionCharsetUnicode_) {
        actionCharsetUnicode_->setChecked(true);
        actionCharsetUnicode_->setShortText("✔ Unicode");
    }

    // Match fcitx5-lilypad style: prefix toggle items with "✔ " when enabled and "✖ " when disabled
    if (actionAutoRestore_) {
        actionAutoRestore_->setChecked(config_auto_restore_);
        actionAutoRestore_->setShortText(std::string(config_auto_restore_ ? "✔ " : "✖ ") + "Restore English");
    }
    if (actionMacro_) {
        actionMacro_->setChecked(config_macro_);
        actionMacro_->setShortText(std::string(config_macro_ ? "✔ " : "✖ ") + "Macro");
    }
    if (actionSpellCheck_) {
        actionSpellCheck_->setChecked(config_spell_check_);
        actionSpellCheck_->setShortText(std::string(config_spell_check_ ? "✔ " : "✖ ") + "Chánh Tả");
    }
    if (actionDictionary_) {
        actionDictionary_->setChecked(config_dictionary_);
        actionDictionary_->setShortText(std::string(config_dictionary_ ? "✔ " : "✖ ") + "Custom Dictionary");
    }

    if (actionQuickTelex_) {
        actionQuickTelex_->setChecked(config_quick_telex_);
        actionQuickTelex_->setShortText(std::string(config_quick_telex_ ? "✔ " : "✖ ") + "Quick Telex (cc->ch, kk->kh, tt->th...)");
    }
    if (actionQuickStartConsonant_) {
        actionQuickStartConsonant_->setChecked(config_quick_start_consonant_);
        actionQuickStartConsonant_->setShortText(std::string(config_quick_start_consonant_ ? "✔ " : "✖ ") + "Phụ âm đầu (f->ph, j->gi, w->qu)");
    }
    if (actionQuickEndConsonant_) {
        actionQuickEndConsonant_->setChecked(config_quick_end_consonant_);
        actionQuickEndConsonant_->setShortText(std::string(config_quick_end_consonant_ ? "✔ " : "✖ ") + "Phụ âm cuối (g->ng, h->nh, k->ch)");
    }
}

void VnchkeyEngine::activate(const fcitx::InputMethodEntry &entry, fcitx::InputContextEvent &event) {
    FCITX_UNUSED(entry);
    if (ctx_auto_) fcitx5_vnchkey_reset(ctx_auto_);
    if (ctx_telex_) fcitx5_vnchkey_reset(ctx_telex_);
    if (ctx_vni_) fcitx5_vnchkey_reset(ctx_vni_);
    last_rescue_raw_.clear();
    last_rescue_converted_.clear();

    auto* ic = event.inputContext();
    if (ic) {
        // Feature: On-Activation Word Rescue (Ngó Sen style Cứu Chữ)
        // If the user forgot to enable Vietnamese IME and typed unaccented text (e.g. "tieengs vieetj nef"),
        // when activating vnchKey, automatically convert it to accented Vietnamese!
        if (config_word_rescue_ &&
            ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText) &&
            ic->surroundingText().isValid()) {
            const auto& surrounding = ic->surroundingText();
            if (surrounding.cursor() == surrounding.anchor() && surrounding.cursor() > 0) {
                const std::string& full_text = surrounding.text();
                // Map character index of cursor to byte index
                size_t byte_cursor = 0;
                size_t char_count = 0;
                for (size_t i = 0; i < full_text.length(); ++i) {
                    if (char_count == surrounding.cursor()) {
                        byte_cursor = i;
                        break;
                    }
                    if ((static_cast<unsigned char>(full_text[i]) & 0xC0) != 0x80) {
                        char_count++;
                    }
                }
                if (char_count == surrounding.cursor() && byte_cursor == 0) {
                    byte_cursor = full_text.length();
                }

                std::string before_caret = full_text.substr(0, byte_cursor);
                size_t last_nl = before_caret.rfind('\n');
                size_t start_idx = (last_nl != std::string::npos) ? (last_nl + 1) : 0;
                if (before_caret.length() - start_idx > 80) {
                    start_idx = before_caret.length() - 80;
                    size_t sp = before_caret.find(' ', start_idx);
                    if (sp != std::string::npos && sp < before_caret.length()) {
                        start_idx = sp + 1;
                    }
                }

                std::string cand_raw = before_caret.substr(start_idx);
                size_t lead_sp = cand_raw.find_first_not_of(" \t");
                if (lead_sp != std::string::npos) {
                    cand_raw = cand_raw.substr(lead_sp);
                }

                if (!cand_raw.empty() && cand_raw.length() >= 2) {
                    void* ctx = getContext(entry.uniqueName());
                    char* rescued = nullptr;
                    if (ctx && fcitx5_vnchkey_rescue_sentence(ctx, cand_raw.c_str(), &rescued)) {
                        if (rescued && std::string(rescued) != cand_raw) {
                            size_t cand_char_len = utf8CharCount(cand_raw);
                            ic->deleteSurroundingText(-static_cast<int>(cand_char_len), cand_char_len);
                            ic->commitString(rescued);
                            last_rescue_raw_ = cand_raw;
                            last_rescue_converted_ = rescued;
                        }
                        if (rescued) {
                            fcitx5_vnchkey_free_string(rescued);
                        }
                    }
                }
            }
        }

        updateActionState(ic);
        ic->statusArea().clearGroup(fcitx::StatusGroup::InputMethod);
        if (actionSettings_) ic->statusArea().addAction(fcitx::StatusGroup::InputMethod, actionSettings_.get());
        if (actionMethodAuto_) ic->statusArea().addAction(fcitx::StatusGroup::InputMethod, actionMethodAuto_.get());
        if (actionMethodTelex_) ic->statusArea().addAction(fcitx::StatusGroup::InputMethod, actionMethodTelex_.get());
        if (actionMethodVni_) ic->statusArea().addAction(fcitx::StatusGroup::InputMethod, actionMethodVni_.get());
        if (actionOutputModeDirect_) ic->statusArea().addAction(fcitx::StatusGroup::InputMethod, actionOutputModeDirect_.get());
        if (actionOutputModePreedit_) ic->statusArea().addAction(fcitx::StatusGroup::InputMethod, actionOutputModePreedit_.get());
        if (actionPreeditTooltip_) ic->statusArea().addAction(fcitx::StatusGroup::InputMethod, actionPreeditTooltip_.get());
        if (actionAutoRestore_) ic->statusArea().addAction(fcitx::StatusGroup::InputMethod, actionAutoRestore_.get());
        if (actionMacro_) ic->statusArea().addAction(fcitx::StatusGroup::InputMethod, actionMacro_.get());
        if (actionSpellCheck_) ic->statusArea().addAction(fcitx::StatusGroup::InputMethod, actionSpellCheck_.get());
        if (actionDictionary_) ic->statusArea().addAction(fcitx::StatusGroup::InputMethod, actionDictionary_.get());

        if (actionMethodAuto_) actionMethodAuto_->update(ic);
        if (actionMethodTelex_) actionMethodTelex_->update(ic);
        if (actionMethodVni_) actionMethodVni_->update(ic);
        if (actionOutputModeDirect_) actionOutputModeDirect_->update(ic);
        if (actionOutputModePreedit_) actionOutputModePreedit_->update(ic);
        if (actionPreeditTooltip_) actionPreeditTooltip_->update(ic);
        if (actionAutoRestore_) actionAutoRestore_->update(ic);
        if (actionMacro_) actionMacro_->update(ic);
        if (actionSpellCheck_) actionSpellCheck_->update(ic);
        if (actionDictionary_) actionDictionary_->update(ic);
        if (actionSettings_) actionSettings_->update(ic);

        ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
    }
}

void VnchkeyEngine::deactivate(const fcitx::InputMethodEntry &entry, fcitx::InputContextEvent &event) {
    FCITX_UNUSED(entry);
    if (ctx_auto_) fcitx5_vnchkey_reset(ctx_auto_);
    if (ctx_telex_) fcitx5_vnchkey_reset(ctx_telex_);
    if (ctx_vni_) fcitx5_vnchkey_reset(ctx_vni_);
    auto* ic = event.inputContext();
    if (ic) {
        ic->inputPanel().reset();
        ic->updatePreedit();
        ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
        ic->statusArea().clearGroup(fcitx::StatusGroup::InputMethod);
        ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
    }
}

void VnchkeyEngine::loadAppModes() {
    app_output_modes_.clear();
    const char* home = getenv("HOME");
    if (!home) return;

    auto read_conf = [this](const std::string& path) {
        std::ifstream file(path);
        if (!file.is_open()) return;
        std::string line;
        while (std::getline(file, line)) {
            if (line.empty() || line[0] == '#') continue;
            auto pos = line.find('=');
            if (pos != std::string::npos) {
                std::string app = line.substr(0, pos);
                std::string mode = line.substr(pos + 1);
                size_t a_start = app.find_first_not_of(" \t");
                size_t a_end = app.find_last_not_of(" \t");
                size_t m_start = mode.find_first_not_of(" \t");
                size_t m_end = mode.find_last_not_of(" \t");
                if (a_start != std::string::npos && m_start != std::string::npos) {
                    std::string a = app.substr(a_start, a_end - a_start + 1);
                    std::string m = mode.substr(m_start, m_end - m_start + 1);
                    app_output_modes_[a] = m;
                }
            }
        }
    };

    read_conf(std::string(home) + "/.config/fcitx5/conf/vnchkey-apps.conf");
    read_conf(std::string(home) + "/.config/fcitx5/conf/vnchkey-app-modes.conf");
}

void VnchkeyEngine::saveAppModes() {
    const char* home = getenv("HOME");
    if (!home) return;
    auto write_conf = [this](const std::string& path) {
        std::ofstream out(path);
        if (!out.is_open()) return;
        out << "# vnchKey Per-Application Modes\n";
        for (const auto& pair : app_output_modes_) {
            out << pair.first << "=" << pair.second << "\n";
        }
    };
    write_conf(std::string(home) + "/.config/fcitx5/conf/vnchkey-apps.conf");
    write_conf(std::string(home) + "/.config/fcitx5/conf/vnchkey-app-modes.conf");
}

static bool isWpsOffice(const std::string& prog) {
    if (prog.empty()) return false;
    std::string lower = prog;
    const auto slash = lower.find_last_of('/');
    if (slash != std::string::npos) {
        lower = lower.substr(slash + 1);
    }
    for (char& c : lower) c = std::tolower(c);
    return (lower == "wps" || lower == "wpp" || lower == "et" || lower == "wpspdf");
}

static bool isSensitiveContext(fcitx::InputContext* ic) {
    if (!ic) return false;
    auto flags = ic->capabilityFlags();
    return flags.test(fcitx::CapabilityFlag::Password) ||
           flags.test(fcitx::CapabilityFlag::Sensitive) ||
           flags.test(fcitx::CapabilityFlag::Number) ||
           flags.test(fcitx::CapabilityFlag::Digit) ||
           flags.test(fcitx::CapabilityFlag::Dialable) ||
           flags.test(fcitx::CapabilityFlag::Alpha);
}

static bool isGamingProgram(const std::string& lower_prog) {
    if (lower_prog.empty()) return false;
    static const char* const kGamingPatterns[] = {
        "steam", "gamescope", "lutris", "heroic", "bottles", "prismlauncher",
        "minecraft", "java-minecraft", "retroarch", "rpcs3", "yuzu", "ryujinx",
        "pcsx2", "dolphin-emu", "ppsspp", "duckstation", "cemu", "citra",
        "cs2", "csgo", "dota2", "hl2", "tf_linux64", "valorant", "league",
        "genshin", "starrail", "zenless", "eldenring", "cyberpunk", "witcher",
        "baldursgate", "bg3", "factorio", "terraria", "stardew", "valheim",
        "overwatch", "apex", "r5apex", "roblox", "sober", "osu!", "osu",
        "unreal", "unity", "godot"
    };
    for (const char* pat : kGamingPatterns) {
        if (lower_prog == pat || lower_prog.find(pat) != std::string::npos) {
            return true;
        }
    }
    // Check common Wine/Proton game executable patterns (excluding productivity apps like Zalo/Notepad)
    if ((lower_prog.find("wine64-preloader") != std::string::npos ||
         lower_prog.find("wine-preloader") != std::string::npos ||
         lower_prog.find("proton") != std::string::npos ||
         (lower_prog.size() > 4 && lower_prog.substr(lower_prog.size() - 4) == ".exe")) &&
        lower_prog.find("zalo") == std::string::npos &&
        lower_prog.find("notepad") == std::string::npos &&
        lower_prog.find("unikey") == std::string::npos &&
        lower_prog.find("office") == std::string::npos &&
        lower_prog.find("word") == std::string::npos &&
        lower_prog.find("excel") == std::string::npos) {
        return true;
    }
    return false;
}

std::string VnchkeyEngine::getOutputModeForContext(fcitx::InputContext* ic) {
    if (ic) {
        std::string prog = ic->program();
        // WPS Office does not implement surrounding text editing and hides preedit
        if (isWpsOffice(prog)) {
            return "Preedit";
        }
        // GNOME Wayland proxy guard: do not pollute per-app cache with generic proxy name
        if (prog == "gnome-shell") {
            return config_output_mode_;
        }
        if (config_remember_app_mode_ && !prog.empty()) {
            // 1. Direct exact match in app_output_modes_
            auto it = app_output_modes_.find(prog);
            if (it != app_output_modes_.end()) {
                return it->second;
            }

            // 2. Basename & case-insensitive match against user configured app modes
            std::string lower_prog = prog;
            auto last_slash = lower_prog.find_last_of('/');
            if (last_slash != std::string::npos) {
                lower_prog = lower_prog.substr(last_slash + 1);
            }
            for (char& c : lower_prog) c = std::tolower(c);

            for (const auto& [app, app_mode] : app_output_modes_) {
                std::string lower_app = app;
                for (char& c : lower_app) c = std::tolower(c);
                if (lower_prog == lower_app ||
                    lower_prog.find(lower_app) != std::string::npos ||
                    lower_app.find(lower_prog) != std::string::npos) {
                    return app_mode;
                }
            }

            // 3. Built-in defaults only apply if the application is NOT configured by user
            if (isGamingProgram(lower_prog)) {
                return "Bypass";
            }
            if (lower_prog.find("chrome") != std::string::npos ||
                lower_prog.find("firefox") != std::string::npos ||
                lower_prog.find("chromium") != std::string::npos ||
                lower_prog.find("brave") != std::string::npos ||
                lower_prog.find("edge") != std::string::npos ||
                lower_prog.find("opera") != std::string::npos ||
                lower_prog.find("vivaldi") != std::string::npos ||
                lower_prog.find("slack") != std::string::npos ||
                lower_prog.find("discord") != std::string::npos ||
                lower_prog.find("telegram") != std::string::npos ||
                lower_prog.find("teams") != std::string::npos ||
                lower_prog.find("skype") != std::string::npos ||
                lower_prog.find("zalo") != std::string::npos ||
                lower_prog.find("soffice") != std::string::npos ||
                lower_prog.find("libreoffice") != std::string::npos ||
                lower_prog.find("gedit") != std::string::npos ||
                lower_prog.find("gnome-text-editor") != std::string::npos ||
                lower_prog.find("electron") != std::string::npos) {
                return "Preedit";
            }
            if (lower_prog.find("alacritty") != std::string::npos ||
                lower_prog.find("kitty") != std::string::npos ||
                lower_prog.find("ghostty") != std::string::npos ||
                lower_prog.find("rio") != std::string::npos ||
                lower_prog.find("foot") != std::string::npos ||
                lower_prog.find("wezterm") != std::string::npos ||
                lower_prog.find("konsole") != std::string::npos ||
                lower_prog.find("terminator") != std::string::npos ||
                lower_prog.find("tilix") != std::string::npos ||
                lower_prog.find("tabby") != std::string::npos ||
                lower_prog.find("hyper") != std::string::npos ||
                lower_prog.find("tilda") != std::string::npos ||
                lower_prog.find("guake") != std::string::npos ||
                lower_prog.find("xterm") != std::string::npos ||
                lower_prog.find("rxvt") != std::string::npos ||
                lower_prog.find("urxvt") != std::string::npos ||
                lower_prog.find("terminal") != std::string::npos ||
                lower_prog.find("code") != std::string::npos ||
                lower_prog.find("vscodium") != std::string::npos ||
                lower_prog.find("cursor") != std::string::npos ||
                lower_prog.find("sublime") != std::string::npos ||
                lower_prog.find("nvim") != std::string::npos ||
                lower_prog.find("emacs") != std::string::npos ||
                lower_prog.find("idea") != std::string::npos) {
                return "Direct";
            }
        }
    }
    return config_output_mode_;
}

void VnchkeyEngine::setOutputModeForContext(fcitx::InputContext* ic, const std::string& mode) {
    if (ic && config_remember_app_mode_) {
        std::string prog = ic->program();
        if (!prog.empty() && prog != "gnome-shell") {
            std::string base_prog = prog;
            auto last_slash = base_prog.find_last_of('/');
            if (last_slash != std::string::npos) {
                base_prog = base_prog.substr(last_slash + 1);
            }
            app_output_modes_[prog] = mode;
            app_output_modes_[base_prog] = mode;
            saveAppModes();
        }
    }
    config_output_mode_ = mode;
    saveConfig();
}

void VnchkeyEngine::checkDirectHealth(fcitx::InputContext* ic, void* ctx) {
    if (!ic || !ctx) return;

    const std::string prog = ic->program();
    if (prog.empty() || prog == "gnome-shell") return;

    const auto now = std::chrono::steady_clock::now();
    auto& timestamps = direct_mismatches_[prog];
    timestamps.erase(
        std::remove_if(timestamps.begin(), timestamps.end(),
                       [now](const auto& when) {
                           return (now - when) > std::chrono::seconds(60);
                       }),
        timestamps.end());

    if (!ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText)) return;
    const auto& surrounding = ic->surroundingText();
    if (!surrounding.isValid() || surrounding.cursor() != surrounding.anchor() ||
        surrounding.cursor() <= 0) {
        return;
    }

    char* cur = fcitx5_vnchkey_get_current_word(ctx);
    if (!cur || cur[0] == '\0') {
        if (cur) fcitx5_vnchkey_free_string(cur);
        return;
    }
    std::string expected(cur);
    fcitx5_vnchkey_free_string(cur);

    // Extract UTF-8 prefix before the cursor position (in code points).
    const std::string& full_text = surrounding.text();
    size_t byte_cursor = 0;
    size_t char_count = 0;
    const size_t target_cursor = static_cast<size_t>(surrounding.cursor());
    while (byte_cursor < full_text.size() && char_count < target_cursor) {
        const unsigned char c = static_cast<unsigned char>(full_text[byte_cursor]);
        size_t len = 1;
        if ((c & 0xE0) == 0xC0) len = 2;
        else if ((c & 0xF0) == 0xE0) len = 3;
        else if ((c & 0xF8) == 0xF0) len = 4;
        byte_cursor = std::min(byte_cursor + len, full_text.size());
        ++char_count;
    }

    if (byte_cursor >= expected.size() &&
        full_text.compare(byte_cursor - expected.size(), expected.size(), expected) == 0) {
        return;
    }

    // Document does not match expected composing text: reset composition and record mismatch.
    timestamps.push_back(now);
    fcitx5_vnchkey_reset(ctx);

    if (timestamps.size() >= 3) {
        std::string base_prog = prog;
        auto last_slash = base_prog.find_last_of('/');
        if (last_slash != std::string::npos) {
            base_prog = base_prog.substr(last_slash + 1);
        }
        app_output_modes_[prog] = "Preedit";
        app_output_modes_[base_prog] = "Preedit";
        if (config_remember_app_mode_) {
            saveAppModes();
        }
        last_learned_app_ = prog;
        last_learned_at_ = static_cast<int64_t>(std::time(nullptr));
        timestamps.clear();
        FCITX_INFO() << "vnchKey: auto-switched " << prog
                     << " to Preedit mode after 3 surroundingText mismatches in 60s";
        publishStatus(ic, "Preedit", "auto-learned: 3 surroundingText mismatches in 60s");
    }
}

static std::string jsonEscapeSimple(const std::string& s) {
    std::string out;
    out.reserve(s.size() + 4);
    for (char c : s) {
        if (c == '"' || c == '\\') {
            out.push_back('\\');
            out.push_back(c);
        } else if (c == '\n') {
            out += "\\n";
        } else if (c == '\r') {
            out += "\\r";
        } else if (c == '\t') {
            out += "\\t";
        } else {
            out.push_back(c);
        }
    }
    return out;
}

void VnchkeyEngine::publishStatus(fcitx::InputContext* ic, const std::string& mode, const std::string& reason) {
    if (!ic) return;
    const std::string prog = ic->program();
    if (prog.empty() || prog == "gnome-shell") return;

    const bool cap = ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText);
    const bool valid = cap && ic->surroundingText().isValid();
    size_t recent = 0;
    if (auto it = direct_mismatches_.find(prog); it != direct_mismatches_.end()) {
        recent = it->second.size();
    }

    const std::string key = prog + '|' + mode + '|' + reason + '|' + (cap ? '1' : '0') +
                            (valid ? '1' : '0') + std::to_string(recent) + last_learned_app_;
    const auto now = std::chrono::steady_clock::now();
    if (key == last_status_key_ && (now - last_status_write_) < std::chrono::seconds(5)) {
        return;
    }
    last_status_key_ = key;
    last_status_write_ = now;

    const char* home = getenv("HOME");
    if (!home) return;
    std::string dir = std::string(home) + "/.config/fcitx5/conf";
    std::error_code ec;
    std::filesystem::create_directories(dir, ec);
    std::string path = dir + "/vnchkey-status.json";

    std::ofstream out(path, std::ios::trunc);
    if (!out) return;
    out << "{\n"
        << "  \"program\": \"" << jsonEscapeSimple(prog) << "\",\n"
        << "  \"mode\": \"" << jsonEscapeSimple(mode) << "\",\n"
        << "  \"reason\": \"" << jsonEscapeSimple(reason) << "\",\n"
        << "  \"surrounding_capability\": " << (cap ? "true" : "false") << ",\n"
        << "  \"surrounding_valid\": " << (valid ? "true" : "false") << ",\n"
        << "  \"recent_mismatches\": " << recent << ",\n"
        << "  \"last_learned\": \"" << jsonEscapeSimple(last_learned_app_) << "\",\n"
        << "  \"last_learned_at\": " << last_learned_at_ << ",\n"
        << "  \"updated\": " << static_cast<int64_t>(std::time(nullptr)) << "\n"
        << "}\n";
}

void VnchkeyEngine::recordTrace(fcitx::InputContext* ic, bool sensitive, uint32_t sym, const std::string& mode, const std::string& note) {
    if (!trace_enabled_) return;
    const std::string prog = ic ? ic->program() : "";
    std::ostringstream oss;
    oss << "ts=" << static_cast<int64_t>(std::time(nullptr))
        << " prog=" << (prog.empty() ? "unknown" : prog)
        << " mode=" << mode
        << " key=" << (sensitive ? "hidden" : std::to_string(sym));
    if (!note.empty()) {
        oss << " note=" << note;
    }
    if (trace_ring_.size() >= kMaxTraceEntries) {
        trace_ring_.erase(trace_ring_.begin());
    }
    trace_ring_.push_back(oss.str());
}

void VnchkeyEngine::saveTrace() {
    const char* home = getenv("HOME");
    if (!home) return;
    std::string dir = std::string(home) + "/.config/fcitx5/vnchkey-traces";
    std::error_code ec;
    std::filesystem::create_directories(dir, ec);
    std::string path = dir + "/trace-" + std::to_string(static_cast<int64_t>(std::time(nullptr))) + ".log";
    std::ofstream out(path, std::ios::trunc);
    if (!out) return;
    for (const auto& line : trace_ring_) {
        out << line << "\n";
    }
}

void VnchkeyEngine::loadConfig() {
    const char* home = getenv("HOME");
    if (!home) return;
    std::string path = std::string(home) + "/.config/fcitx5/conf/vnchkey.conf";
    std::ifstream file(path);
    if (file.is_open()) {
        std::string line;
        while (std::getline(file, line)) {
            if (line.rfind("InputMethod=", 0) == 0) {
                std::string val = line.substr(12);
                size_t start = val.find_first_not_of(" \t\"'");
                size_t end = val.find_last_not_of(" \t\"'");
                if (start != std::string::npos && end != std::string::npos) {
                    config_method_ = val.substr(start, end - start + 1);
                }
            } else if (line.rfind("OutputCharset=", 0) == 0) {
                std::string val = line.substr(14);
                size_t start = val.find_first_not_of(" \t\"'");
                size_t end = val.find_last_not_of(" \t\"'");
                if (start != std::string::npos && end != std::string::npos) {
                    config_charset_ = val.substr(start, end - start + 1);
                }
            } else if (line.rfind("OutputMode=", 0) == 0) {
                std::string val = line.substr(11);
                size_t start = val.find_first_not_of(" \t\"'");
                size_t end = val.find_last_not_of(" \t\"'");
                if (start != std::string::npos && end != std::string::npos) {
                    config_output_mode_ = val.substr(start, end - start + 1);
                }
            } else if (line.rfind("RememberAppMode=", 0) == 0) {
                config_remember_app_mode_ = (line.find("False") == std::string::npos);
            } else if (line.rfind("PreeditTooltip=", 0) == 0) {
                config_preedit_tooltip_ = (line.find("False") == std::string::npos);
            } else if (line.rfind("PersistentContextGuard=", 0) == 0) {
                config_persistent_guard_ = (line.find("False") == std::string::npos);
            } else if (line.rfind("SelectAndReplaceWeb=", 0) == 0) {
                config_select_and_replace_web_ = (line.find("False") == std::string::npos && line.find("false") == std::string::npos);
            } else if (line.rfind("EnableWordRescue=", 0) == 0) {
                config_word_rescue_ = (line.find("False") == std::string::npos && line.find("false") == std::string::npos);
            } else if (line.rfind("DirectDelayMs=", 0) == 0) {
                try {
                    config_direct_delay_ms_ = std::stoi(line.substr(14));
                } catch (...) {
                    config_direct_delay_ms_ = 0;
                }
            } else if (line.rfind("IdleTimeoutMs=", 0) == 0) {
                try {
                    config_idle_timeout_ms_ = std::stoull(line.substr(14));
                } catch (...) {
                    config_idle_timeout_ms_ = 0;
                }
            } else if (line.rfind("AutoRestoreEnglish=", 0) == 0) {
                config_auto_restore_ = (line.find("False") == std::string::npos);
            } else if (line.rfind("EnableMacro=", 0) == 0) {
                config_macro_ = (line.find("False") == std::string::npos);
            } else if (line.rfind("CapitalizeMacro=", 0) == 0) {
                // Read into config if needed
            } else if (line.rfind("EscRestoreRaw=", 0) == 0) {
                config_esc_restore_raw_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("FlipShortcut=", 0) == 0) {
                std::string val = line.substr(13);
                size_t start = val.find_first_not_of(" \t\"'");
                size_t end = val.find_last_not_of(" \t\"'");
                if (start != std::string::npos && end != std::string::npos) {
                    config_flip_shortcut_ = val.substr(start, end - start + 1);
                }
            } else if (line.rfind("CaseConverterShortcut=", 0) == 0) {
                std::string val = line.substr(22);
                size_t start = val.find_first_not_of(" \t\"'");
                size_t end = val.find_last_not_of(" \t\"'");
                if (start != std::string::npos && end != std::string::npos) {
                    config_case_converter_shortcut_ = val.substr(start, end - start + 1);
                }
            } else if (line.rfind("SpellCheck=", 0) == 0) {
                config_spell_check_ = (line.find("False") == std::string::npos);
            } else if (line.rfind("EnableDictionary=", 0) == 0) {
                config_dictionary_ = (line.find("False") == std::string::npos);
            } else if (line.rfind("ModernStyle=", 0) == 0) {
                config_modern_style_ = (line.find("False") == std::string::npos && line.find("false") == std::string::npos);
            } else if (line.rfind("BracketTransform=", 0) == 0) {
                config_bracket_transform_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("FastConsonantDoubling=", 0) == 0 || line.rfind("QuickTelex=", 0) == 0) {
                config_quick_telex_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("QuickStartConsonant=", 0) == 0) {
                config_quick_start_consonant_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("QuickEndConsonant=", 0) == 0) {
                config_quick_end_consonant_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("TypeW2U=", 0) == 0) {
                std::string val = line.substr(8);
                if (val.find("Always") != std::string::npos) {
                    config_w2u_ = 1;
                } else if (val.find("Disabled") != std::string::npos) {
                    config_w2u_ = 2;
                } else {
                    config_w2u_ = 0;
                }
            } else if (line.rfind("InitialCaseAnchor=", 0) == 0) {
                config_initial_case_anchor_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("DeveloperMode=", 0) == 0) {
                config_developer_mode_ = (line.find("False") == std::string::npos && line.find("false") == std::string::npos);
            } else if (line.rfind("AllowVietnameseInBacktick=", 0) == 0) {
                config_allow_vietnamese_in_backtick_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("SentenceMomentum=", 0) == 0) {
                config_sentence_momentum_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("AllowForeignConsonants=", 0) == 0) {
                config_allow_foreign_consonants_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("MathContext=", 0) == 0) {
                config_math_context_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("CollisionPrefersVietnamese=", 0) == 0) {
                config_collision_prefers_vietnamese_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("FrequencyDisambiguation=", 0) == 0) {
                config_frequency_disambiguation_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("AutoCapitalize=", 0) == 0 || line.rfind("auto_capitalize=", 0) == 0) {
                config_auto_capitalize_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("AutoSpaceAfterPunctuation=", 0) == 0 || line.rfind("auto_space_after_punctuation=", 0) == 0) {
                config_auto_space_after_punctuation_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("UserVietnameseWords=", 0) == 0) {
                config_user_vietnamese_words_ = line.substr(20);
            } else if (line.rfind("BackspaceBySyllable=", 0) == 0 || line.rfind("backspace_by_syllable=", 0) == 0) {
                config_backspace_by_syllable_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("MacroPreview=", 0) == 0 || line.rfind("macro_preview=", 0) == 0) {
                config_macro_preview_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("TypingTrace=", 0) == 0 || line.rfind("typing_trace=", 0) == 0) {
                trace_enabled_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("HoldEnglishKey=", 0) == 0 || line.rfind("hold_english_key=", 0) == 0) {
                auto eq = line.find('=');
                if (eq != std::string::npos) {
                    config_hold_english_key_ = line.substr(eq + 1);
                }
            } else if (line.rfind("DebugLogging=", 0) == 0 || line.rfind("debug_logging=", 0) == 0) {
                config_debug_logging_ = (line.find("True") != std::string::npos || line.find("true") != std::string::npos);
            } else if (line.rfind("DebugLogPath=", 0) == 0 || line.rfind("debug_log_path=", 0) == 0) {
                auto eq = line.find('=');
                if (eq != std::string::npos) {
                    config_debug_log_path_ = line.substr(eq + 1);
                    while (!config_debug_log_path_.empty() &&
                           (config_debug_log_path_.back() == '\r' || config_debug_log_path_.back() == ' ')) {
                        config_debug_log_path_.pop_back();
                    }
                    size_t first = config_debug_log_path_.find_first_not_of(' ');
                    config_debug_log_path_ = (first == std::string::npos) ? "" : config_debug_log_path_.substr(first);
                }
            } else if (line.rfind("LearnTypingHabits=", 0) == 0) {
                config_learn_typing_habits_ = (line.find("False") == std::string::npos && line.find("false") == std::string::npos);
            } else if (line.rfind("HabitPromoteThreshold=", 0) == 0) {
                try {
                    config_habit_promote_threshold_ = std::max(0, std::stoi(line.substr(22)));
                } catch (...) {
                    config_habit_promote_threshold_ = 0;
                }
            }
        }
    }

    loadAppModes();

    // Load macro table & user dictionary if configured
    std::string macro_path = std::string(home) + "/.config/fcitx5/conf/vnchkey-macro-table.conf";
    {
        std::ifstream macro_check(macro_path);
        if (!macro_check.good()) {
            std::ofstream macro_out(macro_path);
            if (macro_out.is_open()) {
                macro_out
                    << "# Bảng Gõ Tắt (Macros) mặc định của vnchKey\n"
                    << "# Cú pháp: viết_tắt=cụm_từ_đầy_đủ\n"
                    << "# Hỗ trợ biến động: $DATE, $TIME, $YEAR, $NOW, $DATETIME, $WEEKDAY, $CLIPBOARD\n"
                    << "# Bạn có thể tự do thêm, sửa hoặc xóa bất kỳ dòng nào dưới đây.\n"
                    << "bvi=bệnh viện\ncbi=chuẩn bị\nck=chuyển khoản\ncntt=Công Nghệ Thông Tin\n"
                    << "cso=cuộc sống\ncv=công việc\ncx=cũng\ndc=được\nhn=hôm nay\nhp=Hạnh Phúc\n"
                    << "idk=tui hông biết\nkbi=không biết\nkd=Kinh Doanh\nko=không\nkt=kinh tế\n"
                    << "mb=Miền Bắc\nmn=Miền Nam\nmng=mọi người\nmst=mã số thuế\nmt=Miền Tây\n"
                    << "ng=người\nnk=nhập khẩu\nnt=nhắn tin\nnv=Người Việt\nsg=Sài Gòn\n"
                    << "sdt=số điện thoại\nstk=số tài khoản\ntd=Tự Do\ntn=tin nhắn\ntvi=Tiếng Việt\n"
                    << "vc=vợ chồng\nvn=Việt Nam\nxk=xuất khẩu\nxl=xin lỗi\n";
            }
        }
    }
    std::string dict_path = std::string(home) + "/.config/fcitx5/conf/vnchkey-dictionary.conf";

    for (void* ctx : {ctx_auto_, ctx_telex_, ctx_vni_}) {
        if (!ctx) continue;
        fcitx5_vnchkey_load_macros(ctx, macro_path.c_str());
        fcitx5_vnchkey_load_dictionary(ctx, dict_path.c_str());
        fcitx5_vnchkey_set_auto_restore(ctx, config_auto_restore_);
        fcitx5_vnchkey_set_macro_enabled(ctx, config_macro_);
        fcitx5_vnchkey_set_spell_check(ctx, config_spell_check_);
        fcitx5_vnchkey_set_dictionary_enabled(ctx, config_dictionary_);
        fcitx5_vnchkey_set_tone_style(ctx, config_modern_style_ ? 0 : 1);
        fcitx5_vnchkey_set_bracket_transform(ctx, config_bracket_transform_);
        fcitx5_vnchkey_set_quick_telex(ctx, config_quick_telex_);
        fcitx5_vnchkey_set_quick_start_consonant(ctx, config_quick_start_consonant_);
        fcitx5_vnchkey_set_quick_end_consonant(ctx, config_quick_end_consonant_);
        fcitx5_vnchkey_set_w2u(ctx, config_w2u_);
        uint32_t charset_code = (config_charset_.find("Composite") != std::string::npos || config_charset_.find("Tổ hợp") != std::string::npos) ? 1 : 0;
        fcitx5_vnchkey_set_charset(ctx, charset_code);
        fcitx5_vnchkey_set_idle_timeout(ctx, config_idle_timeout_ms_);
        fcitx5_vnchkey_set_initial_case_anchor(ctx, config_initial_case_anchor_);
        fcitx5_vnchkey_set_developer_mode(ctx, config_developer_mode_);
        fcitx5_vnchkey_set_allow_vietnamese_in_backtick(ctx, config_allow_vietnamese_in_backtick_);
        fcitx5_vnchkey_set_sentence_momentum(ctx, config_sentence_momentum_);
        fcitx5_vnchkey_set_allow_foreign_consonants(ctx, config_allow_foreign_consonants_);
        fcitx5_vnchkey_set_math_context(ctx, config_math_context_);
        fcitx5_vnchkey_set_collision_prefers_vietnamese(ctx, config_collision_prefers_vietnamese_);
        fcitx5_vnchkey_set_frequency_disambiguation(ctx, config_frequency_disambiguation_);
        fcitx5_vnchkey_set_auto_capitalize(ctx, config_auto_capitalize_);
        fcitx5_vnchkey_set_auto_space_after_punctuation(ctx, config_auto_space_after_punctuation_);
        fcitx5_vnchkey_set_user_vietnamese_words(ctx, config_user_vietnamese_words_.c_str());
        fcitx5_vnchkey_set_backspace_by_syllable(ctx, config_backspace_by_syllable_);
        fcitx5_vnchkey_set_macro_preview(ctx, config_macro_preview_);
        std::string debug_log_path = config_debug_log_path_.empty()
            ? (std::string(home) + "/vnchkey-debug.log")
            : config_debug_log_path_;
        fcitx5_vnchkey_set_debug_logging(ctx, config_debug_logging_, debug_log_path.c_str());
        fcitx5_vnchkey_set_habit_learning_enabled(ctx, config_learn_typing_habits_);
        fcitx5_vnchkey_set_habit_promote_threshold(ctx, config_habit_promote_threshold_);
    }

    // Check one-shot trace save trigger requested from vnchkey-settings
    if (home) {
        std::string trigger = std::string(home) + "/.config/fcitx5/conf/vnchkey-save-trace.trigger";
        std::error_code tec;
        if (std::filesystem::exists(trigger, tec)) {
            saveTrace();
            std::filesystem::remove(trigger, tec);
        }
    }
}

void VnchkeyEngine::saveConfig() {
    const char* home = getenv("HOME");
    if (!home) return;
    std::string conf_dir = std::string(home) + "/.config/fcitx5/conf";
    std::error_code ec;
    std::filesystem::create_directories(conf_dir, ec);
    std::string path = conf_dir + "/vnchkey.conf";
    
    // Read existing file to preserve other fields
    std::vector<std::string> lines;
    {
        std::ifstream file(path);
        if (file.is_open()) {
            std::string l;
            while (std::getline(file, l)) {
                if (l.rfind("InputMethod=", 0) != 0 &&
                    l.rfind("OutputCharset=", 0) != 0 &&
                    l.rfind("OutputMode=", 0) != 0 &&
                    l.rfind("RememberAppMode=", 0) != 0 &&
                    l.rfind("PreeditTooltip=", 0) != 0 &&
                    l.rfind("PersistentContextGuard=", 0) != 0 &&
                    l.rfind("SelectAndReplaceWeb=", 0) != 0 &&
                    l.rfind("EnableWordRescue=", 0) != 0 &&
                    l.rfind("DirectDelayMs=", 0) != 0 &&
                    l.rfind("IdleTimeoutMs=", 0) != 0 &&
                    l.rfind("AutoRestoreEnglish=", 0) != 0 &&
                    l.rfind("EnableMacro=", 0) != 0 &&
                    l.rfind("EscRestoreRaw=", 0) != 0 &&
                    l.rfind("FlipShortcut=", 0) != 0 &&
                    l.rfind("CaseConverterShortcut=", 0) != 0 &&
                    l.rfind("FastConsonantDoubling=", 0) != 0 &&
                    l.rfind("QuickTelex=", 0) != 0 &&
                    l.rfind("QuickStartConsonant=", 0) != 0 &&
                    l.rfind("QuickEndConsonant=", 0) != 0 &&
                    l.rfind("SpellCheck=", 0) != 0 &&
                    l.rfind("EnableDictionary=", 0) != 0 &&
                    l.rfind("InitialCaseAnchor=", 0) != 0 &&
                    l.rfind("DeveloperMode=", 0) != 0 &&
                    l.rfind("AllowVietnameseInBacktick=", 0) != 0 &&
                    l.rfind("SentenceMomentum=", 0) != 0 &&
                    l.rfind("AllowForeignConsonants=", 0) != 0 &&
                    l.rfind("MathContext=", 0) != 0 &&
                    l.rfind("CollisionPrefersVietnamese=", 0) != 0 &&
                    l.rfind("FrequencyDisambiguation=", 0) != 0 &&
                    l.rfind("AutoCapitalize=", 0) != 0 &&
                    l.rfind("AutoSpaceAfterPunctuation=", 0) != 0 &&
                    l.rfind("auto_space_after_punctuation=", 0) != 0 &&
                    l.rfind("auto_capitalize=", 0) != 0 &&
                    l.rfind("UserVietnameseWords=", 0) != 0 &&
                    l.rfind("BackspaceBySyllable=", 0) != 0 &&
                    l.rfind("backspace_by_syllable=", 0) != 0 &&
                    l.rfind("MacroPreview=", 0) != 0 &&
                    l.rfind("macro_preview=", 0) != 0 &&
                    l.rfind("LearnTypingHabits=", 0) != 0 &&
                    l.rfind("HabitPromoteThreshold=", 0) != 0 &&
                    l.rfind("ModernStyle=", 0) != 0 &&
                    l.rfind("BracketTransform=", 0) != 0 &&
                    l.rfind("TypeW2U=", 0) != 0) {
                    lines.push_back(l);
                }
            }
        }
    }

    std::ofstream out(path);
    if (out.is_open()) {
        for (const auto& l : lines) {
            out << l << "\n";
        }
        out << "InputMethod=" << config_method_ << "\n";
        out << "OutputCharset=" << config_charset_ << "\n";
        out << "OutputMode=" << config_output_mode_ << "\n";
        out << "ModernStyle=" << (config_modern_style_ ? "True" : "False") << "\n";
        out << "BracketTransform=" << (config_bracket_transform_ ? "True" : "False") << "\n";
        const char* w2u_str = (config_w2u_ == 1) ? "Always" : ((config_w2u_ == 2) ? "Disabled" : "Non-Start");
        out << "TypeW2U=" << w2u_str << "\n";
        out << "RememberAppMode=" << (config_remember_app_mode_ ? "True" : "False") << "\n";
        out << "PreeditTooltip=" << (config_preedit_tooltip_ ? "True" : "False") << "\n";
        out << "PersistentContextGuard=" << (config_persistent_guard_ ? "True" : "False") << "\n";
        out << "SelectAndReplaceWeb=" << (config_select_and_replace_web_ ? "True" : "False") << "\n";
        out << "EnableWordRescue=" << (config_word_rescue_ ? "True" : "False") << "\n";
        out << "DirectDelayMs=" << config_direct_delay_ms_ << "\n";
        out << "IdleTimeoutMs=" << config_idle_timeout_ms_ << "\n";
        out << "AutoRestoreEnglish=" << (config_auto_restore_ ? "True" : "False") << "\n";
        out << "EnableMacro=" << (config_macro_ ? "True" : "False") << "\n";
        out << "EscRestoreRaw=" << (config_esc_restore_raw_ ? "True" : "False") << "\n";
        out << "FlipShortcut=" << config_flip_shortcut_ << "\n";
        out << "CaseConverterShortcut=" << config_case_converter_shortcut_ << "\n";
        out << "FastConsonantDoubling=" << (config_quick_telex_ ? "True" : "False") << "\n";
        out << "QuickTelex=" << (config_quick_telex_ ? "True" : "False") << "\n";
        out << "QuickStartConsonant=" << (config_quick_start_consonant_ ? "True" : "False") << "\n";
        out << "QuickEndConsonant=" << (config_quick_end_consonant_ ? "True" : "False") << "\n";
        out << "SpellCheck=" << (config_spell_check_ ? "True" : "False") << "\n";
        out << "EnableDictionary=" << (config_dictionary_ ? "True" : "False") << "\n";
        out << "InitialCaseAnchor=" << (config_initial_case_anchor_ ? "True" : "False") << "\n";
        out << "DeveloperMode=" << (config_developer_mode_ ? "True" : "False") << "\n";
        out << "AllowVietnameseInBacktick=" << (config_allow_vietnamese_in_backtick_ ? "True" : "False") << "\n";
        out << "SentenceMomentum=" << (config_sentence_momentum_ ? "True" : "False") << "\n";
        out << "AllowForeignConsonants=" << (config_allow_foreign_consonants_ ? "True" : "False") << "\n";
        out << "MathContext=" << (config_math_context_ ? "True" : "False") << "\n";
        out << "CollisionPrefersVietnamese=" << (config_collision_prefers_vietnamese_ ? "True" : "False") << "\n";
        out << "FrequencyDisambiguation=" << (config_frequency_disambiguation_ ? "True" : "False") << "\n";
        out << "AutoCapitalize=" << (config_auto_capitalize_ ? "True" : "False") << "\n";
        out << "AutoSpaceAfterPunctuation=" << (config_auto_space_after_punctuation_ ? "True" : "False") << "\n";
        out << "UserVietnameseWords=" << config_user_vietnamese_words_ << "\n";
        out << "BackspaceBySyllable=" << (config_backspace_by_syllable_ ? "True" : "False") << "\n";
        out << "MacroPreview=" << (config_macro_preview_ ? "True" : "False") << "\n";
        out << "DebugLogging=" << (config_debug_logging_ ? "True" : "False") << "\n";
        out << "TypingTrace=" << (trace_enabled_ ? "True" : "False") << "\n";
        out << "HoldEnglishKey=" << config_hold_english_key_ << "\n";
        out << "DebugLogPath=" << config_debug_log_path_ << "\n";
        out << "LearnTypingHabits=" << (config_learn_typing_habits_ ? "True" : "False") << "\n";
        out << "HabitPromoteThreshold=" << config_habit_promote_threshold_ << "\n";
    }
}

void VnchkeyEngine::reloadConfig() {
    loadConfig();
    loadAppModes();
    updateActionState();
    if (ctx_auto_) fcitx5_vnchkey_reset(ctx_auto_);
    if (ctx_telex_) fcitx5_vnchkey_reset(ctx_telex_);
    if (ctx_vni_) fcitx5_vnchkey_reset(ctx_vni_);
}

void* VnchkeyEngine::getContext(const std::string& entryName) {
    FCITX_UNUSED(entryName);
    if (config_method_ == "VNI" || config_method_ == "vni") {
        return ctx_vni_;
    } else if (config_method_ == "Telex" || config_method_ == "telex") {
        return ctx_telex_;
    } else {
        return ctx_auto_;
    }
}

void VnchkeyEngine::keyEvent(const fcitx::InputMethodEntry &entry, fcitx::KeyEvent &keyEvent) {
    if (is_forwarding_) {
        return;
    }

    if (keyEvent.isRelease() || keyEvent.rawKey().isModifier()) {
        return;
    }

    void* ctx = getContext(entry.uniqueName());
    if (!ctx) {
        return;
    }

    auto* ic = keyEvent.inputContext();

    // Persistent Context Guard: check if returning from Java IDE / Wine temporary popup
    if (config_persistent_guard_ && !last_focus_out_prog_.empty()) {
        auto now = std::chrono::steady_clock::now();
        auto diff_ms = std::chrono::duration_cast<std::chrono::milliseconds>(now - last_focus_out_time_).count();
        if (ic && ic->program() == last_focus_out_prog_ && diff_ms <= 350) {
            // Returned to same application within grace period -> keep active buffer!
            last_focus_out_prog_.clear();
        } else if (diff_ms > 350 || (ic && ic->program() != last_focus_out_prog_)) {
            // Grace period expired or switched to a different window
            void* prev_ctx = getContext(last_focus_out_entry_);
            if (prev_ctx) fcitx5_vnchkey_reset(prev_ctx);
            last_focus_out_prog_.clear();
        }
    }

    if (config_hold_english_key_ != "Off" && !config_hold_english_key_.empty()) {
        const auto rawSym = keyEvent.rawKey().sym();
        const bool isHoldKey =
            (config_hold_english_key_ == "RightAlt" && rawSym == FcitxKey_Alt_R) ||
            (config_hold_english_key_ == "RightCtrl" && rawSym == FcitxKey_Control_R) ||
            (config_hold_english_key_ == "RightShift" && rawSym == FcitxKey_Shift_R);
        if (isHoldKey) {
            hold_english_active_ = !keyEvent.isRelease();
            if (hold_english_active_) {
                fcitx5_vnchkey_reset(ctx);
            }
            return;
        }
        if (hold_english_active_) {
            fcitx5_vnchkey_reset(ctx);
            return;
        }
    }

    // Check one-shot trace save trigger requested from vnchkey-settings
    if (const char* home = getenv("HOME")) {
        std::string trigger = std::string(home) + "/.config/fcitx5/conf/vnchkey-save-trace.trigger";
        std::error_code tec;
        if (std::filesystem::exists(trigger, tec)) {
            saveTrace();
            std::filesystem::remove(trigger, tec);
        }
    }

    // Zero-Config Password / PIN / Sensitive Field Protection:
    // Immediately flush any composing buffer and bypass IME completely in password/PIN fields.
    if (isSensitiveContext(ic)) {
        recordTrace(ic, true, keyEvent.rawKey().sym(), "Bypass", "sensitive");
        fcitx5_vnchkey_reset(ctx);
        return;
    }

    std::string mode = getOutputModeForContext(ic);
    if (mode.rfind("Bypass", 0) == 0 || mode == "OFF") {
        recordTrace(ic, false, keyEvent.rawKey().sym(), mode, "bypass");
        fcitx5_vnchkey_reset(ctx);
        return;
    }
    bool isPreeditMode = (mode == "Preedit" || mode == "preedit");
    if (!isPreeditMode) {
        checkDirectHealth(ic, ctx);
        mode = getOutputModeForContext(ic);
        isPreeditMode = (mode == "Preedit" || mode == "preedit");
    }
    publishStatus(ic, isPreeditMode ? "Preedit" : "Direct",
                  (ic && !last_learned_app_.empty() && ic->program() == last_learned_app_)
                      ? "auto-learned"
                      : "configured");

    auto rawKey = keyEvent.rawKey();
    auto states = rawKey.states();
    auto sym = rawKey.sym();
    recordTrace(ic, false, sym, isPreeditMode ? "Preedit" : "Direct", "");

    // Check if candidate list is currently shown for symbol/emoji picker
    // Quick Selection options:
    // 1. Direct number 1..5 ONLY when current word is not a numeric shortcode prefix (to avoid blocking :100: or :check2:)
    // 2. Or explicitly via Ctrl + 1..5 / Alt + 1..5
    // 3. Space atomically commits the highlighted candidate followed by a space (inspired by NexKey).
    if (ic && ic->inputPanel().candidateList()) {
        const bool hasCtrl = states.test(fcitx::KeyState::Ctrl);
        const bool hasAlt = states.test(fcitx::KeyState::Alt);

        if (sym == FcitxKey_space && !hasCtrl && !hasAlt && !states.test(fcitx::KeyState::Shift)) {
            auto clist = ic->inputPanel().candidateList();
            if (clist && clist->size() > 0) {
                int idx = clist->cursorIndex();
                if (idx < 0 || idx >= clist->size()) idx = 0;
                const auto* symCand = dynamic_cast<const SymbolCandidateWord*>(&clist->candidate(idx));
                if (symCand && !symCand->symbol().empty()) {
                    fcitx5_vnchkey_reset(ctx);
                    std::string atomic = symCand->symbol();
                    atomic.push_back(' ');
                    ic->commitString(atomic);
                    ic->inputPanel().reset();
                    ic->updatePreedit();
                    ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
                    keyEvent.filterAndAccept();
                    return;
                }
            }
        }

        if (sym >= FcitxKey_1 && sym <= FcitxKey_5) {
            bool allowNumberSelect = false;
            if (hasCtrl || hasAlt) {
                // Ctrl+1..5 or Alt+1..5 always selects candidate
                allowNumberSelect = true;
            } else if (!states.test(fcitx::KeyState::Shift)) {
                // Check if current word has digit or if any candidate shortcode starts with digit
                char* cur = fcitx5_vnchkey_get_current_word(ctx);
                if (cur) {
                    std::string word(cur);
                    fcitx5_vnchkey_free_string(cur);
                    // If word is just ":", allow digits only if not typing a number like :100
                    // If word has letters (e.g. ":sm"), typing 1..5 selects candidate!
                    // If word starts with digit (e.g. ":1"), digits are passed through to type!
                    bool hasDigitInWord = false;
                    for (size_t i = 1; i < word.length(); ++i) {
                        if (std::isdigit(static_cast<unsigned char>(word[i]))) {
                            hasDigitInWord = true;
                            break;
                        }
                    }
                    if (!hasDigitInWord && word.length() >= 2) {
                        allowNumberSelect = true;
                    }
                }
            }

            if (allowNumberSelect) {
                int selected_idx = sym - FcitxKey_1;
                auto clist = ic->inputPanel().candidateList();
                if (clist && selected_idx < clist->size()) {
                    const auto& cand = clist->candidate(selected_idx);
                    cand.select(ic);
                    keyEvent.filterAndAccept();
                    return;
                }
            }
        }
    }

    // Flip Word shortcut: instantly toggle between Vietnamese and raw strokes
    // Options: "Ctrl+Shift+Z", "Alt+X", "Ctrl+Alt+Z", or "Disabled"
    bool isFlipWord = false;
    if (config_flip_shortcut_ == "Ctrl+Shift+Z") {
        isFlipWord = states.test(fcitx::KeyState::Ctrl) &&
                     states.test(fcitx::KeyState::Shift) &&
                     !states.test(fcitx::KeyState::Alt) &&
                     (sym == FcitxKey_Z || sym == FcitxKey_z);
    } else if (config_flip_shortcut_ == "Alt+X") {
        isFlipWord = states.test(fcitx::KeyState::Alt) &&
                     !states.test(fcitx::KeyState::Ctrl) &&
                     !states.test(fcitx::KeyState::Shift) &&
                     (sym == FcitxKey_X || sym == FcitxKey_x);
    } else if (config_flip_shortcut_ == "Ctrl+Alt+Z") {
        isFlipWord = states.test(fcitx::KeyState::Ctrl) &&
                     states.test(fcitx::KeyState::Alt) &&
                     !states.test(fcitx::KeyState::Shift) &&
                     (sym == FcitxKey_Z || sym == FcitxKey_z);
    }
    if (isFlipWord && fcitx5_vnchkey_has_active_word(ctx)) {
        size_t bs = 0;
        char* commitText = nullptr;
        if (fcitx5_vnchkey_flip_word(ctx, &bs, &commitText) != 0) {
            std::string prog = ic ? ic->program() : "";
            if (isPreeditMode && ic) {
                char* cur = fcitx5_vnchkey_get_current_word(ctx);
                if (cur && cur[0] != '\0') {
                    fcitx::Text text(cur, fcitx::TextFormatFlag::Underline);
                    const bool use_server_tooltip = config_preedit_tooltip_ || isWpsOffice(prog);
                    if (use_server_tooltip) {
                        ic->inputPanel().setClientPreedit(fcitx::Text());
                        ic->inputPanel().setPreedit(fcitx::Text());
                        ic->inputPanel().setAuxUp(text);
                    } else {
                        ic->inputPanel().setClientPreedit(text);
                        ic->inputPanel().setPreedit(fcitx::Text());
                        ic->inputPanel().setAuxUp(fcitx::Text());
                    }
                    ic->inputPanel().setCandidateList(nullptr);
                    ic->updatePreedit();
                    ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
                    fcitx5_vnchkey_free_string(cur);
                }
            } else if (ic) {
                is_forwarding_ = true;
                for (size_t i = 0; i < bs; ++i) {
                    ic->forwardKey(fcitx::Key(FcitxKey_BackSpace));
                }
                is_forwarding_ = false;
                if (commitText && commitText[0] != '\0') {
                    ic->commitString(commitText);
                }
            }
            if (commitText) {
                fcitx5_vnchkey_free_string(commitText);
            }
            keyEvent.filterAndAccept();
            return;
        }
    }

    // Case Converter shortcut: instantly cycle casing (lower -> UPPER -> Title Case)
    // Works either on currently composing active word, or on highlighted/selected text via SurroundingText!
    // Configurable options: "Ctrl+Shift+U", "Ctrl+Shift+C", "Alt+C", "Ctrl+Alt+U", or "Disabled"
    bool isCaseConverter = false;
    if (config_case_converter_shortcut_ == "Ctrl+Shift+U") {
        isCaseConverter = states.test(fcitx::KeyState::Ctrl) &&
                          states.test(fcitx::KeyState::Shift) &&
                          !states.test(fcitx::KeyState::Alt) &&
                          (sym == FcitxKey_U || sym == FcitxKey_u);
    } else if (config_case_converter_shortcut_ == "Ctrl+Shift+C") {
        isCaseConverter = states.test(fcitx::KeyState::Ctrl) &&
                          states.test(fcitx::KeyState::Shift) &&
                          !states.test(fcitx::KeyState::Alt) &&
                          (sym == FcitxKey_C || sym == FcitxKey_c);
    } else if (config_case_converter_shortcut_ == "Alt+C") {
        isCaseConverter = states.test(fcitx::KeyState::Alt) &&
                          !states.test(fcitx::KeyState::Ctrl) &&
                          !states.test(fcitx::KeyState::Shift) &&
                          (sym == FcitxKey_C || sym == FcitxKey_c);
    } else if (config_case_converter_shortcut_ == "Ctrl+Alt+U") {
        isCaseConverter = states.test(fcitx::KeyState::Ctrl) &&
                          states.test(fcitx::KeyState::Alt) &&
                          !states.test(fcitx::KeyState::Shift) &&
                          (sym == FcitxKey_U || sym == FcitxKey_u);
    }

    if (isCaseConverter) {
        // Priority 1: If there is an active composing word
        if (fcitx5_vnchkey_has_active_word(ctx)) {
            size_t bs = 0;
            char* commitText = nullptr;
            if (fcitx5_vnchkey_cycle_word_case(ctx, &bs, &commitText) != 0) {
                std::string prog = ic ? ic->program() : "";
                if (isPreeditMode && ic) {
                    char* cur = fcitx5_vnchkey_get_current_word(ctx);
                    if (cur && cur[0] != '\0') {
                        fcitx::Text text(cur, fcitx::TextFormatFlag::Underline);
                        const bool use_server_tooltip = config_preedit_tooltip_ || isWpsOffice(prog);
                        if (use_server_tooltip) {
                            ic->inputPanel().setClientPreedit(fcitx::Text());
                            ic->inputPanel().setPreedit(fcitx::Text());
                            ic->inputPanel().setAuxUp(text);
                        } else {
                            ic->inputPanel().setClientPreedit(text);
                            ic->inputPanel().setPreedit(fcitx::Text());
                            ic->inputPanel().setAuxUp(fcitx::Text());
                        }
                        ic->inputPanel().setCandidateList(nullptr);
                        ic->updatePreedit();
                        ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
                        fcitx5_vnchkey_free_string(cur);
                    }
                } else if (ic) {
                    is_forwarding_ = true;
                    for (size_t i = 0; i < bs; ++i) {
                        ic->forwardKey(fcitx::Key(FcitxKey_BackSpace));
                    }
                    is_forwarding_ = false;
                    if (commitText && commitText[0] != '\0') {
                        ic->commitString(commitText);
                    }
                }
                if (commitText) {
                    fcitx5_vnchkey_free_string(commitText);
                }
                keyEvent.filterAndAccept();
                return;
            }
        }
        // Priority 2: If there is a selection in surrounding text
        else if (ic && ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText) &&
                 ic->surroundingText().isValid()) {
            const auto& surrounding = ic->surroundingText();
            if (surrounding.cursor() >= 0 && surrounding.anchor() >= 0 && surrounding.cursor() != surrounding.anchor()) {
                std::string sel = surrounding.selectedText();
                if (!sel.empty() && sel.length() <= 1024) {
                    char* cased = nullptr;
                    if (fcitx5_vnchkey_cycle_text_case(sel.c_str(), &cased)) {
                        if (cased && std::string(cased) != sel) {
                            int start = std::min(surrounding.cursor(), surrounding.anchor());
                            int end = std::max(surrounding.cursor(), surrounding.anchor());
                            int sel_len = end - start;
                            int offset = start - surrounding.cursor();
                            ic->deleteSurroundingText(offset, sel_len);
                            ic->commitString(cased);
                            fcitx5_vnchkey_free_string(cased);
                            fcitx5_vnchkey_reset(ctx);
                            keyEvent.filterAndAccept();
                            return;
                        }
                        if (cased) {
                            fcitx5_vnchkey_free_string(cased);
                        }
                    }
                }
            }
        }
    }

    // Track Left / Right arrows for LabanKey-style post-commit caret editing (Direct Mode)
    if (!isPreeditMode && (sym == FcitxKey_Left || sym == FcitxKey_Right)) {
        const bool hasMod = states.test(fcitx::KeyState::Ctrl) ||
                            states.test(fcitx::KeyState::Alt) ||
                            states.test(fcitx::KeyState::Super) ||
                            states.test(fcitx::KeyState::Shift);
        if (!hasMod && !fcitx5_vnchkey_has_active_word(ctx)) {
            if (sym == FcitxKey_Left) {
                caret_back_ += 1;
            } else if (caret_back_ > 0) {
                caret_back_ -= 1;
            }
            return;
        }
        caret_back_ = 0;
        fcitx5_vnchkey_reset(ctx);
        return;
    }

    // Pass through combination shortcuts (Ctrl, Alt, Super) and other navigation/cursor keys
    if (states.test(fcitx::KeyState::Ctrl) ||
        states.test(fcitx::KeyState::Alt) ||
        states.test(fcitx::KeyState::Super) ||
        keyEvent.key().isCursorMove() ||
        sym == FcitxKey_Tab ||
        sym == FcitxKey_KP_Tab ||
        sym == FcitxKey_ISO_Left_Tab ||
        sym == FcitxKey_Delete) {
        caret_back_ = 0;
        if (isPreeditMode && ic && fcitx5_vnchkey_has_active_word(ctx)) {
            // Commit preedit buffer before cursor navigation
            char* cur = fcitx5_vnchkey_get_current_word(ctx);
            if (cur && cur[0] != '\0') {
                ic->commitString(cur);
                fcitx5_vnchkey_free_string(cur);
            }
            ic->inputPanel().reset();
            ic->updatePreedit();
            ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
        }
        fcitx5_vnchkey_reset(ctx);
        return;
    }

    // Word Rescue Undo (Escape or Backspace immediately after On-Activation rescue)
    if (!last_rescue_raw_.empty()) {
        if (sym == FcitxKey_Escape || sym == FcitxKey_BackSpace) {
            if (ic) {
                size_t conv_chars = utf8CharCount(last_rescue_converted_);
                if (ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText) &&
                    ic->surroundingText().isValid()) {
                    ic->deleteSurroundingText(-static_cast<int>(conv_chars), conv_chars);
                } else {
                    bool is_web = isWebApp(ic->program());
                    is_forwarding_ = true;
                    if (config_select_and_replace_web_ && is_web) {
                        for (size_t i = 0; i < conv_chars; ++i) {
                            ic->forwardKey(fcitx::Key(FcitxKey_Left, fcitx::KeyState::Shift));
                        }
                    } else {
                        for (size_t i = 0; i < conv_chars; ++i) {
                            ic->forwardKey(fcitx::Key(FcitxKey_BackSpace));
                        }
                    }
                    is_forwarding_ = false;
                }
                ic->commitString(last_rescue_raw_);
            }
            last_rescue_raw_.clear();
            last_rescue_converted_.clear();
            keyEvent.filterAndAccept();
            return;
        }
        last_rescue_raw_.clear();
        last_rescue_converted_.clear();
    }

    // Escape key handling:
    // - If config_esc_restore_raw_ is true (Gõ Nhanh / UniKey style):
    //   Bare Escape reverts active composing word to raw typed strokes.
    // - If config_esc_restore_raw_ is false (Default / Neovim-friendly mode):
    //   Shift + Escape reverts to raw typed strokes, while bare Escape passes directly to app (so Neovim exits INSERT mode on 1st press!)
    if (sym == FcitxKey_Escape) {
        const bool isShiftEscape = states.test(fcitx::KeyState::Shift);
        const bool shouldUndoToRaw = (config_esc_restore_raw_ && !isShiftEscape) || isShiftEscape;

        if (shouldUndoToRaw && fcitx5_vnchkey_has_active_word(ctx)) {
            size_t esc_bs = 0;
            char* esc_commit = nullptr;
            if (fcitx5_vnchkey_undo_escape(ctx, &esc_bs, &esc_commit)) {
                if (isPreeditMode && ic) {
                    // In Preedit Mode, replace preedit with raw word or update preedit
                    char* cur = fcitx5_vnchkey_get_current_word(ctx);
                    if (cur && cur[0] != '\0') {
                        std::string prog = ic->program();
                        fcitx::Text text(cur, fcitx::TextFormatFlag::Underline);
                        const bool use_server_tooltip = config_preedit_tooltip_ || isWpsOffice(prog);
                        if (use_server_tooltip) {
                            ic->inputPanel().setClientPreedit(fcitx::Text());
                            ic->inputPanel().setPreedit(fcitx::Text());
                            ic->inputPanel().setAuxUp(text);
                        } else {
                            ic->inputPanel().setClientPreedit(text);
                            ic->inputPanel().setPreedit(fcitx::Text());
                            ic->inputPanel().setAuxUp(fcitx::Text());
                        }
                        ic->inputPanel().setCandidateList(nullptr);
                        ic->updatePreedit();
                        ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
                        fcitx5_vnchkey_free_string(cur);
                    }
                } else if (ic) {
                    if (esc_bs > 0) {
                        if (ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText) &&
                            ic->surroundingText().isValid()) {
                            ic->deleteSurroundingText(-static_cast<int>(esc_bs), esc_bs);
                        } else {
                            bool is_web = isWebApp(ic->program());
                            is_forwarding_ = true;
                            if (config_select_and_replace_web_ && is_web && esc_commit && esc_commit[0] != '\0') {
                                for (size_t i = 0; i < esc_bs; ++i) {
                                    ic->forwardKey(fcitx::Key(FcitxKey_Left, fcitx::KeyState::Shift));
                                }
                            } else {
                                for (size_t i = 0; i < esc_bs; ++i) {
                                    ic->forwardKey(fcitx::Key(FcitxKey_BackSpace));
                                }
                            }
                            is_forwarding_ = false;
                        }
                    }
                    if (esc_commit && esc_commit[0] != '\0') {
                        ic->commitString(esc_commit);
                    }
                }
                if (esc_commit) {
                    fcitx5_vnchkey_free_string(esc_commit);
                }
                keyEvent.filterAndAccept();
                return;
            }
        }

        // Bare Escape: commit active Preedit word if any, reset engine buffer, and let Escape pass through to Neovim/App!
        if (isPreeditMode && ic && fcitx5_vnchkey_has_active_word(ctx)) {
            char* cur = fcitx5_vnchkey_get_current_word(ctx);
            if (cur && cur[0] != '\0') {
                ic->commitString(cur);
                fcitx5_vnchkey_free_string(cur);
            }
            ic->inputPanel().reset();
            ic->updatePreedit();
            ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
        }

        fcitx5_vnchkey_reset(ctx);
        return;
    }

    // Return/Enter key
    if (sym == FcitxKey_Return || sym == FcitxKey_KP_Enter) {
        if (isPreeditMode && ic && fcitx5_vnchkey_has_active_word(ctx)) {
            // Commit-before-hide (Bamboo / Dokey style):
            // Commit preedit buffer FIRST, then reset panel and consume Enter event
            // to completely prevent double-word / repeated text in Chat apps (Zalo, Slack, Telegram, Messenger).
            char* cur = fcitx5_vnchkey_get_current_word(ctx);
            if (cur && cur[0] != '\0') {
                ic->commitString(cur);
                fcitx5_vnchkey_free_string(cur);
            }
            ic->inputPanel().reset();
            ic->updatePreedit();
            ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
            fcitx5_vnchkey_reset(ctx);
            keyEvent.filterAndAccept();
            return;
        }
        fcitx5_vnchkey_reset(ctx);
        return;
    }

    // Backspace handling
    if (sym == FcitxKey_BackSpace) {
        if (caret_back_ > 0) {
            caret_back_ = 0;
            fcitx5_vnchkey_reset(ctx);
            return;
        }
        // Macro Undo (OpenViet style): if previous action was a macro expansion and user presses Backspace immediately,
        // revert the expansion back to the original abbreviation strokes.
        size_t undo_bs = 0;
        char* undo_commit = nullptr;
        if (fcitx5_vnchkey_undo_macro(ctx, &undo_bs, &undo_commit)) {
            if (ic) {
                if (undo_bs > 0) {
                    if (ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText) &&
                        ic->surroundingText().isValid()) {
                        ic->deleteSurroundingText(-static_cast<int>(undo_bs), undo_bs);
                    } else {
                        bool is_web = isWebApp(ic->program());
                        is_forwarding_ = true;
                        if (config_select_and_replace_web_ && is_web && undo_commit && undo_commit[0] != '\0') {
                            for (size_t i = 0; i < undo_bs; ++i) {
                                ic->forwardKey(fcitx::Key(FcitxKey_Left, fcitx::KeyState::Shift));
                            }
                        } else {
                            for (size_t i = 0; i < undo_bs; ++i) {
                                ic->forwardKey(fcitx::Key(FcitxKey_BackSpace));
                            }
                        }
                        is_forwarding_ = false;
                    }
                }
                bool put_on_preedit = isPreeditMode && fcitx5_vnchkey_has_active_word(ctx) &&
                                      undo_commit && undo_commit[0] != '\0';
                if (put_on_preedit) {
                    fcitx::Text text(undo_commit, fcitx::TextFormatFlag::Underline);
                    const bool show_tooltip = config_preedit_tooltip_ || isWpsOffice(ic->program());
                    if (show_tooltip) {
                        ic->inputPanel().setClientPreedit(fcitx::Text());
                        ic->inputPanel().setPreedit(fcitx::Text());
                        ic->inputPanel().setAuxUp(text);
                    } else {
                        ic->inputPanel().setClientPreedit(text);
                        ic->inputPanel().setPreedit(fcitx::Text());
                        ic->inputPanel().setAuxUp(fcitx::Text());
                    }
                    ic->updatePreedit();
                    ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
                } else {
                    if (undo_commit && undo_commit[0] != '\0') {
                        ic->commitString(undo_commit);
                    }
                    if (isPreeditMode) {
                        ic->inputPanel().reset();
                        ic->updatePreedit();
                        ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
                    }
                }
            }
            if (undo_commit) {
                fcitx5_vnchkey_free_string(undo_commit);
            }
            keyEvent.filterAndAccept();
            return;
        }

        if (isPreeditMode && ic) {
            // Only intercept Backspace in Preedit if there is an active word being composed.
            // If the buffer is empty, reset and let the app handle Backspace natively
            // instead of reopening history words into Preedit.
            if (!fcitx5_vnchkey_has_active_word(ctx)) {
                fcitx5_vnchkey_reset(ctx);
                return;
            }

            fcitx5_vnchkey_handle_backspace(ctx);
            if (fcitx5_vnchkey_has_active_word(ctx)) {
                char* cur = fcitx5_vnchkey_get_current_word(ctx);
                if (cur && cur[0] != '\0') {
                    fcitx::Text text(cur, fcitx::TextFormatFlag::Underline);
                    const bool show_tooltip = config_preedit_tooltip_ || isWpsOffice(ic->program());
                    if (show_tooltip) {
                        ic->inputPanel().setClientPreedit(fcitx::Text());
                        ic->inputPanel().setPreedit(fcitx::Text());
                        ic->inputPanel().setAuxUp(text);
                    } else {
                        ic->inputPanel().setClientPreedit(text);
                        ic->inputPanel().setPreedit(fcitx::Text());
                        ic->inputPanel().setAuxUp(fcitx::Text());
                    }
                    const bool has_cand = (cur[0] == ':' && std::strlen(cur) > 1);
                    if (has_cand || ic->inputPanel().candidateList()) {
                        updateSymbolCandidates(ic, ctx, cur);
                    }
                    ic->updatePreedit();
                    if (show_tooltip || has_cand || ic->inputPanel().candidateList()) {
                        ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
                    }
                    fcitx5_vnchkey_free_string(cur);
                } else {
                    if (cur) {
                        fcitx5_vnchkey_free_string(cur);
                    }
                    ic->inputPanel().reset();
                    ic->updatePreedit();
                    ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
                }
            } else {
                ic->inputPanel().reset();
                ic->updatePreedit();
                ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
            }
            keyEvent.filterAndAccept();
            return;
        }

        // Direct Mode: sync engine state; if backspace-by-syllable is active,
        // delete the whole composing syllable from the app.
        char* cur_before = fcitx5_vnchkey_get_current_word(ctx);
        std::string cur_before_str = cur_before ? cur_before : "";
        if (cur_before) {
            fcitx5_vnchkey_free_string(cur_before);
        }

        bool reopened = fcitx5_vnchkey_handle_backspace(ctx);
        if (reopened) {
            is_reopened_word_ = true;
        } else if (config_backspace_by_syllable_ && !cur_before_str.empty() && !is_reopened_word_) {
            size_t char_len = utf8CharCount(cur_before_str);
            if (ic && char_len > 0) {
                // Physical BackSpace already consumed by us; remove entire syllable.
                if (ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText) &&
                    ic->surroundingText().isValid()) {
                    ic->deleteSurroundingText(-static_cast<int>(char_len), static_cast<unsigned int>(char_len));
                } else {
                    is_forwarding_ = true;
                    for (size_t i = 0; i < char_len; ++i) {
                        ic->forwardKey(fcitx::Key(FcitxKey_BackSpace));
                    }
                    is_forwarding_ = false;
                }
            }
            if (ic) {
                ic->inputPanel().reset();
                ic->updatePreedit();
                ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
            }
            keyEvent.filterAndAccept();
            return;
        } else if (cur_before_str.empty() || !fcitx5_vnchkey_has_active_word(ctx)) {
            is_reopened_word_ = false;
        }

        if (ic) {
            char* cur = fcitx5_vnchkey_get_current_word(ctx);
            if (cur) {
                updateSymbolCandidates(ic, ctx, cur);
                ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
                fcitx5_vnchkey_free_string(cur);
            } else if (ic->inputPanel().candidateList()) {
                ic->inputPanel().setCandidateList(nullptr);
                ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
            }
        }
        // Let the physical BackSpace pass through to the app for normal single-char deletion.
        return;
    }

    // Normalize numpad digits and space (matching fcitx5-lilypad)
    if (sym >= FcitxKey_KP_0 && sym <= FcitxKey_KP_9) {
        sym = static_cast<fcitx::KeySym>(FcitxKey_0 + (sym - FcitxKey_KP_0));
    } else if (sym == FcitxKey_KP_Space) {
        sym = FcitxKey_space;
    }

    uint32_t ch = fcitx::Key::keySymToUnicode(sym);
    if (ch == 0) {
        return;
    }

    // Feature: Cứu Dấu (Selection Accent Rescue - Ngó Sen style)
    // If text is currently highlighted / selected and the key pressed is a tone/diacritic modifier,
    // transform the selected word with the diacritic instead of typing over it!
    if (config_word_rescue_ && ic &&
        ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText) &&
        ic->surroundingText().isValid()) {
        const auto& surrounding = ic->surroundingText();
        if (surrounding.cursor() >= 0 && surrounding.anchor() >= 0 && surrounding.cursor() != surrounding.anchor()) {
            std::string sel = surrounding.selectedText();
            if (!sel.empty() && sel.length() <= 80) {
                char* transformed = nullptr;
                if (fcitx5_vnchkey_apply_accent_to_selection(ctx, sel.c_str(), ch, &transformed)) {
                    if (transformed && std::string(transformed) != sel) {
                        int start = std::min(surrounding.cursor(), surrounding.anchor());
                        int end = std::max(surrounding.cursor(), surrounding.anchor());
                        int sel_len = end - start;
                        int offset = start - surrounding.cursor();
                        ic->deleteSurroundingText(offset, sel_len);
                        ic->commitString(transformed);
                        fcitx5_vnchkey_free_string(transformed);
                        keyEvent.filterAndAccept();
                        return;
                    }
                    if (transformed) {
                        fcitx5_vnchkey_free_string(transformed);
                    }
                }
            }
        }
    }

    auto now = std::chrono::steady_clock::now();
    double timestamp_ms = std::chrono::duration<double, std::milli>(now.time_since_epoch()).count();
    (void)timestamp_ms;

    size_t out_backspaces = 0;
    char* out_commit = nullptr;

    if (!isPreeditMode && caret_back_ > 0) {
        size_t edit_bs = 0;
        size_t edit_fwd = 0;
        char* edit_commit = nullptr;
        size_t new_caret_back = 0;
        if (fcitx5_vnchkey_edit_at_caret(
                ctx, caret_back_, ch, &edit_bs, &edit_fwd, &edit_commit, &new_caret_back)) {
            caret_back_ = new_caret_back;
            if (ic) {
                if (ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText) &&
                    ic->surroundingText().isValid()) {
                    if (edit_fwd > 0) {
                        ic->deleteSurroundingText(0, static_cast<unsigned int>(edit_fwd));
                    }
                    if (edit_bs > 0) {
                        ic->deleteSurroundingText(
                            -static_cast<int>(edit_bs), static_cast<unsigned int>(edit_bs));
                    }
                } else {
                    is_forwarding_ = true;
                    for (size_t i = 0; i < edit_fwd; ++i) {
                        ic->forwardKey(fcitx::Key(FcitxKey_Delete));
                    }
                    for (size_t i = 0; i < edit_bs; ++i) {
                        ic->forwardKey(fcitx::Key(FcitxKey_BackSpace));
                    }
                    is_forwarding_ = false;
                }
                if (edit_commit && edit_commit[0] != '\0') {
                    ic->commitString(edit_commit);
                }
            }
            if (edit_commit) {
                fcitx5_vnchkey_free_string(edit_commit);
            }
            keyEvent.filterAndAccept();
            return;
        }
        caret_back_ = 0;
        fcitx5_vnchkey_reset(ctx);
    } else if (!isPreeditMode &&
               !fcitx5_vnchkey_has_active_word(ctx) &&
               ic &&
               ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText) &&
               ic->surroundingText().isValid()) {
        const auto& st = ic->surroundingText();
        const std::string& full_text = st.text();
        unsigned int cursor_chars = st.cursor();
        // Convert UTF-8 char offset `cursor_chars` to byte offset
        size_t byte_pos = 0;
        unsigned int seen_chars = 0;
        while (byte_pos < full_text.size() && seen_chars < cursor_chars) {
            unsigned char b = static_cast<unsigned char>(full_text[byte_pos]);
            size_t char_len = (b < 0x80) ? 1 : ((b & 0xE0) == 0xC0) ? 2 : ((b & 0xF0) == 0xE0) ? 3 : 4;
            byte_pos = std::min(full_text.size(), byte_pos + char_len);
            ++seen_chars;
        }
        std::string before_caret = full_text.substr(0, byte_pos);
        std::string after_caret = full_text.substr(byte_pos);
        size_t edit_bs = 0;
        size_t edit_fwd = 0;
        char* edit_commit = nullptr;
        if (fcitx5_vnchkey_edit_at_surrounding_text(
                ctx, before_caret.c_str(), after_caret.c_str(), ch, &edit_bs, &edit_fwd, &edit_commit)) {
            if (edit_fwd > 0) {
                ic->deleteSurroundingText(0, static_cast<unsigned int>(edit_fwd));
            }
            if (edit_bs > 0) {
                ic->deleteSurroundingText(
                    -static_cast<int>(edit_bs), static_cast<unsigned int>(edit_bs));
            }
            if (edit_commit && edit_commit[0] != '\0') {
                ic->commitString(edit_commit);
            }
            if (edit_commit) {
                fcitx5_vnchkey_free_string(edit_commit);
            }
            keyEvent.filterAndAccept();
            return;
        }
    }

    int consumed = fcitx5_vnchkey_process_key(ctx, ch, timestamp_ms, &out_backspaces, &out_commit);

    if (::access("/tmp/vnchkey-inspector.lock", F_OK) == 0) {
        if (char* state_cstr = fcitx5_vnchkey_inspect_state(ctx)) {
            if (FILE* f = std::fopen("/tmp/vnchkey-inspector.txt.tmp", "w")) {
                std::fputs(state_cstr, f);
                std::fclose(f);
                std::rename("/tmp/vnchkey-inspector.txt.tmp", "/tmp/vnchkey-inspector.txt");
            }
            if (FILE* logf = std::fopen("/tmp/vnchkey-inspector.log", "a")) {
                std::fprintf(logf, "[key=0x%x] %s\n", static_cast<unsigned int>(ch), state_cstr);
                std::fclose(logf);
            }
            fcitx5_vnchkey_free_string(state_cstr);
        }
    }

    // Selection cleanup: only clear an active selection (e.g. browser URL bar autocomplete)
    // when the keystroke was actually consumed and replaces text.
    if (consumed != 0 && out_backspaces > 0 && ic && ic->surroundingText().isValid()) {
        const auto& surrounding = ic->surroundingText();
        int cur = surrounding.cursor();
        int anc = surrounding.anchor();
        if (cur >= 0 && anc >= 0 && cur != anc) {
            int start = std::min(cur, anc);
            int end = std::max(cur, anc);
            unsigned int sel_len = static_cast<unsigned int>(end - start);
            if (sel_len > 0) {
                int offset = start - cur;
                ic->deleteSurroundingText(offset, sel_len);
            }
        }
    }

    if (isPreeditMode && ic) {
        char* completed = fcitx5_vnchkey_get_completed_word(ctx);
        if (completed) {
            // Word finalized (delimiter, punctuation, macro expansion)
            if (completed[0] != '\0') {
                ic->commitString(completed);
            }
            fcitx5_vnchkey_free_string(completed);
            ic->inputPanel().reset();
            ic->updatePreedit();
            ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
            keyEvent.filterAndAccept();
        } else if (fcitx5_vnchkey_has_active_word(ctx)) {
            // Active word being composed inline with underline
            char* cur = fcitx5_vnchkey_get_current_word(ctx);
            if (cur && cur[0] != '\0') {
                fcitx::Text text(cur, fcitx::TextFormatFlag::Underline);
                const bool use_server_tooltip = config_preedit_tooltip_ || isWpsOffice(ic->program());
                if (use_server_tooltip) {
                    ic->inputPanel().setClientPreedit(fcitx::Text());
                    ic->inputPanel().setPreedit(fcitx::Text());
                    ic->inputPanel().setAuxUp(text);
                } else {
                    ic->inputPanel().setClientPreedit(text);
                    ic->inputPanel().setPreedit(fcitx::Text());
                    ic->inputPanel().setAuxUp(fcitx::Text());
                }
                updateSymbolCandidates(ic, ctx, cur);
                ic->updatePreedit();
                ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
                fcitx5_vnchkey_free_string(cur);
            }
            keyEvent.filterAndAccept();
        } else {
            if (consumed) {
                if (out_commit && out_commit[0] != '\0') {
                    std::string text(out_commit);
                    size_t move_left = 0;
                    const size_t pos_cursor = text.find("{cursor}");
                    const size_t pos_pipe = text.find("$|");
                    size_t marker_pos = std::string::npos;
                    size_t marker_len = 0;
                    if (pos_cursor != std::string::npos && (pos_pipe == std::string::npos || pos_cursor <= pos_pipe)) {
                        marker_pos = pos_cursor;
                        marker_len = 8; // strlen("{cursor}")
                    } else if (pos_pipe != std::string::npos) {
                        marker_pos = pos_pipe;
                        marker_len = 2; // strlen("$|")
                    }
                    if (marker_pos != std::string::npos) {
                        const std::string after = text.substr(marker_pos + marker_len);
                        move_left = utf8CharCount(after);
                        text.erase(marker_pos, marker_len);
                    }
                    ic->commitString(text);
                    if (move_left > 0) {
                        is_forwarding_ = true;
                        for (size_t i = 0; i < move_left; ++i) {
                            ic->forwardKey(fcitx::Key(FcitxKey_Left));
                        }
                        is_forwarding_ = false;
                    }
                }
                keyEvent.filterAndAccept();
            }
            ic->inputPanel().reset();
            ic->updatePreedit();
            ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
        }
    } else {
        // Direct Mode: micro-diff backspaces + suffix commit
        if (consumed) {
            if (ic) {
                if (out_backspaces > 0) {
                    if (ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText) &&
                        ic->surroundingText().isValid()) {
                        ic->deleteSurroundingText(-static_cast<int>(out_backspaces), out_backspaces);
                    } else {
                        bool is_web = isWebApp(ic->program());

                        is_forwarding_ = true;
                        if (config_select_and_replace_web_ && is_web) {
                            // Dokey Innovation: Select-and-Replace (Shift + Left Arrow)
                            // Overcomes ProseMirror, Notion, Slack, and React virtual DOM Backspace suppression!
                            for (size_t i = 0; i < out_backspaces; ++i) {
                                ic->forwardKey(fcitx::Key(FcitxKey_Left, fcitx::KeyState::Shift));
                            }
                        } else {
                            for (size_t i = 0; i < out_backspaces; ++i) {
                                ic->forwardKey(fcitx::Key(FcitxKey_BackSpace));
                            }
                        }
                        is_forwarding_ = false;

                        // Adaptive Micro-Pause: allow browser JavaScript event loop / DOM to settle
                        int effective_delay = config_direct_delay_ms_;
                        if (effective_delay <= 0 && is_web) {
                            effective_delay = 4; // 4ms is ideal for web DOM cursor settlement
                        }
                        if (effective_delay > 0) {
                            std::this_thread::sleep_for(std::chrono::milliseconds(effective_delay));
                        }
                    }
                }

                if (out_commit && out_commit[0] != '\0') {
                    std::string text(out_commit);
                    size_t move_left = 0;
                    const size_t pos_cursor = text.find("{cursor}");
                    const size_t pos_pipe = text.find("$|");
                    size_t marker_pos = std::string::npos;
                    size_t marker_len = 0;
                    if (pos_cursor != std::string::npos && (pos_pipe == std::string::npos || pos_cursor <= pos_pipe)) {
                        marker_pos = pos_cursor;
                        marker_len = 8; // strlen("{cursor}")
                    } else if (pos_pipe != std::string::npos) {
                        marker_pos = pos_pipe;
                        marker_len = 2; // strlen("$|")
                    }
                    if (marker_pos != std::string::npos) {
                        const std::string after = text.substr(marker_pos + marker_len);
                        move_left = utf8CharCount(after);
                        text.erase(marker_pos, marker_len);
                    }
                    ic->commitString(text);
                    if (move_left > 0) {
                        is_forwarding_ = true;
                        for (size_t i = 0; i < move_left; ++i) {
                            ic->forwardKey(fcitx::Key(FcitxKey_Left));
                        }
                        is_forwarding_ = false;
                    }
                }
            }

            keyEvent.filterAndAccept();
        }

        // Direct Mode Candidate Popup for Symbol & Emoji picker
        if (ic) {
            char* cur = fcitx5_vnchkey_get_current_word(ctx);
            if (cur) {
                updateSymbolCandidates(ic, ctx, cur);
                ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
                fcitx5_vnchkey_free_string(cur);
            } else if (ic->inputPanel().candidateList()) {
                ic->inputPanel().setCandidateList(nullptr);
                ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
            }
        }
    }

    if (out_commit) {
        fcitx5_vnchkey_free_string(out_commit);
    }
}

void VnchkeyEngine::reset(const fcitx::InputMethodEntry &entry, fcitx::InputContextEvent &event) {
    if (event.type() != fcitx::EventType::InputContextFocusOut) {
        return;
    }
    auto* ic = event.inputContext();
    if (!ic) return;

    std::string prog = ic->program();
    std::string lower_prog = prog;
    for (char& c : lower_prog) c = std::tolower(c);

    const bool is_java_or_wine = (
        lower_prog.find("idea") != std::string::npos ||
        lower_prog.find("pycharm") != std::string::npos ||
        lower_prog.find("clion") != std::string::npos ||
        lower_prog.find("studio") != std::string::npos ||
        lower_prog.find("java") != std::string::npos ||
        lower_prog.find("wine") != std::string::npos ||
        lower_prog.find("zalo") != std::string::npos ||
        lower_prog.find("notepad") != std::string::npos
    );

    if (config_persistent_guard_ && is_java_or_wine) {
        last_focus_out_time_ = std::chrono::steady_clock::now();
        last_focus_out_prog_ = prog;
        last_focus_out_entry_ = entry.uniqueName();
        return;
    }

    ic->inputPanel().reset();
    ic->updatePreedit();
    ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);

    void* ctx = getContext(entry.uniqueName());
    if (ctx) {
        fcitx5_vnchkey_reset(ctx);
    }
}

bool VnchkeyEngine::isWebApp(const std::string& prog) const {
    std::string lower_prog = prog;
    for (char& c : lower_prog) c = std::tolower(c);
    return (
        lower_prog.find("chrome") != std::string::npos ||
        lower_prog.find("firefox") != std::string::npos ||
        lower_prog.find("chromium") != std::string::npos ||
        lower_prog.find("brave") != std::string::npos ||
        lower_prog.find("edge") != std::string::npos ||
        lower_prog.find("opera") != std::string::npos ||
        lower_prog.find("vivaldi") != std::string::npos ||
        lower_prog.find("electron") != std::string::npos ||
        lower_prog.find("slack") != std::string::npos ||
        lower_prog.find("discord") != std::string::npos ||
        lower_prog.find("notion") != std::string::npos ||
        lower_prog.find("element") != std::string::npos ||
        lower_prog.find("teams") != std::string::npos ||
        lower_prog.find("zalo") != std::string::npos ||
        lower_prog.find("telegram") != std::string::npos ||
        lower_prog.find("skype") != std::string::npos
    );
}

size_t VnchkeyEngine::utf8CharCount(const std::string& str) const {
    size_t count = 0;
    for (unsigned char c : str) {
        if ((c & 0xC0) != 0x80) count++;
    }
    return count;
}

fcitx::AddonInstance *VnchkeyEngineFactory::create(fcitx::AddonManager *manager) {
    return new VnchkeyEngine(manager);
}

FCITX_ADDON_FACTORY(VnchkeyEngineFactory);
