use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::net::SocketAddr;
use uuid::Uuid;

/// Unique identifier for a session
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SessionId(pub Uuid);

impl SessionId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for SessionId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for a listener
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ListenerId(pub Uuid);

impl ListenerId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for ListenerId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for ListenerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Operating system type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsType {
    Linux,
    Windows,
    MacOs,
    FreeBsd,
    Unknown,
}

impl fmt::Display for OsType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OsType::Linux => write!(f, "Linux"),
            OsType::Windows => write!(f, "Windows"),
            OsType::MacOs => write!(f, "macOS"),
            OsType::FreeBsd => write!(f, "FreeBSD"),
            OsType::Unknown => write!(f, "Unknown"),
        }
    }
}

/// Privilege level of a session
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrivilegeLevel {
    User,
    Administrator,
    Root,
    System,
    Unknown,
}

impl fmt::Display for PrivilegeLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PrivilegeLevel::User => write!(f, "User"),
            PrivilegeLevel::Administrator => write!(f, "Administrator"),
            PrivilegeLevel::Root => write!(f, "Root"),
            PrivilegeLevel::System => write!(f, "System"),
            PrivilegeLevel::Unknown => write!(f, "Unknown"),
        }
    }
}

/// Transport type for a session
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransportType {
    Tcp,
    Udp,
    Http,
    Https,
    Dns,
    Smb,
    Ssh,
    Custom,
}

impl fmt::Display for TransportType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransportType::Tcp => write!(f, "TCP"),
            TransportType::Udp => write!(f, "UDP"),
            TransportType::Http => write!(f, "HTTP"),
            TransportType::Https => write!(f, "HTTPS"),
            TransportType::Dns => write!(f, "DNS"),
            TransportType::Smb => write!(f, "SMB"),
            TransportType::Ssh => write!(f, "SSH"),
            TransportType::Custom => write!(f, "Custom"),
        }
    }
}

/// Shell type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShellType {
    Bash,
    Sh,
    Zsh,
    PowerShell,
    Cmd,
    Custom,
}

impl fmt::Display for ShellType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ShellType::Bash => write!(f, "bash"),
            ShellType::Sh => write!(f, "sh"),
            ShellType::Zsh => write!(f, "zsh"),
            ShellType::PowerShell => write!(f, "PowerShell"),
            ShellType::Cmd => write!(f, "cmd"),
            ShellType::Custom => write!(f, "custom"),
        }
    }
}

/// Current state of a session
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionState {
    Connecting,
    Active,
    Background,
    Disconnected,
    Error,
}

impl fmt::Display for SessionState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionState::Connecting => write!(f, "Connecting"),
            SessionState::Active => write!(f, "Active"),
            SessionState::Background => write!(f, "Background"),
            SessionState::Disconnected => write!(f, "Disconnected"),
            SessionState::Error => write!(f, "Error"),
        }
    }
}

/// Listener state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ListenerState {
    Starting,
    Running,
    Stopped,
    Error,
}

impl fmt::Display for ListenerState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ListenerState::Starting => write!(f, "Starting"),
            ListenerState::Running => write!(f, "Running"),
            ListenerState::Stopped => write!(f, "Stopped"),
            ListenerState::Error => write!(f, "Error"),
        }
    }
}

/// Listener type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ListenerType {
    ReverseShell,
    BindShell,
    HttpsReverse,
    DnsReverse,
    SmbReverse,
}

impl fmt::Display for ListenerType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ListenerType::ReverseShell => write!(f, "Reverse Shell"),
            ListenerType::BindShell => write!(f, "Bind Shell"),
            ListenerType::HttpsReverse => write!(f, "HTTPS Reverse"),
            ListenerType::DnsReverse => write!(f, "DNS Reverse"),
            ListenerType::SmbReverse => write!(f, "SMB Reverse"),
        }
    }
}

/// Host information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostInfo {
    pub hostname: Option<String>,
    pub os_type: OsType,
    pub os_version: Option<String>,
    pub architecture: Option<String>,
    pub ip_address: Option<String>,
    pub mac_address: Option<String>,
}

/// Session metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionMetadata {
    pub id: SessionId,
    pub created_at: DateTime<Utc>,
    pub last_activity: DateTime<Utc>,
    pub remote_addr: SocketAddr,
    pub state: SessionState,
    pub transport: TransportType,
    pub shell_type: ShellType,
    pub host_info: HostInfo,
    pub username: Option<String>,
    pub privilege: PrivilegeLevel,
    pub current_directory: Option<String>,
}

/// Listener configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListenerConfig {
    pub id: ListenerId,
    pub name: String,
    pub listener_type: ListenerType,
    pub bind_address: String,
    pub bind_port: u16,
    pub transport: TransportType,
    pub payload_type: Option<String>,
}

/// Listener metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListenerMetadata {
    pub config: ListenerConfig,
    pub state: ListenerState,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub connection_count: usize,
    pub error_message: Option<String>,
}

/// File upload request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileUpload {
    pub session_id: SessionId,
    pub local_path: String,
    pub remote_path: String,
    pub size: u64,
    pub executable: bool,
}

/// File download request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileDownload {
    pub session_id: SessionId,
    pub remote_path: String,
    pub local_path: String,
}

/// Command execution request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandRequest {
    pub session_id: SessionId,
    pub command: String,
    pub args: Vec<String>,
    pub background: bool,
}

/// Command execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub session_id: SessionId,
    pub command: String,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timestamp: DateTime<Utc>,
}
