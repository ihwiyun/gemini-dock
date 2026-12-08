/// Supported UI languages for `gemini-dock` (zero hardcoded English strings in UI).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Ko,
    En,
    Ja,
    ZhCn,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 5] = [Lang::Ko, Lang::En, Lang::Ja, Lang::ZhCn, Lang::Es];

    pub fn code(self) -> &'static str {
        match self {
            Lang::Ko => "ko",
            Lang::En => "en",
            Lang::Ja => "ja",
            Lang::ZhCn => "zh-CN",
            Lang::Es => "es",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Lang::Ko => "한국어",
            Lang::En => "English",
            Lang::Ja => "日本語",
            Lang::ZhCn => "简体中文",
            Lang::Es => "Español",
        }
    }

    pub fn from_code(raw: &str) -> Option<Self> {
        let cleaned = raw.trim().replace('_', "-").to_ascii_lowercase();
        let primary = cleaned.split(['.', '@']).next().unwrap_or("").trim();
        if primary.starts_with("ko") || primary.starts_with("korean") {
            Some(Lang::Ko)
        } else if primary.starts_with("ja")
            || primary.starts_with("jp")
            || primary.starts_with("japanese")
        {
            Some(Lang::Ja)
        } else if primary.starts_with("zh") || primary.starts_with("chinese") {
            Some(Lang::ZhCn)
        } else if primary.starts_with("es") || primary.starts_with("spanish") {
            Some(Lang::Es)
        } else if primary.starts_with("en") || primary.starts_with("english") {
            Some(Lang::En)
        } else {
            None
        }
    }

    /// Auto-detects OS locale via `sys-locale` with `LC_ALL`/`LANG` fallback, defaulting to `En`.
    pub fn detect_system() -> Self {
        if let Some(lang) = sys_locale::get_locale().and_then(|loc| Self::from_code(&loc)) {
            return lang;
        }
        for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = std::env::var(key) {
                if let Some(lang) = Self::from_code(&val) {
                    return lang;
                }
            }
        }
        Lang::En
    }
}

/// Complete static UI translation table for all 5 languages.
pub struct Strings {
    // First-run guided setup view
    pub setup_title: &'static str,
    pub setup_subtitle: &'static str,
    pub setup_step_appearance: &'static str,
    pub setup_step_backend: &'static str,
    pub setup_step_workspace: &'static str,
    pub setup_start_btn: &'static str,
    pub setup_reopen_btn: &'static str,
    pub setup_gemini_desc: &'static str,
    pub setup_agy_desc: &'static str,
    pub setup_local_desc: &'static str,

    // Welcome & empty state
    pub welcome_title: &'static str,
    pub welcome_sub: &'static str,
    pub workflow_section_label: &'static str,
    pub card_review_title: &'static str,
    pub card_review_desc: &'static str,
    pub card_review_prompt: &'static str,
    pub card_bug_title: &'static str,
    pub card_bug_desc: &'static str,
    pub card_bug_prompt: &'static str,
    pub card_folder_title: &'static str,
    pub card_folder_desc: &'static str,
    pub card_folder_prompt: &'static str,
    pub shortcut_hint_bar: &'static str,

    // Guided CLI onboarding fallback banner
    pub onboarding_title: &'static str,
    pub onboarding_desc: &'static str,
    pub onboarding_use_local: &'static str,

    // Titlebar & window controls
    pub sidebar_toggle_tooltip: &'static str,
    pub panel_toggle: &'static str,
    pub pin_tooltip: &'static str,
    pub dock_right_tooltip: &'static str,
    pub undock_tooltip: &'static str,
    pub min_tooltip: &'static str,
    pub max_tooltip: &'static str,
    pub restore_tooltip: &'static str,
    pub close_tooltip: &'static str,
    pub ctx_auto_compact: &'static str,

    // Labeled collapsible sidebar & compact nav
    pub rail_new_chat: &'static str,
    pub rail_skills_rules: &'static str,
    pub rail_history: &'static str,
    pub rail_search: &'static str,
    pub rail_settings: &'static str,

    // Chat stream & editorial footer actions
    pub role_you: &'static str,
    pub role_assistant: &'static str,
    pub copy_btn: &'static str,
    pub copied_btn: &'static str,
    pub copy_handoff_btn: &'static str,
    pub retry_btn: &'static str,
    pub running_label: &'static str,
    pub thinking_label: &'static str,
    pub stop: &'static str,
    pub steer_send: &'static str,
    pub steer_queued: &'static str,
    pub compaction_manual_done: &'static str,
    pub compaction_system_note: &'static str,
    pub swarm_progress_hdr: &'static str,

    // Composer & autocomplete
    pub input_placeholder: &'static str,
    pub send: &'static str,
    pub error_snap_btn: &'static str,
    pub drop_overlay: &'static str,
    pub popup_at_header: &'static str,
    pub popup_slash_header: &'static str,
    pub special_clipboard_desc: &'static str,
    pub special_git_diff_desc: &'static str,
    pub special_recent_errors_desc: &'static str,
    pub slash_find_desc: &'static str,
    pub slash_undo_desc: &'static str,
    pub slash_model_desc: &'static str,
    pub slash_compact_desc: &'static str,
    pub slash_lang_desc: &'static str,
    pub slash_clear_desc: &'static str,

    // Natural session slash workflows & opt-in Auto-Edit
    pub slash_swarm_desc: &'static str,
    pub slash_boost_desc: &'static str,
    pub slash_plan_desc: &'static str,
    pub slash_grill_desc: &'static str,
    pub slash_review_desc: &'static str,
    pub slash_fix_desc: &'static str,
    pub toast_swarm_launched: &'static str,
    pub toast_workflow_usage: &'static str,
    pub edit_mode_read: &'static str,
    pub edit_mode_auto: &'static str,
    pub edit_mode_tooltip: &'static str,
    pub toast_auto_edit_on: &'static str,
    pub toast_auto_edit_off: &'static str,

    // Secret guard & shell approval
    pub secret_guard_title: &'static str,
    pub secret_mask_send: &'static str,
    pub secret_cancel: &'static str,
    pub approval_title: &'static str,
    pub allow_btn: &'static str,
    pub deny_btn: &'static str,

    // Inspector (Diff & Terminal)
    pub diff_tab: &'static str,
    pub terminal_tab: &'static str,
    pub diff_empty: &'static str,
    pub diff_reason_label: &'static str,
    pub apply_btn: &'static str,
    pub undo_btn: &'static str,
    pub terminal_placeholder: &'static str,
    pub terminal_empty: &'static str,
    pub terminal_running: &'static str,

    // Search palette (Ctrl+K)
    pub search_title: &'static str,
    pub search_placeholder: &'static str,
    pub search_history_hdr: &'static str,
    pub search_files_hdr: &'static str,
    pub search_empty: &'static str,
    pub search_searching: &'static str,
    pub search_hint: &'static str,

    // Overlay sheets, Rules/Skills/MCP & settings
    pub close_btn: &'static str,
    pub save_btn: &'static str,
    pub refresh_btn: &'static str,
    pub rescan_btn: &'static str,
    pub worker_status_idle: &'static str,
    pub worker_status_running: &'static str,
    pub worker_status_waiting: &'static str,
    pub worker_status_done: &'static str,
    pub worker_status_cancelled: &'static str,
    pub worker_status_error: &'static str,
    pub rules_hdr: &'static str,
    pub no_rules: &'static str,
    pub skills_hdr: &'static str,
    pub skills_pin_hint: &'static str,
    pub mcp_hdr: &'static str,
    pub no_skills: &'static str,
    pub no_mcp: &'static str,
    pub context_rules_label: &'static str,
    pub context_skills_label: &'static str,
    pub history_hdr: &'static str,
    pub no_history: &'static str,
    pub settings_title: &'static str,
    pub settings_lang: &'static str,
    pub settings_hotkey: &'static str,
    pub settings_fallback: &'static str,
    pub settings_enter_send: &'static str,
    pub settings_local_api: &'static str,
    pub settings_cli_status: &'static str,
    pub settings_workspace: &'static str,
    pub workspace_apply_btn: &'static str,
    pub settings_about_hdr: &'static str,
    pub trademark_disclaimer: &'static str,
    pub cli_connected: &'static str,
    pub cli_missing: &'static str,

    // Dual theme, 2-column settings & TOS-safe login/connection flow
    pub theme_label: &'static str,
    pub theme_dark: &'static str,
    pub theme_light: &'static str,
    pub settings_tab_general: &'static str,
    pub settings_tab_appearance: &'static str,
    pub settings_tab_account: &'static str,
    pub settings_tab_shortcuts: &'static str,
    pub settings_tab_about: &'static str,
    pub settings_general_sub: &'static str,
    pub settings_appearance_sub: &'static str,
    pub settings_account_sub: &'static str,
    pub settings_shortcuts_sub: &'static str,
    pub settings_about_sub: &'static str,
    pub settings_lang_desc: &'static str,
    pub settings_workspace_desc: &'static str,
    pub browse_folder_btn: &'static str,
    pub settings_allowed_folders: &'static str,
    pub settings_allowed_folders_desc: &'static str,
    pub add_folder_btn: &'static str,
    pub settings_no_extra_folders: &'static str,
    pub settings_allow_external_files: &'static str,
    pub settings_theme_desc: &'static str,
    pub settings_hotkey_desc: &'static str,
    pub settings_auto_edit_title: &'static str,
    pub settings_secret_guard_title: &'static str,
    pub settings_fullscreen_title: &'static str,
    pub login_modal_title: &'static str,
    pub login_tos_note: &'static str,
    pub login_official_signin_btn: &'static str,
    pub login_install_btn: &'static str,
    pub login_installing: &'static str,
    pub login_installed_ok: &'static str,
    pub login_node_required: &'static str,
    pub login_signin_hint: &'static str,
    pub login_gemini_api_key_label: &'static str,
    pub login_gemini_api_key_hint: &'static str,
    pub clear_btn: &'static str,
    pub login_test_btn: &'static str,
    pub login_testing: &'static str,
    pub login_ok: &'static str,
    pub login_failed: &'static str,
    pub login_opened_terminal: &'static str,
    pub login_local_url_label: &'static str,
    pub login_local_model_label: &'static str,
    pub login_local_api_key: &'static str,
    pub login_use_backend_btn: &'static str,
    pub login_active_badge: &'static str,
    pub privacy_secret_guard_desc: &'static str,
    pub privacy_fullscreen_desc: &'static str,

    // Toast & feedback notifications
    pub toast_image_attached: &'static str,
    pub toast_error_snap_attached: &'static str,
    pub toast_error_snap_empty: &'static str,
    pub toast_git_diff_attached: &'static str,
    pub toast_git_diff_empty: &'static str,
    pub toast_clipboard_attached: &'static str,
    pub toast_clipboard_empty: &'static str,
    pub toast_copied: &'static str,
    pub toast_handoff_copied: &'static str,
    pub toast_install_cmd_copied: &'static str,
    pub toast_stopped: &'static str,
    pub toast_backend_prefix: &'static str,
    pub toast_lang_prefix: &'static str,
    pub toast_hotkey_prefix: &'static str,
    pub toast_settings_saved: &'static str,
    pub toast_workspace_updated: &'static str,
    pub toast_workspace_invalid: &'static str,
    pub toast_folder_added: &'static str,
    pub toast_path_blocked: &'static str,
    pub toast_diff_copied: &'static str,
    pub toast_no_checkpoint: &'static str,
    pub fullscreen_yield: &'static str,

