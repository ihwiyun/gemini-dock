use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
struct SkillFrontmatter {
    name: String,
    #[serde(default)]
    description: String,
}

/// Parsed `SKILL.md` entry ready for `@skill` / `/skill` autocomplete and prompt injection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillEntry {
    pub name: String,
    pub description: String,
    pub body: String,
    pub source_path: PathBuf,
    #[serde(default)]
    pub source: String,
}

impl SkillEntry {
    /// Returns the short source origin tag (`"Gemini"`, `"Antigravity"`, `"Claude"`, `"Agents"`, or `"Project"`).
    pub fn source_origin(&self) -> &str {
        if !self.source.is_empty() {
            &self.source
        } else {
            infer_skill_origin(&self.source_path)
        }
    }
}

fn infer_skill_origin(path: &Path) -> &'static str {
    let norm = path
        .to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase();
    if norm.contains("/.gemini/antigravity/") || norm.ends_with("/.gemini/antigravity/skills") {
        "Antigravity"
    } else if norm.contains("/.claude/") || norm.ends_with("/.claude/skills") {
        "Claude"
    } else if norm.contains("/.gemini/") || norm.ends_with("/.gemini/skills") {
        "Gemini"
    } else if norm.contains("/.agents/") || norm.ends_with("/.agents/skills") {
        "Agents"
    } else {
        "Project"
    }
}

fn infer_mcp_origin(path: &Path) -> &'static str {
    let norm = path
        .to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase();
    if norm.contains("/.gemini/antigravity/") {
        "Antigravity"
    } else if norm.ends_with("/.claude.json") || norm.contains("/.claude/") {
        "Claude"
    } else if norm.contains("/.gemini/") {
        "Gemini"
    } else {
        "Project"
    }
}

/// Scans global (`~/.gemini/antigravity/skills`, `~/.gemini/skills`, `~/.claude/skills`,
/// `~/.agents/skills`) and workspace (`.claude/skills`, `.gemini/skills`, `.agents/skills`,
/// `.agent/skills`, `skills/`) directories for `SKILL.md`.
#[derive(Debug, Default, Clone)]
pub struct SkillLoader {
    skills: Vec<SkillEntry>,
}

