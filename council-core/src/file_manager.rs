use crate::events::{Event, EventBus};
use crate::types::*;
use anyhow::Result;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::fs;
use tokio::io::AsyncReadExt;
use tracing::{debug, info};

/// Managed file entry
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ManagedFile {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub description: Option<String>,
    pub tags: Vec<String>,
}

/// File manager handles tool storage and deployment
pub struct FileManager {
    tools_dir: PathBuf,
    managed_files: Arc<RwLock<HashMap<String, ManagedFile>>>,
    event_bus: EventBus,
}

impl FileManager {
    pub fn new(tools_dir: PathBuf, event_bus: EventBus) -> Self {
        Self {
            tools_dir,
            managed_files: Arc::new(RwLock::new(HashMap::new())),
            event_bus,
        }
    }

    pub async fn initialize(&self) -> Result<()> {
        fs::create_dir_all(&self.tools_dir).await?;
        info!("File manager initialized at {:?}", self.tools_dir);
        Ok(())
    }

    pub async fn add_tool(
        &self,
        name: String,
        source_path: PathBuf,
        description: Option<String>,
        tags: Vec<String>,
    ) -> Result<()> {
        let dest_path = self.tools_dir.join(&name);

        // Copy file to tools directory
        fs::copy(&source_path, &dest_path).await?;

        let metadata = fs::metadata(&dest_path).await?;

        let managed_file = ManagedFile {
            name: name.clone(),
            path: dest_path,
            size: metadata.len(),
            description,
            tags,
        };

        self.managed_files
            .write()
            .insert(name.clone(), managed_file);

        info!("Added tool: {}", name);

        Ok(())
    }

    pub fn get_tool(&self, name: &str) -> Option<ManagedFile> {
        self.managed_files.read().get(name).cloned()
    }

    pub fn list_tools(&self) -> Vec<ManagedFile> {
        self.managed_files
            .read()
            .values()
            .cloned()
            .collect()
    }

    pub async fn read_tool(&self, name: &str) -> Result<Vec<u8>> {
        let file = self
            .get_tool(name)
            .ok_or_else(|| anyhow::anyhow!("Tool not found: {}", name))?;

        let mut file_handle = fs::File::open(&file.path).await?;
        let mut buffer = Vec::new();
        file_handle.read_to_end(&mut buffer).await?;

        Ok(buffer)
    }

    pub async fn deploy_tool(
        &self,
        session_id: SessionId,
        tool_name: &str,
        remote_path: &str,
    ) -> Result<()> {
        let data = self.read_tool(tool_name).await?;

        self.event_bus
            .publish(Event::FileUploadStarted {
                session_id,
                path: remote_path.to_string(),
                size: data.len() as u64,
            })
            .await;

        // In a real implementation, this would transfer to the session
        // For now, we just simulate completion
        debug!(
            "Deploying tool {} ({} bytes) to session {} at {}",
            tool_name,
            data.len(),
            session_id,
            remote_path
        );

        self.event_bus
            .publish(Event::FileUploadCompleted {
                session_id,
                path: remote_path.to_string(),
            })
            .await;

        Ok(())
    }
}