    // Showcase screenshot demo content
    pub demo_chat_user: &'static str,
    pub demo_chat_assistant: &'static str,
    pub demo_diff_user: &'static str,
    pub demo_diff_assistant: &'static str,
    pub demo_diff_reason: &'static str,
    pub demo_search_session_title: &'static str,
    pub demo_search_snippet: &'static str,
}

pub fn tr(lang: Lang) -> &'static Strings {
    match lang {
        Lang::En => &EN,
        Lang::Ko => &KO,
        Lang::Ja => &JA,
        Lang::ZhCn => &ZH_CN,
        Lang::Es => &ES,
    }
}

static EN: Strings = Strings {
    setup_title: "Welcome to gemini-dock",
    setup_subtitle: "Choose your language, theme, and AI backend to start in seconds.",
    setup_step_appearance: "1. Language & Theme",
    setup_step_backend: "2. Connect AI Backend",
    setup_step_workspace: "3. Workspace Folder",
    setup_start_btn: "Start Using gemini-dock →",
    setup_reopen_btn: "Setup Guide",
    setup_gemini_desc: "Official @google/gemini-cli",
    setup_agy_desc: "Official Antigravity CLI (agy)",
    setup_local_desc: "Ollama, LM Studio, or OpenAI API",

    welcome_title: "How can I help you build today?",
    welcome_sub: concat!(
        "Attach files or skills with @, run workflows with /, ",
        "paste screenshots, or drop files here."
    ),
    workflow_section_label: "Workflows",
    card_review_title: "Code Review",
    card_review_desc: "Inspect workspace diffs for bugs, safety, and perf",
    card_review_prompt: concat!(
        "Review the core source files in this workspace ",
        "and highlight concrete bugs or improvements."
    ),
    card_bug_title: "Bug Fix",
    card_bug_desc: "Trace failing logs & propose a minimal safe patch",
    card_bug_prompt: concat!(
        "Analyze recent error logs or test failures ",
        "and propose a minimal, verified patch."
    ),
    card_folder_title: "Folder Analysis",
    card_folder_desc: "Map project architecture and module boundaries",
    card_folder_prompt: concat!(
        "Summarize this project's folder structure ",
        "and the role of each core module."
    ),
    shortcut_hint_bar: concat!(
        "Alt+Space Toggle  ·  Ctrl+K Search  ·  @ Context  ",
        "·  Ctrl+V Image  ·  Ctrl+Shift+E Error Snap"
    ),

    onboarding_title: "Connect Gemini CLI to get started",
    onboarding_desc: concat!(
        "Install the official Gemini CLI and sign in with your account, ",
        "or switch to a local OpenAI-compatible model."
    ),
    onboarding_use_local: "Use Local AI",

    sidebar_toggle_tooltip: "Toggle sidebar",
    panel_toggle: "Inspector",
    pin_tooltip: "Always on top (auto-yields on fullscreen apps)",
    dock_right_tooltip: "Dock to right edge",
    undock_tooltip: "Restore standard window size",
    min_tooltip: "Minimize",
    max_tooltip: "Maximize",
    restore_tooltip: "Restore",
    close_tooltip: "Close",
    ctx_auto_compact: "Auto-compacts context at 80%",

    rail_new_chat: "New Chat",
    rail_skills_rules: "Skills & Rules",
    rail_history: "History",
    rail_search: "Search",
    rail_settings: "Settings",

    role_you: "You",
    role_assistant: "Gemini",
    copy_btn: "Copy",
    copied_btn: "Copied",
    copy_handoff_btn: "Copy Handoff",
    retry_btn: "Retry",
    running_label: "Running",
    thinking_label: "Thinking...",
    stop: "Stop",
    steer_send: "Steer",
    steer_queued: "Steer queued for next turn",
    compaction_manual_done: "Conversation context compacted.",
    compaction_system_note: "Compacted earlier conversation context.",
    swarm_progress_hdr: "Subtasks",

    input_placeholder: concat!(
        "Message... (@ files/skills, / workflows, ",
        "Ctrl+V image, Shift+Enter newline)"
    ),
    send: "Send",
    error_snap_btn: "Error Snap (Ctrl+Shift+E)",
    drop_overlay: "Drop files or images to attach",
    popup_at_header: "@ Context & Skills (Tab)",
    popup_slash_header: "/ Workflows & Skills (Tab)",
    special_clipboard_desc: "Attach clipboard text",
    special_git_diff_desc: "Attach current git diff",
    special_recent_errors_desc: "Attach recent tool/error logs",
    slash_find_desc: "Unified search (Ctrl+K)",
    slash_undo_desc: "1-click undo last file edit",
    slash_model_desc: "Switch backend (Gemini / agy / Local)",
    slash_compact_desc: "Compact conversation context",
    slash_lang_desc: "Switch UI language (ko/en/ja/zh-CN/es)",
    slash_clear_desc: "Clear active chat",

    slash_swarm_desc: "Split task into dynamic parallel subtasks",
    slash_boost_desc: "Deep-thinking multi-step reasoning & verification",
    slash_plan_desc: "Structured step-by-step plan before editing",
    slash_grill_desc: "Interactive design interview (one question at a time)",
    slash_review_desc: "Attach git diff & run bug/security code review",
    slash_fix_desc: "Snap error/diff & propose root-cause patch",
    toast_swarm_launched: "Dynamic swarm started",
    toast_workflow_usage: "Add a task after the command (e.g. /swarm ...)",
    edit_mode_read: "Read",
    edit_mode_auto: "Auto-Edit",
    edit_mode_tooltip: concat!(
        "Safe Read/Suggest mode vs Auto-Edit ",
        "(official --approval-mode auto_edit with Git checkpoint)"
    ),
    toast_auto_edit_on: "Auto-Edit enabled (Git checkpoint active)",
    toast_auto_edit_off: "Switched to safe Read/Suggest mode",

    secret_guard_title: "Secret detected before sending",
    secret_mask_send: "Mask & Send",
    secret_cancel: "Cancel",
    approval_title: "Shell command approval required",
    allow_btn: "Allow",
    deny_btn: "Deny",

    diff_tab: "Diff",
    terminal_tab: "Terminal",
    diff_empty: concat!(
        "Unified Diff, 1-line AI reason, ",
        "and 1-click Undo appear here on file edits."
    ),
    diff_reason_label: "Reason",
    apply_btn: "Copy Patch",
    undo_btn: "1-Click Undo",
    terminal_placeholder: "Run sandboxed command...",
    terminal_empty: "Tool & sandboxed terminal logs appear here.",
    terminal_running: "Running command...",

    search_title: "Quick Search (Ctrl+K)",
    search_placeholder: "Search past chats (FTS5) & workspace code...",
    search_history_hdr: "Past Conversations",
    search_files_hdr: "Workspace Files",
    search_empty: "Type to search conversations and workspace code.",
    search_searching: "Searching workspace...",
    search_hint: "Up/Down Navigate  ·  Enter Open  ·  Esc Close",

    close_btn: "Close",
    save_btn: "Save",
    refresh_btn: "Recheck",
    rescan_btn: "Rescan",
    worker_status_idle: "Idle",
    worker_status_running: "Running",
    worker_status_waiting: "Approval",
    worker_status_done: "Done",
    worker_status_cancelled: "Stopped",
    worker_status_error: "Error",
    rules_hdr: "Project Rules (AGENTS.md / GEMINI.md / CLAUDE.md)",
    no_rules: "No AGENTS.md, GEMINI.md, or CLAUDE.md found in workspace or home.",
    skills_hdr: "Discovered Skills (SKILL.md)",
    skills_pin_hint: "Checked rules and skills are automatically injected into every prompt.",
    mcp_hdr: "Discovered MCP Servers",
    no_skills: concat!(
        "Place SKILL.md in ~/.gemini/skills, ",
        "~/.gemini/antigravity/skills, or .claude/skills."
    ),
    no_mcp: "No mcp_config.json or .mcp.json servers found.",
    context_rules_label: "rules",
    context_skills_label: "skills",
    history_hdr: "Saved Sessions",
    no_history: "No saved sessions yet.",
    settings_title: "Settings",
    settings_lang: "Language",
    settings_hotkey: "Global Toggle Hotkey",
    settings_fallback: "Auto Quota Fallback (Pro → Flash → agy → Local)",
    settings_enter_send: "Enter to send (unchecked: Ctrl+Enter)",
    settings_local_api: "Local OpenAI-Compatible API",
    settings_cli_status: "CLI Backends",
    settings_workspace: "Workspace Folder",
    workspace_apply_btn: "Apply",
    settings_about_hdr: "About & Legal",
    trademark_disclaimer: concat!(
        "Unofficial open-source project; not affiliated with, endorsed by, ",
        "or sponsored by Google LLC. Gemini is a trademark of Google LLC. ",
        "Licensed under GPL-3.0."
    ),
    cli_connected: "Connected",
    cli_missing: "Not installed",

    theme_label: "Theme",
    theme_dark: "Dark",
    theme_light: "Light",
    settings_tab_general: "General",
    settings_tab_appearance: "Appearance",
    settings_tab_account: "Account & Backends",
    settings_tab_shortcuts: "Shortcuts & Privacy",
    settings_tab_about: "About & Legal",
    settings_general_sub: "Language, active workspace, and multi-drive folder access.",
    settings_appearance_sub: "Switch between crisp light and matte obsidian dark themes.",
    settings_account_sub: "Install or sign in via official CLIs and configure local AI.",
    settings_shortcuts_sub: "Global hotkey, input behavior, and local safety protections.",
    settings_about_sub: "Version details, pure-Rust stack, and trademark disclosures.",
    settings_lang_desc: "Display language for menus, dialogs, and quick tips.",
    settings_workspace_desc: "Root directory for @ file search, rules, and checkpoints.",
    browse_folder_btn: "Browse…",
    settings_allowed_folders: "Additional Allowed Folders",
    settings_allowed_folders_desc: "Grant access to extra folders across drives (C:, D:, E:).",
    add_folder_btn: "+ Add Folder…",
    settings_no_extra_folders: "No additional folders added yet.",
    settings_allow_external_files: concat!(
        "Auto-allow external drive attachments ",
        "(e.g. attach C: files while working in E:)"
    ),
    settings_theme_desc: "Applies instantly to all panels, code blocks, and window chrome.",
    settings_hotkey_desc: "Toggle gemini-dock visibility from any desktop app.",
    settings_auto_edit_title: "Auto-Edit Mode",
    settings_secret_guard_title: "Pre-send Secret Guard",
    settings_fullscreen_title: "Fullscreen Auto-Yield",
    login_modal_title: "Connect & Sign In",
    login_tos_note: concat!(
        "Google OAuth runs directly inside Google's official Gemini CLI. ",
        "Optional API keys stay in local user-only config and pass solely via env vars."
    ),
    login_official_signin_btn: "Open Official CLI Login Terminal",
    login_install_btn: "Install Gemini CLI",
    login_installing: "Installing @google/gemini-cli in background…",
    login_installed_ok: "Installed! Save an API key or open the official CLI login terminal.",
    login_node_required: "Node.js (npm) required. Install from https://nodejs.org",
    login_signin_hint: concat!(
        "Opens Google's official Gemini CLI terminal to launch browser OAuth. ",
        "After signing in, click 'Test Connection'."
    ),
    login_gemini_api_key_label: "Official GEMINI_API_KEY (Google AI Studio — no terminal popup)",
    login_gemini_api_key_hint: "Passed strictly via GEMINI_API_KEY env var to official gemini CLI.",
    clear_btn: "Clear",
    login_test_btn: "Test Connection",
    login_testing: "Testing…",
    login_ok: "Ready",
    login_failed: "Failed",
    login_opened_terminal: "Launched official Gemini CLI for Google sign-in",
    login_local_url_label: "Base URL",
    login_local_model_label: "Model",
    login_local_api_key: "API Key (optional)",
    login_use_backend_btn: "Use",
    login_active_badge: "Active",
    privacy_secret_guard_desc: concat!(
        "Detects API keys and tokens in prompts and clipboard attachments ",
        "before anything leaves your machine."
    ),
    privacy_fullscreen_desc: concat!(
        "Temporarily lowers always-on-top while a fullscreen app or game ",
        "is active."
    ),

    toast_image_attached: "Clipboard image attached",
    toast_error_snap_attached: "Error snap attached",
    toast_error_snap_empty: "No clipboard error or git diff found",
    toast_git_diff_attached: "Git diff attached",
    toast_git_diff_empty: "No uncommitted git diff found",
    toast_clipboard_attached: "Clipboard text attached",
    toast_clipboard_empty: "Clipboard is empty",
    toast_copied: "Copied to clipboard",
    toast_handoff_copied: "Copied Markdown handoff to clipboard",
    toast_install_cmd_copied: "Install command copied",
    toast_stopped: "Stopped (Esc)",
    toast_backend_prefix: "Backend",
    toast_lang_prefix: "Language",
    toast_hotkey_prefix: "Global hotkey",
    toast_settings_saved: "Settings saved",
    toast_workspace_updated: "Workspace updated",
    toast_workspace_invalid: "Folder does not exist",
    toast_folder_added: "Allowed folder added",
    toast_path_blocked: "External file blocked by folder policy",
    toast_diff_copied: "Diff patch copied to clipboard",
    toast_no_checkpoint: "No checkpoint available to undo",
    fullscreen_yield: "Fullscreen app detected: yielded always-on-top",

    demo_chat_user: concat!(
        "@crates/dock-core/src/security.rs ",
        "Add a helper to redact leaked API keys before sending prompts."
    ),
    demo_chat_assistant: concat!(
        "Added a pre-send secret scanner that masks API keys and tokens ",
        "before any prompt leaves your machine:\n\n",
        "```rust\n",
        "pub fn mask_secrets(text: &str) -> String {\n",
        "    let mut out = text.to_string();\n",
        "    for (kind, re) in secret_patterns() {\n",
        "        let tag = format!(\"[REDACTED:{kind}]\");\n",
        "        out = re.replace_all(&out, tag.as_str()).into_owned();\n",
        "    }\n",
        "    out\n",
        "}\n",
        "```\n\n",
        "- Detects Google AI, GitHub, OpenAI, and Slack token prefixes\n",
        "- Scans both message text and attached clipboard snippets\n",
        "- Offers **1-Click Mask & Send** right above the composer"
    ),
    demo_diff_user: concat!(
        "Guard outgoing prompts and clipboard snaps ",
        "against accidental API key leaks."
    ),
    demo_diff_assistant: concat!(
        "Implemented `SecurityGuard::scan_secrets` and `mask_secrets` ",
        "in `crates/dock-core/src/security.rs` with 1-click **Mask & Send**."
    ),
    demo_diff_reason: "Detect and redact leaked API keys before dispatching prompts",
    demo_search_session_title: "Pre-send Secret Guard for API keys",
    demo_search_snippet: "Implemented [mask_secrets] to redact leaked keys before sending",
};

