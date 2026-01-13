use council_core::{payload::PayloadConfig, *};
use serde::{Deserialize, Serialize};

/// Commands that can be sent to the engine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EngineCommand {
    // Listener commands
    CreateListener(ListenerConfig),
    StartListener(ListenerId),
    StopListener(ListenerId),
    RemoveListener(ListenerId),
    
    // Session commands
    SendCommand { session_id: SessionId, command: String },
    BackgroundSession(SessionId),
    ForegroundSession(SessionId),
    
    // Query commands
    GetStats,
    ListListeners,
    ListSessions,
    GetSession(SessionId),
    
    // Payload commands
    GeneratePayload(PayloadConfig),
    GenerateOneliner(PayloadConfig),
    
    // File commands
    UploadFile { session_id: SessionId, local_path: String, remote_path: String },
    DownloadFile { session_id: SessionId, remote_path: String, local_path: String },
    
    // Tool commands
    DeployTool { session_id: SessionId, tool_name: String, remote_path: String },
    ListTools,
}

/// Responses from the engine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EngineResponse {
    // Success responses
    Ok,
    ListenerId(ListenerId),
    Stats(EngineStats),
    Listeners(Vec<ListenerMetadata>),
    Sessions(Vec<SessionMetadata>),
    Session(Option<SessionMetadata>),
    Payload(Vec<u8>),
    Oneliner(String),
    Tools(Vec<council_core::file_manager::ManagedFile>),
    
    // Error response
    Error(String),
}