impl SkillLoader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn skills(&self) -> &[SkillEntry] {
        &self.skills
    }

    /// Scans all standard global + workspace skill roots.
    pub fn scan_default_roots(&mut self, workspace_root: &Path, extra_dir: Option<&Path>) {
        let home = dirs::home_dir();
        self.scan_roots(home.as_deref(), workspace_root, extra_dir);
    }

    /// Scans global roots under `home_dir` and project roots under `workspace_root`.
    /// Workspace skills take precedence over global skills when names collide.
    pub fn scan_roots(
        &mut self,
        home_dir: Option<&Path>,
        workspace_root: &Path,
        extra_dir: Option<&Path>,
    ) {
        self.skills.clear();

        let mut roots: Vec<(PathBuf, &'static str)> = vec![
            (workspace_root.join(".claude").join("skills"), "Claude"),
            (workspace_root.join(".gemini").join("skills"), "Project"),
            (workspace_root.join(".agents").join("skills"), "Project"),
            (workspace_root.join(".agent").join("skills"), "Project"),
            (workspace_root.join("skills"), "Project"),
        ];
        if let Some(extra) = extra_dir {
            roots.push((extra.to_path_buf(), infer_skill_origin(extra)));
        }
        if let Some(home) = home_dir {
            roots.push((
                home.join(".gemini").join("antigravity").join("skills"),
                "Antigravity",
            ));
            roots.push((home.join(".gemini").join("skills"), "Gemini"));
            roots.push((home.join(".claude").join("skills"), "Claude"));
            roots.push((home.join(".agents").join("skills"), "Agents"));
        }

        for (root, origin) in roots {
            self.scan_directory_with_origin(&root, origin);
        }
        self.skills.sort_by(|a, b| a.name.cmp(&b.name));
        self.skills.dedup_by(|a, b| a.name == b.name);
    }

    /// Loads `SKILL.md` files under `dir`, inferring the source origin from `dir`.
    pub fn scan_directory(&mut self, dir: &Path) {
        self.scan_directory_with_origin(dir, infer_skill_origin(dir));
    }

    /// Loads `SKILL.md` files under `dir` and tags them with `origin`.
    pub fn scan_directory_with_origin(&mut self, dir: &Path, origin: &str) {
        if !dir.is_dir() {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let skill_file = path.join("SKILL.md");
                if skill_file.is_file() {
                    if let Some(mut parsed) = Self::parse_skill_file(&skill_file) {
                        parsed.source = origin.to_string();
                        self.skills.push(parsed);
                    }
                }
            } else if path
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("SKILL.md"))
            {
                if let Some(mut parsed) = Self::parse_skill_file(&path) {
                    parsed.source = origin.to_string();
                    self.skills.push(parsed);
                }
            }
        }
    }

    pub fn parse_skill_file(path: &Path) -> Option<SkillEntry> {
        let raw = std::fs::read_to_string(path).ok()?;
        Self::parse_skill_str(&raw, path)
    }

    pub fn parse_skill_str(raw: &str, source_path: &Path) -> Option<SkillEntry> {
        let normalized = raw.replace("\r\n", "\n");
        let rest = normalized.strip_prefix("---\n")?;
        let end_idx = rest.find("\n---")?;
        let yaml_block = &rest[..end_idx];
        let body = rest[end_idx + 4..].trim().to_string();

        let fm: SkillFrontmatter = serde_yaml::from_str(yaml_block).ok()?;
        let name = fm.name.trim().to_string();
        if name.is_empty() {
            return None;
        }
        Some(SkillEntry {
            name,
            description: fm.description.trim().to_string(),
            body,
            source: infer_skill_origin(source_path).to_string(),
            source_path: source_path.to_path_buf(),
        })
    }

    /// Returns matching skills for `@prefix` or `/prefix` autocomplete.
    pub fn suggest(&self, query: &str) -> Vec<&SkillEntry> {
        let q = query.trim_start_matches(['/', '@']).to_ascii_lowercase();
        self.skills
            .iter()
            .filter(|s| {
                q.is_empty()
                    || s.name.to_ascii_lowercase().contains(&q)
                    || s.description.to_ascii_lowercase().contains(&q)
            })
            .collect()
    }

    /// Injects a selected skill's instructions ahead of the user prompt.
    pub fn inject_skill(&self, skill_name: &str, user_prompt: &str) -> Option<String> {
        let entry = self
            .skills
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(skill_name))?;
        Some(format!(
            "[Active Skill: {}]\n{}\n\n[User Request]\n{}",
            entry.name, entry.body, user_prompt
        ))
    }
}

/// Discovered MCP server entry parsed read-only from Gemini, Antigravity, Claude, or workspace JSON.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerEntry {
    pub name: String,
    pub transport: String,
    pub source_path: PathBuf,
    pub enabled: bool,
    #[serde(default)]
    pub source: String,
}

impl McpServerEntry {
    /// Returns the short source origin tag (`"Gemini"`, `"Antigravity"`, `"Claude"`, or `"Project"`).
    pub fn source_origin(&self) -> &str {
        if !self.source.is_empty() {
            &self.source
        } else {
            infer_mcp_origin(&self.source_path)
        }
    }
}

/// Auto-discovers MCP server configurations read-only from Gemini, Antigravity, Claude, and workspace JSON files.
#[derive(Debug, Default, Clone)]
pub struct McpRegistry {
    pub servers: Vec<McpServerEntry>,
}