static KO: Strings = Strings {
    setup_title: "gemini-dock 시작하기",
    setup_subtitle: "언어, 테마, AI 백엔드를 선택하면 바로 시작할 수 있습니다.",
    setup_step_appearance: "1. 언어 및 테마",
    setup_step_backend: "2. AI 백엔드 연결",
    setup_step_workspace: "3. 워크스페이스 폴더",
    setup_start_btn: "gemini-dock 시작하기 →",
    setup_reopen_btn: "초기 설정 가이드",
    setup_gemini_desc: "공식 @google/gemini-cli",
    setup_agy_desc: "공식 Antigravity CLI (agy)",
    setup_local_desc: "Ollama, LM Studio, OpenAI 호환 API",

    welcome_title: "무엇을 도와드릴까요?",
    welcome_sub: concat!(
        "@ 로 파일·스킬을 첨부하고, / 로 워크플로를 실행하거나, ",
        "스크린샷 붙여넣기·파일 드롭을 사용하세요."
    ),
    workflow_section_label: "워크플로",
    card_review_title: "코드 리뷰",
    card_review_desc: "변경 파일의 버그·성능·보안 취약점 점검",
    card_review_prompt: concat!(
        "현재 워크스페이스의 핵심 소스 코드를 리뷰하고 ",
        "버그와 개선점을 정리해 줘."
    ),
    card_bug_title: "버그 수정",
    card_bug_desc: "오류 로그 추적 및 안전한 최소 패치 제안",
    card_bug_prompt: concat!(
        "최근 에러 로그나 테스트 실패 원인을 분석하고 ",
        "안전한 최소 수정 패치를 제안해 줘."
    ),
    card_folder_title: "폴더 분석",
    card_folder_desc: "프로젝트 구조·아키텍처 한눈에 파악",
    card_folder_prompt: concat!(
        "현재 프로젝트 폴더 구조와 핵심 모듈 역할을 ",
        "간결하게 요약해 줘."
    ),
    shortcut_hint_bar: concat!(
        "Alt+Space 토글  ·  Ctrl+K 검색  ·  @ 컨텍스트  ",
        "·  Ctrl+V 이미지  ·  Ctrl+Shift+E 에러 스냅"
    ),

    onboarding_title: "Gemini CLI를 연결해 시작하세요",
    onboarding_desc: concat!(
        "공식 Gemini CLI를 설치해 로그인하거나, ",
        "로컬 OpenAI 호환 모델로 바로 시작할 수 있습니다."
    ),
    onboarding_use_local: "로컬 AI 사용",

    sidebar_toggle_tooltip: "사이드바 접기/펼치기",
    panel_toggle: "인스펙터",
    pin_tooltip: "항상 위 고정 (전체화면 앱 감지 시 자동 양보)",
    dock_right_tooltip: "화면 우측에 도킹",
    undock_tooltip: "기본 창 크기로 복원",
    min_tooltip: "최소화",
    max_tooltip: "최대화",
    restore_tooltip: "이전 크기로 복원",
    close_tooltip: "닫기",
    ctx_auto_compact: "컨텍스트 80% 도달 시 자동 압축",

    rail_new_chat: "새 채팅",
    rail_skills_rules: "스킬 · 규칙",
    rail_history: "기록",
    rail_search: "검색",
    rail_settings: "설정",

    role_you: "나",
    role_assistant: "Gemini",
    copy_btn: "복사",
    copied_btn: "복사됨",
    copy_handoff_btn: "핸드오프 복사",
    retry_btn: "다시 시도",
    running_label: "실행 중",
    thinking_label: "생각하는 중...",
    stop: "정지",
    steer_send: "끼어들기",
    steer_queued: "다음 턴 지시(Steer) 예약됨",
    compaction_manual_done: "이전 대화 컨텍스트를 압축했습니다.",
    compaction_system_note: "이전 대화 컨텍스트가 압축되었습니다.",
    swarm_progress_hdr: "병렬 하위 작업",

    input_placeholder: concat!(
        "메시지 입력... (@ 파일/스킬, / 워크플로, ",
        "Ctrl+V 이미지, Shift+Enter 줄바꿈)"
    ),
    send: "전송",
    error_snap_btn: "에러 스냅 (Ctrl+Shift+E)",
    drop_overlay: "파일이나 이미지를 여기에 놓아 첨부하세요",
    popup_at_header: "@ 컨텍스트 & 스킬 (Tab)",
    popup_slash_header: "/ 워크플로 & 스킬 (Tab)",
    special_clipboard_desc: "클립보드 텍스트 첨부",
    special_git_diff_desc: "현재 git diff 첨부",
    special_recent_errors_desc: "최근 도구·오류 로그 첨부",
    slash_find_desc: "통합 검색 (Ctrl+K)",
    slash_undo_desc: "마지막 파일 편집 1클릭 되돌리기",
    slash_model_desc: "백엔드 전환 (Gemini / agy / 로컬)",
    slash_compact_desc: "대화 컨텍스트 압축",
    slash_lang_desc: "UI 언어 전환 (ko/en/ja/zh-CN/es)",
    slash_clear_desc: "현재 대화 비우기",

    slash_swarm_desc: "작업을 동적 병렬 하위 작업으로 분할 실행",
    slash_boost_desc: "심층 추론 모드 (아키텍처·예외·검증)",
    slash_plan_desc: "수정 전 단계별 실행 계획 수립",
    slash_grill_desc: "대화형 설계 인터뷰 (핵심 질문으로 요구사항 정교화)",
    slash_review_desc: "git diff 자동 첨부 후 버그·보안 코드 리뷰",
    slash_fix_desc: "오류·diff 스냅 후 근본 원인 진단 및 패치 제안",
    toast_swarm_launched: "동적 스웜 실행 시작",
    toast_workflow_usage: "명령 뒤에 작업 내용을 입력하세요 (예: /swarm ...)",
    edit_mode_read: "읽기 전용",
    edit_mode_auto: "자동 편집",
    edit_mode_tooltip: concat!(
        "안전한 읽기/제안 모드 또는 자동 편집 모드 ",
        "(Git 체크포인트 후 공식 --approval-mode auto_edit 적용)"
    ),
    toast_auto_edit_on: "자동 편집 활성화됨 (Git 체크포인트 보호)",
    toast_auto_edit_off: "안전한 읽기 전용 모드로 전환했습니다",

    secret_guard_title: "전송 전 비밀키·토큰이 감지되었습니다",
    secret_mask_send: "마스킹 후 전송",
    secret_cancel: "취소",
    approval_title: "셸 명령 실행 승인 필요",
    allow_btn: "허용",
    deny_btn: "거부",

    diff_tab: "Diff",
    terminal_tab: "터미널",
    diff_empty: concat!(
        "파일 수정 시 AI 변경 사유, Unified Diff, ",
        "1클릭 되돌리기가 표시됩니다."
    ),
    diff_reason_label: "변경 사유",
    apply_btn: "패치 복사",
    undo_btn: "1클릭 되돌리기",
    terminal_placeholder: "샌드박스 명령 실행...",
    terminal_empty: "도구 및 샌드박스 터미널 실행 로그가 표시됩니다.",
    terminal_running: "명령 실행 중...",

    search_title: "빠른 검색 (Ctrl+K)",
    search_placeholder: "과거 대화(FTS5) 및 워크스페이스 코드 검색...",
    search_history_hdr: "과거 대화 기록",
    search_files_hdr: "워크스페이스 파일",
    search_empty: "검색어를 입력해 과거 대화와 코드를 찾아보세요.",
    search_searching: "워크스페이스 검색 중...",
    search_hint: "↑↓ 이동  ·  Enter 열기  ·  Esc 닫기",

    close_btn: "닫기",
    save_btn: "저장",
    refresh_btn: "재확인",
    rescan_btn: "다시 스캔",
    worker_status_idle: "대기",
    worker_status_running: "실행 중",
    worker_status_waiting: "승인 대기",
    worker_status_done: "완료",
    worker_status_cancelled: "중단됨",
    worker_status_error: "오류",
    rules_hdr: "프로젝트 규칙 (AGENTS.md / GEMINI.md / CLAUDE.md)",
    no_rules: "워크스페이스 또는 홈에서 AGENTS.md / GEMINI.md / CLAUDE.md를 찾지 못했습니다.",
    skills_hdr: "발견된 스킬 (SKILL.md)",
    skills_pin_hint: "체크된 규칙과 스킬은 모든 프롬프트에 자동 주입됩니다.",
    mcp_hdr: "발견된 MCP 서버",
    no_skills: concat!(
        "~/.gemini/skills, ~/.gemini/antigravity/skills ",
        "또는 .claude/skills 에 SKILL.md를 두세요."
    ),
    no_mcp: "감지된 mcp_config.json 또는 .mcp.json 서버가 없습니다.",
    context_rules_label: "규칙",
    context_skills_label: "스킬",
    history_hdr: "저장된 대화 기록",
    no_history: "저장된 대화가 아직 없습니다.",
    settings_title: "설정",
    settings_lang: "언어",
    settings_hotkey: "전역 토글 단축키",
    settings_fallback: "한도 자동 우회 (Pro → Flash → agy → 로컬)",
    settings_enter_send: "Enter로 전송 (해제 시 Ctrl+Enter)",
    settings_local_api: "로컬 OpenAI 호환 API",
    settings_cli_status: "CLI 백엔드 상태",
    settings_workspace: "워크스페이스 폴더",
    workspace_apply_btn: "적용",
    settings_about_hdr: "정보 및 법적 고지",
    trademark_disclaimer: concat!(
        "비공식 오픈소스 프로젝트이며 Google LLC와 제휴·보증·후원 관계가 없습니다. ",
        "Gemini는 Google LLC의 상표입니다. GPL-3.0 라이선스."
    ),
    cli_connected: "연결됨",
    cli_missing: "미설치",

    theme_label: "테마",
    theme_dark: "다크",
    theme_light: "라이트",
    settings_tab_general: "일반",
    settings_tab_appearance: "외관",
    settings_tab_account: "연결 및 로그인",
    settings_tab_shortcuts: "단축키 · 보안",
    settings_tab_about: "정보 · 법적 고지",
    settings_general_sub: "표시 언어, 기본 워크스페이스 및 다중 드라이브 폴더 접근을 설정합니다.",
    settings_appearance_sub: "밝은 라이트 테마와 어두운 다크 테마를 즉시 전환합니다.",
    settings_account_sub: "공식 CLI 설치·Google 로그인 및 로컬 AI 백엔드를 관리합니다.",
    settings_shortcuts_sub: "전역 단축키, 입력 방식, 로컬 보안 보호 기능을 제어합니다.",
    settings_about_sub: "버전 정보, 순수 Rust 아키텍처 및 법적 고지를 확인합니다.",
    settings_lang_desc: "모든 메뉴, 설정 화면, 안내 문구의 언어를 선택합니다.",
    settings_workspace_desc: "@ 파일 검색, 프로젝트 규칙, 체크포인트의 기본 경로입니다.",
    browse_folder_btn: "폴더 선택…",
    settings_allowed_folders: "추가 허용 폴더 (C: / D: / E:)",
    settings_allowed_folders_desc: "다른 드라이브나 폴더를 워크스페이스와 함께 허용합니다.",
    add_folder_btn: "+ 폴더 추가…",
    settings_no_extra_folders: "추가된 허용 폴더가 없습니다.",
    settings_allow_external_files:
        "외부 드라이브 첨부 파일 자동 허용 (예: E: 작업 중 C: 파일 불러오기)",
    settings_theme_desc: "창 테두리, 모달, 코드 블록에 테마가 즉시 적용됩니다.",
    settings_hotkey_desc: "어느 앱을 쓰든 단축키로 gemini-dock을 즉시 열고 숨깁니다.",
    settings_auto_edit_title: "자동 편집 모드",
    settings_secret_guard_title: "전송 전 비밀키 감지 가드",
    settings_fullscreen_title: "전체화면 자동 양보",
    login_modal_title: "연결 및 로그인",
    login_tos_note: concat!(
        "Google OAuth 로그인은 공식 Gemini CLI에서 직접 진행됩니다. ",
        "선택 입력한 API 키는 로컬 사용자 설정에만 저장되며 환경 변수로만 전달됩니다."
    ),
    login_official_signin_btn: "공식 CLI 로그인 터미널 열기",
    login_install_btn: "Gemini CLI 설치",
    login_installing: "백그라운드에서 @google/gemini-cli 설치 중…",
    login_installed_ok: "설치 완료! API 키를 저장하거나 공식 CLI 로그인 터미널을 열어주세요.",
    login_node_required: "Node.js(npm)가 필요합니다. https://nodejs.org 에서 설치해 주세요.",
    login_signin_hint: concat!(
        "Google 공식 Gemini CLI 터미널을 열어 브라우저 OAuth 로그인을 진행합니다. ",
        "로그인 후 '연결 테스트'를 눌러주세요."
    ),
    login_gemini_api_key_label: "공식 GEMINI_API_KEY (Google AI Studio — 터미널 창 없이 바로 사용)",
    login_gemini_api_key_hint:
        "공식 gemini CLI 프로세스의 GEMINI_API_KEY 환경 변수로만 전달됩니다.",
    clear_btn: "지우기",
    login_test_btn: "연결 테스트",
    login_testing: "확인 중…",
    login_ok: "연결 정상",
    login_failed: "연결 실패",
    login_opened_terminal: "공식 Gemini CLI 로그인 창을 열었습니다",
    login_local_url_label: "기본 URL",
    login_local_model_label: "모델",
    login_local_api_key: "API 키 (선택)",
    login_use_backend_btn: "사용",
    login_active_badge: "사용 중",
    privacy_secret_guard_desc: concat!(
        "프롬프트와 클립보드 첨부의 API 키·토큰을 외부 전송 전에 자동 감지·차단합니다."
    ),
    privacy_fullscreen_desc: concat!(
        "전체화면 앱이나 게임 실행 시 항상 위 고정을 잠시 해제합니다."
    ),

    toast_image_attached: "클립보드 이미지가 첨부되었습니다",
    toast_error_snap_attached: "에러 스냅이 첨부되었습니다",
    toast_error_snap_empty: "클립보드 오류나 git diff가 없습니다",
    toast_git_diff_attached: "git diff가 첨부되었습니다",
    toast_git_diff_empty: "커밋되지 않은 git diff가 없습니다",
    toast_clipboard_attached: "클립보드 텍스트가 첨부되었습니다",
    toast_clipboard_empty: "클립보드가 비어 있습니다",
    toast_copied: "클립보드에 복사되었습니다",
    toast_handoff_copied: "마크다운 핸드오프가 복사되었습니다",
    toast_install_cmd_copied: "설치 명령이 복사되었습니다",
    toast_stopped: "중단됨 (Esc)",
    toast_backend_prefix: "백엔드",
    toast_lang_prefix: "언어",
    toast_hotkey_prefix: "전역 단축키",
    toast_settings_saved: "설정이 저장되었습니다",
    toast_workspace_updated: "워크스페이스가 변경되었습니다",
    toast_workspace_invalid: "존재하지 않는 폴더입니다",
    toast_folder_added: "허용 폴더가 추가되었습니다",
    toast_path_blocked: "폴더 보안 정책으로 외부 파일 첨부가 차단되었습니다",
    toast_diff_copied: "Diff 패치가 복사되었습니다",
    toast_no_checkpoint: "되돌릴 체크포인트가 없습니다",
    fullscreen_yield: "전체화면 앱 감지: 항상 위를 잠시 양보했습니다",

    demo_chat_user: concat!(
        "@crates/dock-core/src/security.rs ",
        "프롬프트 전송 전 유출된 API 키를 가리는 헬퍼를 추가해 줘."
    ),
    demo_chat_assistant: concat!(
        "메시지가 외부로 나가기 전에 API 키와 토큰을 자동으로 마스킹하는 ",
        "사전 검사 헬퍼를 추가했습니다:\n\n",
        "```rust\n",
        "pub fn mask_secrets(text: &str) -> String {\n",
        "    let mut out = text.to_string();\n",
        "    for (kind, re) in secret_patterns() {\n",
        "        let tag = format!(\"[REDACTED:{kind}]\");\n",
        "        out = re.replace_all(&out, tag.as_str()).into_owned();\n",
        "    }\n",
        "    out\n",
        "}\n",
        "```\n\n",
        "- Google AI, GitHub, OpenAI, Slack 토큰 패턴 자동 감지\n",
        "- 입력 텍스트와 첨부된 클립보드 스니펫을 함께 검사\n",
        "- 입력창 위에서 **1클릭 마스킹 후 전송** 바로 실행 가능"
    ),
    demo_diff_user: "프롬프트와 클립보드 첨부에서 실수로 API 키가 유출되지 않도록 보호해 줘.",
    demo_diff_assistant: concat!(
        "`crates/dock-core/src/security.rs` 에 `SecurityGuard::scan_secrets` 와 ",
        "`mask_secrets` 를 추가해 **마스킹 후 전송**을 연결했습니다."
    ),
    demo_diff_reason: "프롬프트 전송 전 유출된 API 키 자동 감지 및 마스킹",
    demo_search_session_title: "전송 전 API 키 비밀 감지 가드",
    demo_search_snippet: "전송 전 유출 키를 마스킹하는 [mask_secrets] 구현 완료",
};

