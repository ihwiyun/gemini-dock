use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
struct SkillFrontmatter {
    name: String,
    #[serde(default)]
    description: String,
}

/// Parsed `SKILL.md` entry ready for `@skill` autocomplete and prompt injection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillEntry {
    pub name: String,
    pub description: String,
    pub body: String,
    pub source_path: PathBuf,
}

/// Scans global (`~/.gemini/skills`, `~/.agents/skills`, `~/.claude/skills`) and workspace
/// (`.gemini/skills`, `.agents/skills`, `.agent/skills`, `skills/`) directories for `SKILL.md`.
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
        self.skills.clear();

        let mut roots = Vec::new();
        if let Some(home) = dirs::home_dir() {
            roots.push(home.join(".gemini").join("skills"));
            roots.push(home.join(".agents").join("skills"));
            roots.push(home.join(".claude").join("skills"));
        }
        if let Some(extra) = extra_dir {
            roots.push(extra.to_path_buf());
        }
        roots.push(workspace_root.join(".gemini").join("skills"));
        roots.push(workspace_root.join(".agents").join("skills"));
        roots.push(workspace_root.join(".agent").join("skills"));
        roots.push(workspace_root.join("skills"));

        for root in roots {
            self.scan_directory(&root);
        }
        self.skills.sort_by(|a, b| a.name.cmp(&b.name));
        self.skills.dedup_by(|a, b| a.name == b.name);
    }

    /// Loads `SKILL.md` files under `dir`.
    pub fn scan_directory(&mut self, dir: &Path) {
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
                    if let Some(parsed) = Self::parse_skill_file(&skill_file) {
                        self.skills.push(parsed);
                    }
                }
            } else if path
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("SKILL.md"))
            {
                if let Some(parsed) = Self::parse_skill_file(&path) {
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

/// Discovered MCP server entry parsed from `mcp_config.json` or `.gemini/settings.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerEntry {
    pub name: String,
    pub transport: String,
    pub source_path: PathBuf,
    pub enabled: bool,
}

/// Auto-discovers MCP server configurations from existing Gemini/Antigravity/workspace JSON files.
#[derive(Debug, Default, Clone)]
pub struct McpRegistry {
    pub servers: Vec<McpServerEntry>,
}

impl McpRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn scan_default_configs(&mut self, workspace_root: &Path) {
        self.servers.clear();
        let mut candidates = Vec::new();
        if let Some(home) = dirs::home_dir() {
            candidates.push(
                home.join(".gemini")
                    .join("antigravity")
                    .join("mcp_config.json"),
            );
            candidates.push(home.join(".gemini").join("mcp_config.json"));
            candidates.push(home.join(".gemini").join("settings.json"));
        }
        candidates.push(workspace_root.join(".gemini").join("mcp_config.json"));
        candidates.push(workspace_root.join("mcp_config.json"));

        for path in candidates {
            if path.is_file() {
                self.parse_config_file(&path);
            }
        }
        self.servers.sort_by(|a, b| a.name.cmp(&b.name));
        self.servers.dedup_by(|a, b| a.name == b.name);
    }

    pub fn parse_config_file(&mut self, path: &Path) {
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
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn parses_yaml_frontmatter_and_mcp_config() {
        let dir = tempdir().expect("tempdir");
        let skill_dir = dir
            .path()
            .join(".gemini")
            .join("skills")
            .join("rust-review");
        std::fs::create_dir_all(&skill_dir).expect("mkdir");
        std::fs::write(
            skill_dir.join("SKILL.md"),
            "---\nname: rust-review\ndescription: Strict Rust review\n---\nCheck unsafe.\n",
        )
        .expect("write skill");

        let mut loader = SkillLoader::new();
        loader.scan_default_roots(dir.path(), None);
        assert_eq!(loader.suggest("@rust").len(), 1);

        let mcp_path = dir.path().join("mcp_config.json");
        std::fs::write(
            &mcp_path,
            r#"{"mcpServers":{"github":{"command":"npx","args":["-y","@modelcontextprotocol/server-github"]},"local-http":{"url":"http://127.0.0.1:9000"}}}"#,
        )
        .expect("write mcp");

        let mut mcp = McpRegistry::new();
        mcp.scan_default_configs(dir.path());
        assert!(mcp.servers.iter().any(|s| s.name == "github"));
        assert!(mcp.servers.iter().any(|s| s.name == "local-http"));
    }
}
