use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
struct SkillFrontmatter {
    name: String,
    #[serde(default)]
    description: String,
}

/// Parsed `SKILL.md` entry ready for `/skill` autocomplete and prompt injection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillEntry {
    pub name: String,
    pub description: String,
    pub body: String,
    pub source_path: PathBuf,
}

/// Scans global (`~/.gemini/skills`, custom path) and workspace (`.agent/skills`, `skills/`)
/// directories for `SKILL.md` files with YAML frontmatter.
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

    /// Scans default global + workspace skill roots.
    pub fn scan_default_roots(&mut self, workspace_root: &Path, extra_dir: Option<&Path>) {
        self.skills.clear();

        let mut roots = Vec::new();
        if let Some(home) = dirs::home_dir() {
            roots.push(home.join(".gemini").join("skills"));
        }
        if let Some(extra) = extra_dir {
            roots.push(extra.to_path_buf());
        }
        roots.push(workspace_root.join(".agent").join("skills"));
        roots.push(workspace_root.join("skills"));

        for root in roots {
            self.scan_directory(&root);
        }
        self.skills.sort_by(|a, b| a.name.cmp(&b.name));
        self.skills.dedup_by(|a, b| a.name == b.name);
    }

    /// Recursively loads `SKILL.md` files under `dir`.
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

    /// Parses YAML frontmatter (`---` ... `---`) and markdown body from a `SKILL.md` file.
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

    /// Returns matching skills for `/prefix` autocomplete in the chat composer.
    pub fn suggest(&self, slash_query: &str) -> Vec<&SkillEntry> {
        let q = slash_query.trim_start_matches('/').to_ascii_lowercase();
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

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn parses_yaml_frontmatter_and_autocompletes() {
        let dir = tempdir().expect("tempdir");
        let skill_dir = dir.path().join(".agent").join("skills").join("rust-review");
        std::fs::create_dir_all(&skill_dir).expect("mkdir");
        let skill_md = skill_dir.join("SKILL.md");
        std::fs::write(
            &skill_md,
            "---\nname: rust-review\ndescription: Strict Rust clippy and safety review\n---\n# Instructions\nCheck all unsafe blocks.\n",
        )
        .expect("write skill");

        let mut loader = SkillLoader::new();
        loader.scan_default_roots(dir.path(), None);

        let hits = loader.suggest("/rust");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].name, "rust-review");
        assert!(hits[0].description.contains("clippy"));

        let injected = loader
            .inject_skill("rust-review", "Audit lib.rs")
            .expect("inject");
        assert!(injected.contains("Check all unsafe blocks."));
        assert!(injected.contains("Audit lib.rs"));
    }
}