static JA: Strings = Strings {
    setup_title: "gemini-dock へようこそ",
    setup_subtitle: "言語・テーマ・AI バックエンドを選んで数秒で開始できます。",
    setup_step_appearance: "1. 言語とテーマ",
    setup_step_backend: "2. AI バックエンド接続",
    setup_step_workspace: "3. ワークスペースフォルダ",
    setup_start_btn: "gemini-dock を使い始める →",
    setup_reopen_btn: "初期設定ガイド",
    setup_gemini_desc: "公式 @google/gemini-cli",
    setup_agy_desc: "公式 Antigravity CLI (agy)",
    setup_local_desc: "Ollama、LM Studio、OpenAI 互換 API",

    welcome_title: "今日は何を作りましょうか？",
    welcome_sub: concat!(
        "@ でファイルやスキルを添付、/ でワークフロー実行、",
        "スクリーンショット貼付やドラッグ＆ドロップに対応。"
    ),
    workflow_section_label: "ワークフロー",
    card_review_title: "コードレビュー",
    card_review_desc: "変更箇所のバグ・安全性・性能を点検",
    card_review_prompt:
        "このワークスペースの主要ソースコードをレビューし、改善点を挙げてください。",
    card_bug_title: "バグ修正",
    card_bug_desc: "エラーログ追跡と安全な最小パッチ提案",
    card_bug_prompt: "最近のエラーログやテスト失敗を分析し、安全な最小パッチを提案してください。",
    card_folder_title: "フォルダ分析",
    card_folder_desc: "プロジェクト構成とモジュール役割を把握",
    card_folder_prompt:
        "プロジェクトのディレクトリ構造と各主要モジュールの役割を要約してください。",
    shortcut_hint_bar: concat!(
        "Alt+Space 切替  ·  Ctrl+K 検索  ·  @ 参照  ",
        "·  Ctrl+V 画像  ·  Ctrl+Shift+E エラスナップ"
    ),

    onboarding_title: "Gemini CLI を接続して始めましょう",
    onboarding_desc: concat!(
        "公式 Gemini CLI をインストールしてサインインするか、",
        "ローカルの OpenAI 互換モデルに切り替えられます。"
    ),
    onboarding_use_local: "ローカルAIを使う",

    sidebar_toggle_tooltip: "サイドバーを開閉",
    panel_toggle: "インスペクタ",
    pin_tooltip: "常に手前に表示 (フルスクリーン時は自動解除)",
    dock_right_tooltip: "画面右端にドッキング",
    undock_tooltip: "標準サイズに戻す",
    min_tooltip: "最小化",
    max_tooltip: "最大化",
    restore_tooltip: "元のサイズに戻す",
    close_tooltip: "閉じる",
    ctx_auto_compact: "コンテキスト80%で自動圧縮",

    rail_new_chat: "新規チャット",
    rail_skills_rules: "スキル・ルール",
    rail_history: "履歴",
    rail_search: "検索",
    rail_settings: "設定",

    role_you: "あなた",
    role_assistant: "Gemini",
    copy_btn: "コピー",
    copied_btn: "コピー済み",
    copy_handoff_btn: "ハンドオフ複製",
    retry_btn: "再試行",
    running_label: "実行中",
    thinking_label: "思考中...",
    stop: "停止",
    steer_send: "割込指示",
    steer_queued: "次ターンの割込指示を予約済み",
    compaction_manual_done: "会話コンテキストを圧縮しました。",
    compaction_system_note: "過去の会話コンテキストを圧縮しました。",
    swarm_progress_hdr: "並列サブタスク",

    input_placeholder: concat!(
        "メッセージを入力... (@ ファイル/スキル, / ワークフロー, ",
        "Ctrl+V 画像, Shift+Enter 改行)"
    ),
    send: "送信",
    error_snap_btn: "エラースナップ (Ctrl+Shift+E)",
    drop_overlay: "ファイルや画像をドロップして添付",
    popup_at_header: "@ コンテキスト・スキル (Tab)",
    popup_slash_header: "/ ワークフロー・スキル (Tab)",
    special_clipboard_desc: "クリップボードのテキストを添付",
    special_git_diff_desc: "現在の git diff を添付",
    special_recent_errors_desc: "直近のツール・エラーログを添付",
    slash_find_desc: "統合検索 (Ctrl+K)",
    slash_undo_desc: "直前のファイル編集を1クリック復元",
    slash_model_desc: "バックエンド切替 (Gemini / agy / ローカル)",
    slash_compact_desc: "会話コンテキストを圧縮",
    slash_lang_desc: "UI言語を切替 (ko/en/ja/zh-CN/es)",
    slash_clear_desc: "現在のチャットをクリア",

    slash_swarm_desc: "タスクを動的な並列サブタスクに分割実行",
    slash_boost_desc: "深層推論モード（設計・境界・検証）",
    slash_plan_desc: "編集前にステップ別の実行計画を作成",
    slash_grill_desc: "対話型設計インタビュー（1問ずつ要件を明確化）",
    slash_review_desc: "git diff を添付してバグ・セキュリティレビュー",
    slash_fix_desc: "エラー・diff を取得して原因診断とパッチ提案",
    toast_swarm_launched: "動的スウォームを開始しました",
    toast_workflow_usage: "コマンドの後にタスクを入力してください（例: /swarm ...）",
    edit_mode_read: "読取のみ",
    edit_mode_auto: "自動編集",
    edit_mode_tooltip: concat!(
        "安全な読取モード / 自動編集モード ",
        "（Gitチェックポイント後に公式 --approval-mode auto_edit を適用）"
    ),
    toast_auto_edit_on: "自動編集を有効化（Gitチェックポイント有効）",
    toast_auto_edit_off: "安全な読取専用モードに切り替えました",

    secret_guard_title: "送信前に秘密キーを検出しました",
    secret_mask_send: "マスクして送信",
    secret_cancel: "キャンセル",
    approval_title: "シェルコマンド実行の承認が必要",
    allow_btn: "許可",
    deny_btn: "拒否",

    diff_tab: "Diff",
    terminal_tab: "ターミナル",
    diff_empty: "ファイル編集時にAIの変更理由、Unified Diff、1クリック復元が表示されます。",
    diff_reason_label: "変更理由",
    apply_btn: "パッチ複製",
    undo_btn: "1クリック復元",
    terminal_placeholder: "サンドボックスコマンドを実行...",
    terminal_empty: "ツール・ターミナル実行ログがここに表示されます。",
    terminal_running: "コマンド実行中...",

    search_title: "クイック検索 (Ctrl+K)",
    search_placeholder: "過去の会話(FTS5)とワークスペースを検索...",
    search_history_hdr: "過去の会話",
    search_files_hdr: "ワークスペースファイル",
    search_empty: "キーワードを入力して会話やコードを検索します。",
    search_searching: "ワークスペースを検索中...",
    search_hint: "↑↓ 選択  ·  Enter 開く  ·  Esc 閉じる",

    close_btn: "閉じる",
    save_btn: "保存",
    refresh_btn: "再確認",
    rescan_btn: "再スキャン",
    worker_status_idle: "待機",
    worker_status_running: "実行中",
    worker_status_waiting: "承認待ち",
    worker_status_done: "完了",
    worker_status_cancelled: "停止",
    worker_status_error: "エラー",
    rules_hdr: "プロジェクトルール (AGENTS.md / GEMINI.md / CLAUDE.md)",
    no_rules: "ワークスペースやホームに AGENTS.md / GEMINI.md / CLAUDE.md が見つかりません。",
    skills_hdr: "検出されたスキル (SKILL.md)",
    skills_pin_hint: "チェックしたルールとスキルはすべてのプロンプトに自動注入されます。",
    mcp_hdr: "検出された MCP サーバー",
    no_skills: concat!(
        "~/.gemini/skills、~/.gemini/antigravity/skills、",
        "または .claude/skills に SKILL.md を配置してください。"
    ),
    no_mcp: "mcp_config.json や .mcp.json サーバーが見つかりません。",
    context_rules_label: "ルール",
    context_skills_label: "スキル",
    history_hdr: "保存済みセッション",
    no_history: "保存済みの会話はまだありません。",
    settings_title: "設定",
    settings_lang: "言語",
    settings_hotkey: "グローバル切替キー",
    settings_fallback: "クォータ自動切替 (Pro → Flash → agy → ローカル)",
    settings_enter_send: "Enterで送信 (オフ: Ctrl+Enter)",
    settings_local_api: "ローカル OpenAI 互換 API",
    settings_cli_status: "CLI バックエンド",
    settings_workspace: "ワークスペースフォルダ",
    workspace_apply_btn: "適用",
    settings_about_hdr: "アプリ情報と法的表記",
    trademark_disclaimer: concat!(
        "非公式のオープンソースプロジェクトであり、",
        "Google LLCとの提携・推奨・後援関係はありません。",
        "GeminiはGoogle LLCの商標です。GPL-3.0ライセンス。"
    ),
    cli_connected: "接続済み",
    cli_missing: "未インストール",

    theme_label: "テーマ",
    theme_dark: "ダーク",
    theme_light: "ライト",
    settings_tab_general: "一般",
    settings_tab_appearance: "外観",
    settings_tab_account: "接続とサインイン",
    settings_tab_shortcuts: "ショートカット・保護",
    settings_tab_about: "情報・法的表記",
    settings_general_sub: "表示言語、作業フォルダ、マルチドライブの許可設定を行います。",
    settings_appearance_sub: "ライトテーマとダークテーマを即座に切り替えます。",
    settings_account_sub: "公式 CLI のインストール・ログインとローカル AI を設定します。",
    settings_shortcuts_sub: "グローバルキー、送信操作、ローカル安全機能を管理します。",
    settings_about_sub: "バージョン、Pure Rust 構成、商標に関する法的表記です。",
    settings_lang_desc: "すべてのメニューや設定画面の表示言語を切り替えます。",
    settings_workspace_desc: "@ ファイル検索・ルール・復元チェックポイントの基準フォルダ。",
    browse_folder_btn: "フォルダ選択…",
    settings_allowed_folders: "追加の許可フォルダ (C: / D: / E:)",
    settings_allowed_folders_desc: "他ドライブのフォルダにも安全にアクセスを許可します。",
    add_folder_btn: "+ フォルダ追加…",
    settings_no_extra_folders: "追加された許可フォルダはまだありません。",
    settings_allow_external_files:
        "外部ドライブの添付ファイルを自動許可（例: E: 作業中に C: のファイルを参照）",
    settings_theme_desc: "ウィンドウ枠・モーダル・コードブロックに即時反映されます。",
    settings_hotkey_desc: "どのアプリを使っていてもショートカットで表示切替できます。",
    settings_auto_edit_title: "自動編集モード",
    settings_secret_guard_title: "送信前シークレットガード",
    settings_fullscreen_title: "全画面オートイールド",
    login_modal_title: "接続とサインイン",
    login_tos_note: concat!(
        "Google OAuth は公式 Gemini CLI 内で直接実行されます。",
        "任意の API キーはローカル設定のみに保存され環境変数でのみ渡されます。"
    ),
    login_official_signin_btn: "公式 CLI ログイン端末を開く",
    login_install_btn: "Gemini CLI をインストール",
    login_installing: "バックグラウンドで @google/gemini-cli をインストール中…",
    login_installed_ok: "インストール完了！API キー保存または公式 CLI 端末でログインできます。",
    login_node_required: "Node.js (npm) が必要です。https://nodejs.org から導入してください。",
    login_signin_hint: concat!(
        "Google 公式 Gemini CLI 端末を開きブラウザで OAuth サインインします。",
        "完了後に「接続テスト」を押してください。"
    ),
    login_gemini_api_key_label: "公式 GEMINI_API_KEY (Google AI Studio — 端末ポップアップなし)",
    login_gemini_api_key_hint: "公式 gemini CLI の GEMINI_API_KEY 環境変数としてのみ渡されます。",
    clear_btn: "クリア",
    login_test_btn: "接続テスト",
    login_testing: "テスト中…",
    login_ok: "接続OK",
    login_failed: "接続失敗",
    login_opened_terminal: "公式 Gemini CLI サインインウィンドウを開きました",
    login_local_url_label: "ベースURL",
    login_local_model_label: "モデル",
    login_local_api_key: "APIキー (任意)",
    login_use_backend_btn: "選択",
    login_active_badge: "使用中",
    privacy_secret_guard_desc:
        "プロンプトやクリップボード添付の API キー送信を事前に検出して防止します。",
    privacy_fullscreen_desc: "全画面アプリやゲームの起動中は最前面表示を一時解除します。",

    toast_image_attached: "クリップボード画像を添付しました",
    toast_error_snap_attached: "エラースナップを添付しました",
    toast_error_snap_empty: "エラーログや git diff が見つかりません",
    toast_git_diff_attached: "git diff を添付しました",
    toast_git_diff_empty: "未コミットの git diff はありません",
    toast_clipboard_attached: "クリップボードテキストを添付しました",
    toast_clipboard_empty: "クリップボードは空です",
    toast_copied: "クリップボードにコピーしました",
    toast_handoff_copied: "Markdownハンドオフをコピーしました",
    toast_install_cmd_copied: "インストールコマンドをコピーしました",
    toast_stopped: "停止しました (Esc)",
    toast_backend_prefix: "バックエンド",
    toast_lang_prefix: "言語",
    toast_hotkey_prefix: "グローバルキー",
    toast_settings_saved: "設定を保存しました",
    toast_workspace_updated: "ワークスペースを変更しました",
    toast_workspace_invalid: "フォルダが存在しません",
    toast_folder_added: "許可フォルダを追加しました",
    toast_path_blocked: "フォルダポリシーにより外部ファイルの添付をブロックしました",
    toast_diff_copied: "Diffパッチをコピーしました",
    toast_no_checkpoint: "復元可能なチェックポイントがありません",
    fullscreen_yield: "全画面アプリを検出: 最前面表示を一時解除しました",

    demo_chat_user: concat!(
        "@crates/dock-core/src/security.rs ",
        "送信前に漏えいしたAPIキーをマスクするヘルパーを追加してください。"
    ),
    demo_chat_assistant: concat!(
        "プロンプト送信前にAPIキーやトークンを自動マスクする",
        "事前スキャナーを追加しました：\n\n",
        "```rust\n",
        "pub fn mask_secrets(text: &str) -> String {\n",
        "    let mut out = text.to_string();\n",
        "    for (kind, re) in secret_patterns() {\n",
        "        let tag = format!(\"[REDACTED:{kind}]\");\n",
        "        out = re.replace_all(&out, tag.as_str()).into_owned();\n",
        "    }\n",
        "    out\n",
        "}\n",
        "```\n\n",
        "- Google AI・GitHub・OpenAI・Slack の主要トークン形式に対応\n",
        "- 入力本文とクリップボード添付テキストの両方を検査\n",
        "- 入力欄の上から **1クリックでマスクして送信** 可能"
    ),
    demo_diff_user: "送信テキストとクリップボード添付のAPIキー漏えいを防いでください。",
    demo_diff_assistant: concat!(
        "`crates/dock-core/src/security.rs` に `SecurityGuard::scan_secrets` と ",
        "`mask_secrets` を実装しました。"
    ),
    demo_diff_reason: "送信前に漏えいAPIキーを自動検出してマスク",
    demo_search_session_title: "送信前APIキー秘密検出ガード",
    demo_search_snippet: "送信前にキーを自動マスクする [mask_secrets] を実装",
};

