//! Workspace manager for OpenAgents

use std::path::PathBuf;

/// Workspace manager for managing agent workspaces
pub struct WorkspaceManager {
    /// Workspace path
    workspace_path: PathBuf,
}

impl WorkspaceManager {
    /// Create a new workspace manager
    pub fn new(workspace_path: &str) -> Self {
        Self {
            workspace_path: PathBuf::from(workspace_path),
        }
    }

    /// Initialize the workspace
    pub fn initialize_workspace(&self) -> anyhow::Result<()> {
        std::fs::create_dir_all(&self.workspace_path)?;
        Ok(())
    }

    /// Get workspace path
    pub fn workspace_path(&self) -> &PathBuf {
        &self.workspace_path
    }
}

/// Create a temporary workspace
pub fn create_temporary_workspace() -> WorkspaceManager {
    let temp_dir = std::env::temp_dir();
    let workspace_path = temp_dir.join(format!("openagents-temp-{}", uuid::Uuid::new_v4()));
    WorkspaceManager::new(workspace_path.to_string_lossy().as_ref())
}