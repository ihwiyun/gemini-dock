//! Core agent runtime for `gemini-dock`:
//! - `security`: Path-escape defense, `<untrusted_data>` tagging, and destructive command approval gate.
//! - `tools`: 5 workspace tools (`read_file`, `write_patch`, `list_dir`/`grep_search`, `run_shell`, `git_checkpoint`).
//! - `attachments`: Drag-and-drop file/image classification and preview context builder.
//! - `skills`: `SKILL.md` YAML frontmatter loader with `/skill` autocomplete and prompt injection.
//! - `swarm`: Parallel sidebar worker pool (up to 4 workers) with per-file write locking.

pub mod attachments;
pub mod security;
pub mod skills;
pub mod swarm;
pub mod tools;

pub use attachments::{Attachment, AttachmentKind, AttachmentManager};
pub use security::{CommandDecision, SecurityError, SecurityGuard};
pub use skills::{SkillEntry, SkillLoader};
pub use swarm::{FileLockTable, SwarmManager, WorkerSession, WorkerStatus, MAX_WORKERS};
pub use tools::{Checkpoint, PatchResult, ToolError, ToolOutput, ToolRegistry};