static ZH_CN: Strings = Strings {
    setup_title: "欢迎使用 gemini-dock",
    setup_subtitle: "快速选择语言、主题与 AI 后端即可开始使用。",
    setup_step_appearance: "1. 语言与主题",
    setup_step_backend: "2. 连接 AI 后端",
    setup_step_workspace: "3. 工作区目录",
    setup_start_btn: "开始使用 gemini-dock →",
    setup_reopen_btn: "初始设置向导",
    setup_gemini_desc: "官方 @google/gemini-cli",
    setup_agy_desc: "官方 Antigravity CLI (agy)",
    setup_local_desc: "Ollama、LM Studio 或 OpenAI 兼容 API",

    welcome_title: "今天想一起构建什么？",
    welcome_sub: "输入 @ 引用文件或技能，/ 执行工作流，Ctrl+V 粘贴截图，或直接拖放文件。",
    workflow_section_label: "工作流",
    card_review_title: "代码审查",
    card_review_desc: "检查工作区代码中的缺陷、安全与性能",
    card_review_prompt: "审查当前工作区的核心源码，指出潜在 Bug 与优化建议。",
    card_bug_title: "缺陷修复",
    card_bug_desc: "定位错误日志并给出最小安全补丁",
    card_bug_prompt: "分析最近的错误日志或测试失败原因，并提出最小化安全补丁。",
    card_folder_title: "目录分析",
    card_folder_desc: "快速梳理项目结构与核心模块职责",
    card_folder_prompt: "简明总结当前项目的目录结构以及各核心模块的职责。",
    shortcut_hint_bar: concat!(
        "Alt+Space 唤出  ·  Ctrl+K 搜索  ·  @ 上下文  ",
        "·  Ctrl+V 截图  ·  Ctrl+Shift+E 错误快照"
    ),

    onboarding_title: "连接 Gemini CLI 开始使用",
    onboarding_desc: "安装官方 Gemini CLI 并登录账号，或立即切换至本地 OpenAI 兼容模型。",
    onboarding_use_local: "使用本地 AI",

    sidebar_toggle_tooltip: "展开/收起侧边栏",
    panel_toggle: "检查器",
    pin_tooltip: "置顶显示 (检测到全屏应用时自动让出)",
    dock_right_tooltip: "停靠屏幕右侧",
    undock_tooltip: "恢复标准窗口尺寸",
    min_tooltip: "最小化",
    max_tooltip: "最大化",
    restore_tooltip: "还原窗口",
    close_tooltip: "关闭",
    ctx_auto_compact: "上下文达 80% 时自动压缩",

    rail_new_chat: "新对话",
    rail_skills_rules: "技能 · 规则",
    rail_history: "历史",
    rail_search: "搜索",
    rail_settings: "设置",

    role_you: "你",
    role_assistant: "Gemini",
    copy_btn: "复制",
    copied_btn: "已复制",
    copy_handoff_btn: "复制交接块",
    retry_btn: "重试",
    running_label: "运行中",
    thinking_label: "思考中...",
    stop: "停止",
    steer_send: "插话引导",
    steer_queued: "已加入下轮插话引导队列",
    compaction_manual_done: "已压缩早期对话上下文。",
    compaction_system_note: "已压缩更早的对话上下文。",
    swarm_progress_hdr: "并行子任务",

    input_placeholder: "输入消息... (@ 文件/技能, / 工作流, Ctrl+V 图片, Shift+Enter 换行)",
    send: "发送",
    error_snap_btn: "错误快照 (Ctrl+Shift+E)",
    drop_overlay: "拖放文件或图片以附加",
    popup_at_header: "@ 上下文与技能 (Tab)",
    popup_slash_header: "/ 工作流与技能 (Tab)",
    special_clipboard_desc: "附加剪贴板文本",
    special_git_diff_desc: "附加当前 git diff",
    special_recent_errors_desc: "附加最近工具/错误日志",
    slash_find_desc: "全局搜索 (Ctrl+K)",
    slash_undo_desc: "一键撤销上次文件修改",
    slash_model_desc: "切换后端 (Gemini / agy / 本地)",
    slash_compact_desc: "压缩对话上下文",
    slash_lang_desc: "切换界面语言 (ko/en/ja/zh-CN/es)",
    slash_clear_desc: "清空当前对话",

    slash_swarm_desc: "将任务动态拆分为并行子任务",
    slash_boost_desc: "深度思考多阶段推理模式",
    slash_plan_desc: "修改前生成分步执行计划",
    slash_grill_desc: "交互式设计访谈（逐题澄清需求）",
    slash_review_desc: "自动附加 git diff 并进行缺陷与安全审查",
    slash_fix_desc: "抓取错误与 diff 并诊断根因给出补丁",
    toast_swarm_launched: "已启动动态并发子任务",
    toast_workflow_usage: "请在命令后输入任务内容（如 /swarm ...）",
    edit_mode_read: "只读建议",
    edit_mode_auto: "自动编辑",
    edit_mode_tooltip: concat!(
        "安全只读模式 / 自动编辑模式",
        "（创建 Git 检查点后启用官方 --approval-mode auto_edit）"
    ),
    toast_auto_edit_on: "已启用自动编辑（Git 检查点保护）",
    toast_auto_edit_off: "已切换为安全只读建议模式",

    secret_guard_title: "发送前检测到敏感密钥",
    secret_mask_send: "脱敏并发送",
    secret_cancel: "取消",
    approval_title: "需要确认执行 Shell 命令",
    allow_btn: "允许",
    deny_btn: "拒绝",

    diff_tab: "Diff",
    terminal_tab: "终端",
    diff_empty: "修改文件后将在此显示 AI 修改理由、Unified Diff 与一键回退。",
    diff_reason_label: "修改理由",
    apply_btn: "复制补丁",
    undo_btn: "一键回退",
    terminal_placeholder: "运行沙箱命令...",
    terminal_empty: "工具与沙箱终端日志将显示在此处。",
    terminal_running: "正在运行命令...",

    search_title: "快速搜索 (Ctrl+K)",
    search_placeholder: "搜索历史对话 (FTS5) 与工作区代码...",
    search_history_hdr: "历史对话",
    search_files_hdr: "工作区文件",
    search_empty: "输入关键词搜索历史对话与本地代码。",
    search_searching: "正在搜索工作区...",
    search_hint: "↑↓ 导航  ·  Enter 打开  ·  Esc 关闭",

    close_btn: "关闭",
    save_btn: "保存",
    refresh_btn: "重新检测",
    rescan_btn: "重新扫描",
    worker_status_idle: "空闲",
    worker_status_running: "运行中",
    worker_status_waiting: "待确认",
    worker_status_done: "完成",
    worker_status_cancelled: "已停止",
    worker_status_error: "错误",
    rules_hdr: "项目规则 (AGENTS.md / GEMINI.md / CLAUDE.md)",
    no_rules: "在工作区或主目录中未找到 AGENTS.md / GEMINI.md / CLAUDE.md。",
    skills_hdr: "已发现技能 (SKILL.md)",
    skills_pin_hint: "勾选的规则与技能会自动注入到每次对话提示词中。",
    mcp_hdr: "已发现 MCP 服务器",
    no_skills:
        "将 SKILL.md 放入 ~/.gemini/skills、~/.gemini/antigravity/skills 或 .claude/skills。",
    no_mcp: "未检测到 mcp_config.json 或 .mcp.json 配置。",
    context_rules_label: "规则",
    context_skills_label: "技能",
    history_hdr: "已保存会话",
    no_history: "暂无保存的会话。",
    settings_title: "设置",
    settings_lang: "语言",
    settings_hotkey: "全局唤出快捷键",
    settings_fallback: "配额自动切换 (Pro → Flash → agy → 本地)",
    settings_enter_send: "Enter 发送 (关闭时 Ctrl+Enter)",
    settings_local_api: "本地 OpenAI 兼容 API",
    settings_cli_status: "CLI 后端状态",
    settings_workspace: "工作区目录",
    workspace_apply_btn: "应用",
    settings_about_hdr: "关于与法律声明",
    trademark_disclaimer: concat!(
        "非官方开源项目，与 Google LLC 无关，未获其认可或赞助。",
        "Gemini 是 Google LLC 的商标。基于 GPL-3.0 协议开源。"
    ),
    cli_connected: "已连接",
    cli_missing: "未安装",

    theme_label: "主题",
    theme_dark: "深色",
    theme_light: "浅色",
    settings_tab_general: "常规",
    settings_tab_appearance: "外观",
    settings_tab_account: "连接与登录",
    settings_tab_shortcuts: "快捷键与隐私",
    settings_tab_about: "关于与声明",
    settings_general_sub: "配置界面语言、工作区目录及跨盘符访问权限。",
    settings_appearance_sub: "在浅色与深色主题之间即时切换。",
    settings_account_sub: "在应用内安装或登录官方 CLI，并配置本地 AI 接口。",
    settings_shortcuts_sub: "自定义全局快捷键、发送方式与本地安全保护。",
    settings_about_sub: "查看版本信息、纯 Rust 架构与法律声明。",
    settings_lang_desc: "设置所有菜单、弹窗和提示文本的显示语言。",
    settings_workspace_desc: "用于 @ 文件搜索、项目规则与检查点的默认目录。",
    browse_folder_btn: "选择文件夹…",
    settings_allowed_folders: "额外允许的文件夹 (C: / D: / E:)",
    settings_allowed_folders_desc: "允许与工作区一起访问其他磁盘中的指定目录。",
    add_folder_btn: "+ 添加文件夹…",
    settings_no_extra_folders: "尚未添加额外允许的文件夹。",
    settings_allow_external_files: "自动允许跨盘符附件（例如在 E: 工作时附加 C: 中的文件）",
    settings_theme_desc: "立即应用于窗口边框、浮层卡片与代码块。",
    settings_hotkey_desc: "在任意桌面应用中快速唤出或隐藏 gemini-dock。",
    settings_auto_edit_title: "自动编辑模式",
    settings_secret_guard_title: "发送前密钥防护",
    settings_fullscreen_title: "全屏自动让出",
    login_modal_title: "连接与登录",
    login_tos_note: concat!(
        "Google OAuth 登录完全在官方 Gemini CLI 内完成。",
        "可选 API 密钥仅保存在本地用户配置中，且仅通过环境变量传递。"
    ),
    login_official_signin_btn: "打开官方 CLI 登录终端",
    login_install_btn: "安装 Gemini CLI",
    login_installing: "正在后台安装 @google/gemini-cli…",
    login_installed_ok: "安装完成！可保存 API 密钥或打开官方 CLI 登录终端。",
    login_node_required: "需要 Node.js (npm)，请先从 https://nodejs.org 安装。",
    login_signin_hint: concat!(
        "将打开 Google 官方 Gemini CLI 终端以启动浏览器 OAuth 登录。",
        "完成后请点击“测试连接”。"
    ),
    login_gemini_api_key_label: "官方 GEMINI_API_KEY (Google AI Studio — 无需弹出终端)",
    login_gemini_api_key_hint: "仅通过 GEMINI_API_KEY 环境变量传递给官方 gemini CLI。",
    clear_btn: "清除",
    login_test_btn: "测试连接",
    login_testing: "测试中…",
    login_ok: "已就绪",
    login_failed: "失败",
    login_opened_terminal: "已启动官方 Gemini CLI 登录窗口",
    login_local_url_label: "基础 URL",
    login_local_model_label: "模型",
    login_local_api_key: "API 密钥 (可选)",
    login_use_backend_btn: "启用",
    login_active_badge: "当前",
    privacy_secret_guard_desc: "在发送提示词和剪贴板片段前自动识别并拦截敏感 API 密钥。",
    privacy_fullscreen_desc: "当全屏应用或游戏处于前台时自动暂停窗口置顶。",

    toast_image_attached: "已附加剪贴板图片",
    toast_error_snap_attached: "已附加错误快照",
    toast_error_snap_empty: "未找到剪贴板错误或 git diff",
    toast_git_diff_attached: "已附加 git diff",
    toast_git_diff_empty: "当前没有未提交的 git diff",
    toast_clipboard_attached: "已附加剪贴板文本",
    toast_clipboard_empty: "剪贴板为空",
    toast_copied: "已复制到剪贴板",
    toast_handoff_copied: "已复制 Markdown 交接块",
    toast_install_cmd_copied: "已复制安装命令",
    toast_stopped: "已停止 (Esc)",
    toast_backend_prefix: "后端",
    toast_lang_prefix: "语言",
    toast_hotkey_prefix: "全局快捷键",
    toast_settings_saved: "设置已保存",
    toast_workspace_updated: "工作区目录已更新",
    toast_workspace_invalid: "目录不存在",
    toast_folder_added: "已添加允许文件夹",
    toast_path_blocked: "文件夹安全策略已阻止外部文件附加",
    toast_diff_copied: "已复制 Diff 补丁",
    toast_no_checkpoint: "暂无可回退的检查点",
    fullscreen_yield: "检测到全屏应用：已自动取消置顶",

    demo_chat_user:
        "@crates/dock-core/src/security.rs 添加一个在发送前脱敏泄露 API 密钥的辅助函数。",
    demo_chat_assistant: concat!(
        "已添加发送前敏感密钥扫描器，在消息离开本机前自动脱敏 API 密钥与令牌：\n\n",
        "```rust\n",
        "pub fn mask_secrets(text: &str) -> String {\n",
        "    let mut out = text.to_string();\n",
        "    for (kind, re) in secret_patterns() {\n",
        "        let tag = format!(\"[REDACTED:{kind}]\");\n",
        "        out = re.replace_all(&out, tag.as_str()).into_owned();\n",
        "    }\n",
        "    out\n",
        "}\n",
        "```\n\n",
        "- 自动识别 Google AI、GitHub、OpenAI 与 Slack 密钥前缀\n",
        "- 同时扫描输入正文与附加的剪贴板片段\n",
        "- 在输入框上方提供一键 **脱敏并发送**"
    ),
    demo_diff_user: "保护外发提示词与剪贴板片段，避免误泄露 API 密钥。",
    demo_diff_assistant: concat!(
        "已在 `crates/dock-core/src/security.rs` 中实现 ",
        "`SecurityGuard::scan_secrets` 与 `mask_secrets`。"
    ),
    demo_diff_reason: "发送前自动检测并脱敏泄露的 API 密钥",
    demo_search_session_title: "发送前 API 密钥敏感检测防护",
    demo_search_snippet: "已实现 [mask_secrets] 在发送前脱敏敏感密钥",
};