impl McpRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn scan_default_configs(&mut self, workspace_root: &Path) {
        let home = dirs::home_dir();
        self.scan_configs(home.as_deref(), workspace_root);
    }

    /// Scans workspace and global MCP configs read-only (never fails on missing or malformed JSON).
    pub fn scan_configs(&mut self, home_dir: Option<&Path>, workspace_root: &Path) {
        self.servers.clear();
        let mut candidates: Vec<(PathBuf, &'static str)> = vec![
            (workspace_root.join(".mcp.json"), "Project"),
            (
                workspace_root.join(".gemini").join("mcp_config.json"),
                "Project",
            ),
            (workspace_root.join("mcp_config.json"), "Project"),
        ];
        if let Some(home) = home_dir {
            candidates.push((
                home.join(".gemini")
                    .join("antigravity")
                    .join("mcp_config.json"),
                "Antigravity",
            ));
            candidates.push((home.join(".gemini").join("mcp_config.json"), "Gemini"));
            candidates.push((home.join(".gemini").join("settings.json"), "Gemini"));
            candidates.push((home.join(".claude.json"), "Claude"));
        }

        for (path, origin) in candidates {
            if path.is_file() {
                self.parse_config_file_with_origin(&path, origin);
            }
        }
        self.servers.sort_by(|a, b| a.name.cmp(&b.name));
        self.servers.dedup_by(|a, b| a.name == b.name);
    }

    pub fn parse_config_file(&mut self, path: &Path) {
        self.parse_config_file_with_origin(path, infer_mcp_origin(path));
    }

    pub fn parse_config_file_with_origin(&mut self, path: &Path, origin: &str) {
        let Ok(raw) = std::fs::read_to_string(path) else {
            return;
        };
        let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) else {
            return;
        };
        let Some(servers_obj) = json.get("mcpServers").and_then(|v| v.as_object()) else {
            return;
        };
        for (name, val) in servers_obj {
            let transport = if let Some(cmd) = val.get("command").and_then(|v| v.as_str()) {
                format!("stdio: {cmd}")
            } else if let Some(url) = val
                .get("serverUrl")
                .or_else(|| val.get("url"))
                .and_then(|v| v.as_str())
            {
                format!("http: {url}")
            } else {
                "configured".to_string()
            };
            let disabled = val
                .get("disabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            self.servers.push(McpServerEntry {
                name: name.clone(),
                transport,
                source_path: path.to_path_buf(),
                enabled: !disabled,
                source: origin.to_string(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn write_skill(root: &Path, rel_dir: &[&str], name: &str, desc: &str) {
        let mut dir = root.to_path_buf();
        for seg in rel_dir {
            dir.push(seg);
        }
        std::fs::create_dir_all(&dir).expect("mkdir");
        std::fs::write(
            dir.join("SKILL.md"),
            format!("---\nname: {name}\ndescription: {desc}\n---\nInstructions for {name}.\n"),
        )
        .expect("write skill");
    }

    #[test]
    fn parses_yaml_frontmatter_and_mcp_config() {
        let dir = tempdir().expect("tempdir");
        write_skill(
            dir.path(),
            &[".gemini", "skills", "rust-review"],
            "rust-review",
            "Strict Rust review",
        );

        let mut loader = SkillLoader::new();
        loader.scan_roots(None, dir.path(), None);
        let hits = loader.suggest("@rust");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].source_origin(), "Project");

        let mcp_path = dir.path().join("mcp_config.json");
        std::fs::write(
            &mcp_path,
            r#"{"mcpServers":{"github":{"command":"npx","args":["-y","@modelcontextprotocol/server-github"]},"local-http":{"url":"http://127.0.0.1:9000"}}}"#,
        )
        .expect("write mcp");

        let mut mcp = McpRegistry::new();
        mcp.scan_configs(None, dir.path());
        assert!(mcp
            .servers
            .iter()
            .any(|s| s.name == "github" && s.source_origin() == "Project"));
        assert!(mcp
            .servers
            .iter()
            .any(|s| s.name == "local-http" && s.source_origin() == "Project"));
    }

    #[test]
    fn unified_bridge_scans_all_origins_and_tags_sources() {
        let fake_home = tempdir().expect("home");
        let fake_ws = tempdir().expect("ws");

        write_skill(
            fake_home.path(),
            &[".gemini", "antigravity", "skills", "agy-plan"],
            "agy-plan",
            "Antigravity planner",
        );
        write_skill(
            fake_home.path(),
            &[".gemini", "skills", "gem-lint"],
            "gem-lint",
            "Gemini linter",
        );
        write_skill(
            fake_home.path(),
            &[".claude", "skills", "claude-global"],
            "claude-global",
            "Claude global skill",
        );
        write_skill(
            fake_home.path(),
            &[".agents", "skills", "agents-shared"],
            "agents-shared",
            "Shared agents skill",
        );
        write_skill(
            fake_ws.path(),
            &[".claude", "skills", "claude-ws"],
            "claude-ws",
            "Workspace Claude skill",
        );
        write_skill(
            fake_ws.path(),
            &[".gemini", "skills", "proj-helper"],
            "proj-helper",
            "Project skill",
        );

        let mut loader = SkillLoader::new();
        loader.scan_roots(Some(fake_home.path()), fake_ws.path(), None);

        let find_origin = |name: &str| {
            loader
                .skills()
                .iter()
                .find(|s| s.name == name)
                .map(|s| s.source_origin().to_string())
        };
        assert_eq!(find_origin("agy-plan").as_deref(), Some("Antigravity"));
        assert_eq!(find_origin("gem-lint").as_deref(), Some("Gemini"));
        assert_eq!(find_origin("claude-global").as_deref(), Some("Claude"));
        assert_eq!(find_origin("agents-shared").as_deref(), Some("Agents"));
        assert_eq!(find_origin("claude-ws").as_deref(), Some("Claude"));
        assert_eq!(find_origin("proj-helper").as_deref(), Some("Project"));

        // Verify slash prefix also works in suggest()
        assert_eq!(loader.suggest("/agy").len(), 1);
    }

    #[test]
    fn unified_mcp_bridge_reads_antigravity_claude_project_and_ignores_malformed() {
        let fake_home = tempdir().expect("home");
        let fake_ws = tempdir().expect("ws");

        let agy_dir = fake_home.path().join(".gemini").join("antigravity");
        std::fs::create_dir_all(&agy_dir).expect("mkdir agy");
        std::fs::write(
            agy_dir.join("mcp_config.json"),
            r#"{"mcpServers":{"agy-docs":{"serverUrl":"https://docs.example.com/mcp"}}}"#,
        )
        .expect("write agy mcp");

        std::fs::write(
            fake_home.path().join(".claude.json"),
            r#"{"mcpServers":{"claude-fs":{"command":"npx","args":["@mcp/fs"]}}}"#,
        )
        .expect("write claude mcp");

        std::fs::write(
            fake_ws.path().join(".mcp.json"),
            r#"{"mcpServers":{"ws-db":{"command":"uvx","args":["mcp-sqlite"]}}}"#,
        )
        .expect("write ws mcp");

        // Malformed JSON should be safely ignored
        std::fs::write(
            fake_home.path().join(".gemini").join("settings.json"),
            "{ not valid json",
        )
        .expect("write malformed");

        let mut mcp = McpRegistry::new();
        mcp.scan_configs(Some(fake_home.path()), fake_ws.path());

        let find_mcp = |name: &str| {
            mcp.servers
                .iter()
                .find(|s| s.name == name)
                .map(|s| s.source_origin().to_string())
        };
        assert_eq!(find_mcp("agy-docs").as_deref(), Some("Antigravity"));
        assert_eq!(find_mcp("claude-fs").as_deref(), Some("Claude"));
        assert_eq!(find_mcp("ws-db").as_deref(), Some("Project"));
    }
}
