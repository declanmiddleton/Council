use crate::events::{Event, EventBus, EventSubscriber};
use crate::file_manager::FileManager;
use crate::listener::ListenerManager;
use crate::payload::PayloadGenerator;
use crate::session::SessionManager;
use crate::types::*;
use anyhow::Result;
use parking_lot::RwLock;
use std::path::PathBuf;
use std::sync::Arc;
use tracing::{info, warn};

/// Statistics about the engine state
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EngineStats {
    pub active_sessions: usize,
    pub total_sessions: usize,
    pub running_listeners: usize,
    pub total_listeners: usize,
    pub managed_tools: usize,
}

/// Main engine coordinating all components
pub struct CouncilEngine {
    event_bus: EventBus,
    session_manager: Arc<SessionManager>,
    listener_manager: Arc<ListenerManager>,
    file_manager: Arc<FileManager>,
    payload_generator: Arc<PayloadGenerator>,
    config: Arc<RwLock<EngineConfig>>,
}

#[derive(Debug, Clone)]
pub struct EngineConfig {
    pub tools_dir: PathBuf,
    pub _log_dir: PathBuf,
    pub max_sessions: usize,
    pub max_listeners: usize,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            tools_dir: PathBuf::from("./tools"),
            _log_dir: PathBuf::from("./logs"),
            max_sessions: 1000,
            max_listeners: 50,
        }
    }
}

impl CouncilEngine {
    pub fn new(config: EngineConfig) -> Self {
        let event_bus = EventBus::new();
        let session_manager = Arc::new(SessionManager::new(event_bus.clone()));
        let listener_manager = Arc::new(ListenerManager::new(
            session_manager.clone(),
            event_bus.clone(),
        ));
        let file_manager = Arc::new(FileManager::new(
            config.tools_dir.clone(),
            event_bus.clone(),
        ));
        let payload_generator = Arc::new(PayloadGenerator::new());

        Self {
            event_bus,
            session_manager,
            listener_manager,
            file_manager,
            payload_generator,
            config: Arc::new(RwLock::new(config)),
        }
    }

    pub async fn start(&self) -> Result<()> {
        info!("Starting Council engine");

        self.file_manager.initialize().await?;

        self.event_bus.publish(Event::EngineStarted).await;

        Ok(())
    }

    pub async fn stop(&self) -> Result<()> {
        info!("Stopping Council engine");

        // Stop all listeners
        let listener_ids: Vec<_> = self
            .listener_manager
            .list_listeners()
            .iter()
            .map(|l| l.config.id)
            .collect();

        for id in listener_ids {
            if let Err(e) = self.listener_manager.stop_listener(id).await {
                warn!("Error stopping listener {}: {}", id, e);
            }
        }

        self.event_bus.publish(Event::EngineStopped).await;

        Ok(())
    }

    pub fn event_bus(&self) -> &EventBus {
        &self.event_bus
    }

    pub fn session_manager(&self) -> Arc<SessionManager> {
        self.session_manager.clone()
    }

    pub fn listener_manager(&self) -> Arc<ListenerManager> {
        self.listener_manager.clone()
    }

    pub fn file_manager(&self) -> Arc<FileManager> {
        self.file_manager.clone()
    }

    pub fn payload_generator(&self) -> Arc<PayloadGenerator> {
        self.payload_generator.clone()
    }

    pub fn stats(&self) -> EngineStats {
        EngineStats {
            active_sessions: self.session_manager.active_session_count(),
            total_sessions: self.session_manager.list_sessions().len(),
            running_listeners: self.listener_manager.running_listener_count(),
            total_listeners: self.listener_manager.list_listeners().len(),
            managed_tools: self.file_manager.list_tools().len(),
        }
    }

    pub async fn create_listener(&self, config: ListenerConfig) -> Result<ListenerId> {
        self.listener_manager.create_listener(config).await
    }

    pub async fn start_listener(&self, id: ListenerId) -> Result<()> {
        self.listener_manager.start_listener(id).await
    }

    pub async fn stop_listener(&self, id: ListenerId) -> Result<()> {
        self.listener_manager.stop_listener(id).await
    }

    pub fn list_listeners(&self) -> Vec<ListenerMetadata> {
        self.listener_manager.list_listeners()
    }

    pub fn list_sessions(&self) -> Vec<SessionMetadata> {
        self.session_manager.list_sessions()
    }

    pub fn get_session(&self, id: SessionId) -> Option<Arc<crate::session::Session>> {
        self.session_manager.get_session(id)
    }

    pub async fn send_command(&self, session_id: SessionId, command: &str) -> Result<()> {
        let session = self
            .session_manager
            .get_session(session_id)
            .ok_or_else(|| anyhow::anyhow!("Session not found"))?;

        session.send_command(command).await
    }

    pub fn generate_payload(&self, config: &crate::payload::PayloadConfig) -> Result<Vec<u8>> {
        self.payload_generator.generate(config)
    }

    pub fn generate_oneliner(&self, config: &crate::payload::PayloadConfig) -> Result<String> {
        self.payload_generator.generate_oneliner(config)
    }
}

/// Event logger that writes events to disk
pub struct EventLogger {
    _log_dir: PathBuf,
}

impl EventLogger {
    pub fn new(log_dir: PathBuf) -> Self {
        Self { _log_dir: log_dir }
    }
}

#[async_trait::async_trait]
impl EventSubscriber for EventLogger {
    async fn on_event(&self, event: &crate::events::EventEnvelope) {
        // In a real implementation, this would write to disk
        tracing::debug!("Event: {:?}", event);
    }
}