static ES: Strings = Strings {
    setup_title: "Bienvenido a gemini-dock",
    setup_subtitle: "Elige idioma, tema y backend de IA para empezar en segundos.",
    setup_step_appearance: "1. Idioma y Tema",
    setup_step_backend: "2. Conectar Backend de IA",
    setup_step_workspace: "3. Carpeta del Proyecto",
    setup_start_btn: "Empezar con gemini-dock →",
    setup_reopen_btn: "Guía de inicio",
    setup_gemini_desc: "CLI oficial @google/gemini-cli",
    setup_agy_desc: "CLI oficial Antigravity (agy)",
    setup_local_desc: "Ollama, LM Studio o API OpenAI",

    welcome_title: "¿Qué construimos hoy?",
    welcome_sub: concat!(
        "Usa @ para archivos y skills, / para flujos, ",
        "Ctrl+V para capturas o arrastra archivos."
    ),
    workflow_section_label: "Flujos",
    card_review_title: "Revisión de código",
    card_review_desc: "Analiza bugs, seguridad y rendimiento en tu proyecto",
    card_review_prompt: concat!(
        "Revisa los archivos principales de este proyecto ",
        "y señala bugs o mejoras concretas."
    ),
    card_bug_title: "Corregir errores",
    card_bug_desc: "Rastrea fallos y propone un parche mínimo seguro",
    card_bug_prompt: concat!(
        "Analiza los errores recientes o fallos de tests ",
        "y propón un parche mínimo seguro."
    ),
    card_folder_title: "Análisis de carpeta",
    card_folder_desc: "Resume la arquitectura y los módulos clave",
    card_folder_prompt: "Resume la estructura de carpetas y el rol de cada módulo principal.",
    shortcut_hint_bar: concat!(
        "Alt+Space Mostrar  ·  Ctrl+K Buscar  ·  @ Contexto  ",
        "·  Ctrl+V Imagen  ·  Ctrl+Shift+E Error"
    ),

    onboarding_title: "Conecta Gemini CLI para empezar",
    onboarding_desc: concat!(
        "Instala la CLI oficial de Gemini e inicia sesión, ",
        "o cambia a un modelo local compatible con OpenAI."
    ),
    onboarding_use_local: "Usar IA local",

    sidebar_toggle_tooltip: "Mostrar u ocultar barra lateral",
    panel_toggle: "Inspector",
    pin_tooltip: "Siempre visible (cede en apps a pantalla completa)",
    dock_right_tooltip: "Acoplar al borde derecho",
    undock_tooltip: "Restaurar tamaño estándar",
    min_tooltip: "Minimizar",
    max_tooltip: "Maximizar",
    restore_tooltip: "Restaurar",
    close_tooltip: "Cerrar",
    ctx_auto_compact: "Autocompacta contexto al 80%",

    rail_new_chat: "Nuevo chat",
    rail_skills_rules: "Skills y Reglas",
    rail_history: "Historial",
    rail_search: "Buscar",
    rail_settings: "Ajustes",

    role_you: "Tú",
    role_assistant: "Gemini",
    copy_btn: "Copiar",
    copied_btn: "Copiado",
    copy_handoff_btn: "Copiar Handoff",
    retry_btn: "Reintentar",
    running_label: "Ejecutando",
    thinking_label: "Pensando...",
    stop: "Detener",
    steer_send: "Guiar",
    steer_queued: "Indicación en cola para el siguiente turno",
    compaction_manual_done: "Contexto de conversación compactado.",
    compaction_system_note: "Se compactó el contexto anterior de la conversación.",
    swarm_progress_hdr: "Subtareas",

    input_placeholder: concat!(
        "Escribe un mensaje... (@ archivos/skills, / flujos, ",
        "Ctrl+V imagen, Shift+Enter salto)"
    ),
    send: "Enviar",
    error_snap_btn: "Captura de error (Ctrl+Shift+E)",
    drop_overlay: "Suelta archivos o imágenes para adjuntar",
    popup_at_header: "@ Contexto y Skills (Tab)",
    popup_slash_header: "/ Flujos y Skills (Tab)",
    special_clipboard_desc: "Adjuntar texto del portapapeles",
    special_git_diff_desc: "Adjuntar git diff actual",
    special_recent_errors_desc: "Adjuntar registros recientes de error",
    slash_find_desc: "Búsqueda unificada (Ctrl+K)",
    slash_undo_desc: "Deshacer última edición en 1 clic",
    slash_model_desc: "Cambiar backend (Gemini / agy / Local)",
    slash_compact_desc: "Compactar contexto de conversación",
    slash_lang_desc: "Cambiar idioma (ko/en/ja/zh-CN/es)",
    slash_clear_desc: "Limpiar chat activo",

    slash_swarm_desc: "Dividir tarea en subtareas paralelas dinámicas",
    slash_boost_desc: "Modo de razonamiento profundo por etapas",
    slash_plan_desc: "Crear un plan paso a paso antes de editar",
    slash_grill_desc: "Entrevista de diseño interactiva (una pregunta a la vez)",
    slash_review_desc: "Adjuntar git diff y revisar bugs y seguridad",
    slash_fix_desc: "Capturar error/diff y proponer parche raíz",
    toast_swarm_launched: "Enjambre dinámico iniciado",
    toast_workflow_usage: "Añade una tarea tras el comando (ej. /swarm ...)",
    edit_mode_read: "Lectura",
    edit_mode_auto: "Auto-Editar",
    edit_mode_tooltip: concat!(
        "Modo lectura segura / Auto-Editar ",
        "(punto de control Git y --approval-mode auto_edit oficial)"
    ),
    toast_auto_edit_on: "Auto-Editar activado (punto de control Git activo)",
    toast_auto_edit_off: "Cambiado a modo seguro de lectura",

    secret_guard_title: "Clave secreta detectada antes de enviar",
    secret_mask_send: "Enmascarar y enviar",
    secret_cancel: "Cancelar",
    approval_title: "Aprobación requerida para comando shell",
    allow_btn: "Permitir",
    deny_btn: "Denegar",

    diff_tab: "Diff",
    terminal_tab: "Terminal",
    diff_empty: "Aquí verás el Diff unificado, el motivo en 1 línea y Deshacer en 1 clic.",
    diff_reason_label: "Motivo",
    apply_btn: "Copiar parche",
    undo_btn: "Deshacer (1 clic)",
    terminal_placeholder: "Ejecutar comando en sandbox...",
    terminal_empty: "Los registros de herramientas y terminal aparecerán aquí.",
    terminal_running: "Ejecutando comando...",

    search_title: "Búsqueda rápida (Ctrl+K)",
    search_placeholder: "Buscar historial (FTS5) y código local...",
    search_history_hdr: "Conversaciones pasadas",
    search_files_hdr: "Archivos del proyecto",
    search_empty: "Escribe para buscar conversaciones y código local.",
    search_searching: "Buscando en el proyecto...",
    search_hint: "↑↓ Navegar  ·  Enter Abrir  ·  Esc Cerrar",

    close_btn: "Cerrar",
    save_btn: "Guardar",
    refresh_btn: "Comprobar",
    rescan_btn: "Reescanear",
    worker_status_idle: "Inactivo",
    worker_status_running: "Ejecutando",
    worker_status_waiting: "Aprobación",
    worker_status_done: "Listo",
    worker_status_cancelled: "Detenido",
    worker_status_error: "Error",
    rules_hdr: "Reglas del proyecto (AGENTS.md / GEMINI.md / CLAUDE.md)",
    no_rules: "No se encontró AGENTS.md, GEMINI.md ni CLAUDE.md en el proyecto o inicio.",
    skills_hdr: "Skills detectados (SKILL.md)",
    skills_pin_hint: "Las reglas y skills marcados se inyectan en cada prompt.",
    mcp_hdr: "Servidores MCP detectados",
    no_skills: concat!(
        "Coloca SKILL.md en ~/.gemini/skills, ",
        "~/.gemini/antigravity/skills o .claude/skills."
    ),
    no_mcp: "No se encontraron servidores mcp_config.json ni .mcp.json.",
    context_rules_label: "reglas",
    context_skills_label: "skills",
    history_hdr: "Sesiones guardadas",
    no_history: "Aún no hay sesiones guardadas.",
    settings_title: "Ajustes",
    settings_lang: "Idioma",
    settings_hotkey: "Atajo global",
    settings_fallback: "Fallback de cuota (Pro → Flash → agy → Local)",
    settings_enter_send: "Enter para enviar (desactivado: Ctrl+Enter)",
    settings_local_api: "API local compatible con OpenAI",
    settings_cli_status: "Backends CLI",
    settings_workspace: "Carpeta del proyecto",
    workspace_apply_btn: "Aplicar",
    settings_about_hdr: "Acerca de y aviso legal",
    trademark_disclaimer: concat!(
        "Proyecto de código abierto no oficial; no está afiliado, respaldado ",
        "ni patrocinado por Google LLC. Gemini es una marca comercial de ",
        "Google LLC. Licencia GPL-3.0."
    ),
    cli_connected: "Conectado",
    cli_missing: "No instalado",

    theme_label: "Tema",
    theme_dark: "Oscuro",
    theme_light: "Claro",
    settings_tab_general: "General",
    settings_tab_appearance: "Apariencia",
    settings_tab_account: "Cuenta y Backends",
    settings_tab_shortcuts: "Atajos y Privacidad",
    settings_tab_about: "Acerca de y Legal",
    settings_general_sub: "Idioma, proyecto activo y acceso a carpetas en varias unidades.",
    settings_appearance_sub: "Alterna al instante entre el tema claro y oscuro.",
    settings_account_sub: "Instala o inicia sesión en las CLI oficiales y configura IA local.",
    settings_shortcuts_sub: "Atajo global, envío de mensajes y protecciones locales.",
    settings_about_sub: "Versión, arquitectura Pure Rust y avisos legales.",
    settings_lang_desc: "Idioma de visualización para menús y diálogos.",
    settings_workspace_desc: "Directorio base para búsqueda @, reglas y puntos de control.",
    browse_folder_btn: "Elegir carpeta…",
    settings_allowed_folders: "Carpetas adicionales permitidas",
    settings_allowed_folders_desc:
        "Permite acceso a carpetas extra en otras unidades (C:, D:, E:).",
    add_folder_btn: "+ Añadir carpeta…",
    settings_no_extra_folders: "Aún no hay carpetas adicionales.",
    settings_allow_external_files: concat!(
        "Permitir adjuntos de otras unidades automáticamente ",
        "(ej. archivos de C: trabajando en E:)"
    ),
    settings_theme_desc: "Se aplica al instante a paneles, modales y bloques de código.",
    settings_hotkey_desc: "Muestra u oculta gemini-dock desde cualquier aplicación.",
    settings_auto_edit_title: "Modo Auto-Editar",
    settings_secret_guard_title: "Guardia de secretos",
    settings_fullscreen_title: "Ceder en pantalla completa",
    login_modal_title: "Conectar e iniciar sesión",
    login_tos_note: concat!(
        "Google OAuth corre directamente en la CLI oficial de Gemini. ",
        "Las claves API opcionales se guardan solo localmente y se pasan vía env var."
    ),
    login_official_signin_btn: "Abrir terminal oficial de CLI",
    login_install_btn: "Instalar Gemini CLI",
    login_installing: "Instalando @google/gemini-cli en segundo plano…",
    login_installed_ok: "¡Instalado! Guarda una clave API o abre la terminal oficial.",
    login_node_required: "Se requiere Node.js (npm). Instálalo desde https://nodejs.org",
    login_signin_hint: concat!(
        "Abre la terminal oficial de Gemini CLI para iniciar OAuth en el navegador. ",
        "Al terminar, pulsa 'Probar conexión'."
    ),
    login_gemini_api_key_label: "Clave GEMINI_API_KEY oficial (Google AI Studio — sin terminal)",
    login_gemini_api_key_hint: "Se pasa solo vía variable GEMINI_API_KEY a la CLI oficial.",
    clear_btn: "Limpiar",
    login_test_btn: "Probar conexión",
    login_testing: "Probando…",
    login_ok: "Listo",
    login_failed: "Error",
    login_opened_terminal: "Se abrió Gemini CLI oficial para iniciar sesión con Google",
    login_local_url_label: "URL base",
    login_local_model_label: "Modelo",
    login_local_api_key: "Clave API (opcional)",
    login_use_backend_btn: "Usar",
    login_active_badge: "Activo",
    privacy_secret_guard_desc: concat!(
        "Detecta claves API y tokens en mensajes y adjuntos del portapapeles ",
        "antes de enviar."
    ),
    privacy_fullscreen_desc: concat!(
        "Desactiva temporalmente siempre visible cuando hay una app o juego ",
        "a pantalla completa."
    ),

    toast_image_attached: "Imagen del portapapeles adjuntada",
    toast_error_snap_attached: "Captura de error adjuntada",
    toast_error_snap_empty: "No hay error en portapapeles ni git diff",
    toast_git_diff_attached: "git diff adjuntado",
    toast_git_diff_empty: "No hay cambios git sin confirmar",
    toast_clipboard_attached: "Texto del portapapeles adjuntado",
    toast_clipboard_empty: "El portapapeles está vacío",
    toast_copied: "Copiado al portapapeles",
    toast_handoff_copied: "Handoff Markdown copiado al portapapeles",
    toast_install_cmd_copied: "Comando de instalación copiado",
    toast_stopped: "Detenido (Esc)",
    toast_backend_prefix: "Backend",
    toast_lang_prefix: "Idioma",
    toast_hotkey_prefix: "Atajo global",
    toast_settings_saved: "Ajustes guardados",
    toast_workspace_updated: "Proyecto actualizado",
    toast_workspace_invalid: "La carpeta no existe",
    toast_folder_added: "Carpeta permitida añadida",
    toast_path_blocked: "Archivo externo bloqueado por la política de carpetas",
    toast_diff_copied: "Parche Diff copiado al portapapeles",
    toast_no_checkpoint: "No hay punto de restauración disponible",
    fullscreen_yield: "Pantalla completa detectada: cedido siempre visible",

    demo_chat_user: concat!(
        "@crates/dock-core/src/security.rs ",
        "Añade un helper para ocultar claves API antes de enviar prompts."
    ),
    demo_chat_assistant: concat!(
        "Añadí un escáner previo al envío que enmascara claves API y tokens ",
        "antes de que salgan de tu equipo:\n\n",
        "```rust\n",
        "pub fn mask_secrets(text: &str) -> String {\n",
        "    let mut out = text.to_string();\n",
        "    for (kind, re) in secret_patterns() {\n",
        "        let tag = format!(\"[REDACTED:{kind}]\");\n",
        "        out = re.replace_all(&out, tag.as_str()).into_owned();\n",
        "    }\n",
        "    out\n",
        "}\n",
        "```\n\n",
        "- Detecta prefijos de Google AI, GitHub, OpenAI y Slack\n",
        "- Revisa tanto el mensaje como fragmentos del portapapeles\n",
        "- Ofrece **Enmascarar y enviar** en 1 clic sobre el compositor"
    ),
    demo_diff_user: "Protege los prompts y adjuntos del portapapeles frente a fugas de claves API.",
    demo_diff_assistant: concat!(
        "Implementé `SecurityGuard::scan_secrets` y `mask_secrets` en ",
        "`crates/dock-core/src/security.rs` con **Enmascarar y enviar**."
    ),
    demo_diff_reason: "Detectar y enmascarar claves API filtradas antes de enviar",
    demo_search_session_title: "Guardia de claves API antes de enviar",
    demo_search_snippet: "Implementado [mask_secrets] para ocultar claves antes de enviar",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_five_languages_roundtrip_and_non_empty() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
            let s = tr(lang);
            assert!(!s.welcome_title.is_empty());
            assert!(!s.setup_title.is_empty());
            assert!(!s.secret_mask_send.is_empty());
            assert!(!s.trademark_disclaimer.is_empty());
            assert!(!s.copy_handoff_btn.is_empty());
            assert!(!s.demo_chat_assistant.contains("#0B0E14"));
            assert!(!s.demo_chat_assistant.contains("34px"));
            assert!(!s.setup_start_btn.contains("->"));
            assert!(!s.settings_fallback.contains("->"));
            assert!(s.settings_fallback.contains('→'));
        }
    }

    #[test]
    fn locale_parsing_handles_windows_and_unix_formats() {
        assert_eq!(Lang::from_code("ko-KR"), Some(Lang::Ko));
        assert_eq!(Lang::from_code("ko_KR.UTF-8"), Some(Lang::Ko));
        assert_eq!(Lang::from_code("Korean_Korea.949"), Some(Lang::Ko));
        assert_eq!(Lang::from_code("ja_JP"), Some(Lang::Ja));
        assert_eq!(Lang::from_code("zh_CN.UTF-8"), Some(Lang::ZhCn));
        assert_eq!(Lang::from_code("es-ES@euro"), Some(Lang::Es));
        assert_eq!(Lang::from_code("en-US"), Some(Lang::En));
        assert_eq!(Lang::from_code("fr-FR"), None);
    }
}
