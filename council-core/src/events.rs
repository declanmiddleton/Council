use crate::types::*;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Event types that can occur in the system
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum Event {
    /// Listener events
    ListenerCreated(ListenerMetadata),
    ListenerStarted { listener_id: ListenerId, address: String },
    ListenerStopped { listener_id: ListenerId, reason: String },
    ListenerError { listener_id: ListenerId, error: String },
    
    /// Session events
    SessionConnecting { session_id: SessionId, remote_addr: String },
    SessionEstablished(SessionMetadata),
    SessionDisconnected { session_id: SessionId, reason: String },
    SessionBackgrounded { session_id: SessionId },
    SessionForegrounded { session_id: SessionId },
    SessionError { session_id: SessionId, error: String },
    
    /// Command events
    CommandExecuted { session_id: SessionId, command: String },
    CommandOutput { session_id: SessionId, output: String, is_stderr: bool },
    CommandCompleted(CommandResult),
    
    /// File events
    FileUploadStarted { session_id: SessionId, path: String, size: u64 },
    FileUploadProgress { session_id: SessionId, path: String, bytes_transferred: u64, total: u64 },
    FileUploadCompleted { session_id: SessionId, path: String },
    FileUploadFailed { session_id: SessionId, path: String, error: String },
    FileDownloadStarted { session_id: SessionId, path: String },
    FileDownloadProgress { session_id: SessionId, path: String, bytes_transferred: u64, total: u64 },
    FileDownloadCompleted { session_id: SessionId, path: String, local_path: String },
    FileDownloadFailed { session_id: SessionId, path: String, error: String },
    
    /// Host events
    HostDiscovered { session_id: SessionId, info: HostInfo },
    HostUpdated { session_id: SessionId, info: HostInfo },
    
    /// Privilege escalation events
    PrivilegeEscalated { session_id: SessionId, from: PrivilegeLevel, to: PrivilegeLevel },
    
    /// Enumeration events
    EnumerationStarted { session_id: SessionId, tool: String },
    EnumerationCompleted { session_id: SessionId, tool: String, findings: String },
    EnumerationFailed { session_id: SessionId, tool: String, error: String },
    
    /// System events
    EngineStarted,
    EngineStopped,
    ConfigUpdated { key: String, value: String },
}

/// Event envelope with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub id: uuid::Uuid,
    pub timestamp: DateTime<Utc>,
    pub event: Event,
}

impl EventEnvelope {
    pub fn new(event: Event) -> Self {
        Self {
            id: uuid::Uuid::new_v4(),
            timestamp: Utc::now(),
            event,
        }
    }
}

impl Event {
    pub fn event_type_name(&self) -> &'static str {
        match self {
            Event::ListenerCreated(_) => "ListenerCreated",
            Event::ListenerStarted { .. } => "ListenerStarted",
            Event::ListenerStopped { .. } => "ListenerStopped",
            Event::ListenerError { .. } => "ListenerError",
            Event::SessionConnecting { .. } => "SessionConnecting",
            Event::SessionEstablished(_) => "SessionEstablished",
            Event::SessionDisconnected { .. } => "SessionDisconnected",
            Event::SessionBackgrounded { .. } => "SessionBackgrounded",
            Event::SessionForegrounded { .. } => "SessionForegrounded",
            Event::SessionError { .. } => "SessionError",
            Event::CommandExecuted { .. } => "CommandExecuted",
            Event::CommandOutput { .. } => "CommandOutput",
            Event::CommandCompleted(_) => "CommandCompleted",
            Event::FileUploadStarted { .. } => "FileUploadStarted",
            Event::FileUploadProgress { .. } => "FileUploadProgress",
            Event::FileUploadCompleted { .. } => "FileUploadCompleted",
            Event::FileUploadFailed { .. } => "FileUploadFailed",
            Event::FileDownloadStarted { .. } => "FileDownloadStarted",
            Event::FileDownloadProgress { .. } => "FileDownloadProgress",
            Event::FileDownloadCompleted { .. } => "FileDownloadCompleted",
            Event::FileDownloadFailed { .. } => "FileDownloadFailed",
            Event::HostDiscovered { .. } => "HostDiscovered",
            Event::HostUpdated { .. } => "HostUpdated",
            Event::PrivilegeEscalated { .. } => "PrivilegeEscalated",
            Event::EnumerationStarted { .. } => "EnumerationStarted",
            Event::EnumerationCompleted { .. } => "EnumerationCompleted",
            Event::EnumerationFailed { .. } => "EnumerationFailed",
            Event::EngineStarted => "EngineStarted",
            Event::EngineStopped => "EngineStopped",
            Event::ConfigUpdated { .. } => "ConfigUpdated",
        }
    }
}

/// Event subscriber trait
#[async_trait::async_trait]
pub trait EventSubscriber: Send + Sync {
    async fn on_event(&self, event: &EventEnvelope);
}

/// Event bus for distributing events to subscribers
#[derive(Clone)]
pub struct EventBus {
    subscribers: std::sync::Arc<parking_lot::RwLock<Vec<std::sync::Arc<dyn EventSubscriber>>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            subscribers: std::sync::Arc::new(parking_lot::RwLock::new(Vec::new())),
        }
    }
    
    pub fn subscribe(&self, subscriber: std::sync::Arc<dyn EventSubscriber>) {
        self.subscribers.write().push(subscriber);
    }
    
    pub async fn publish(&self, event: Event) {
        let envelope = EventEnvelope::new(event);
        let subscribers = self.subscribers.read().clone();
        
        for subscriber in subscribers {
            subscriber.on_event(&envelope).await;
        }
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}
