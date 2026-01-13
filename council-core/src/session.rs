use crate::events::{Event, EventBus};
use crate::types::*;
use anyhow::Result;
use bytes::Bytes;
use chrono::Utc;
use parking_lot::RwLock;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tracing::{error, info, warn};

/// Session handle for interacting with a remote target
pub struct Session {
    metadata: Arc<RwLock<SessionMetadata>>,
    stdin_tx: mpsc::UnboundedSender<Bytes>,
    stdout_rx: Arc<RwLock<Option<mpsc::UnboundedReceiver<Bytes>>>>,
    event_bus: EventBus,
}

impl Session {
    pub fn new(
        remote_addr: std::net::SocketAddr,
        transport: TransportType,
        shell_type: ShellType,
        stream: TcpStream,
        event_bus: EventBus,
    ) -> Self {
        let session_id = SessionId::new();
        let now = Utc::now();

        let metadata = SessionMetadata {
            id: session_id,
            created_at: now,
            last_activity: now,
            remote_addr,
            state: SessionState::Connecting,
            transport,
            shell_type,
            host_info: HostInfo {
                hostname: None,
                os_type: OsType::Unknown,
                os_version: None,
                architecture: None,
                ip_address: Some(remote_addr.ip().to_string()),
                mac_address: None,
            },
            username: None,
            privilege: PrivilegeLevel::Unknown,
            current_directory: None,
        };

        let (stdin_tx, stdin_rx) = mpsc::unbounded_channel();
        let (stdout_tx, stdout_rx) = mpsc::unbounded_channel();

        let session = Self {
            metadata: Arc::new(RwLock::new(metadata)),
            stdin_tx,
            stdout_rx: Arc::new(RwLock::new(Some(stdout_rx))),
            event_bus: event_bus.clone(),
        };

        // Spawn the I/O task
        let metadata_clone = session.metadata.clone();
        let event_bus_clone = event_bus.clone();
        tokio::spawn(async move {
            if let Err(e) = Self::io_task(
                session_id,
                stream,
                stdin_rx,
                stdout_tx,
                metadata_clone,
                event_bus_clone,
            )
            .await
            {
                error!("Session {} I/O task error: {}", session_id, e);
            }
        });

        session
    }

    async fn io_task(
        session_id: SessionId,
        mut stream: TcpStream,
        mut stdin_rx: mpsc::UnboundedReceiver<Bytes>,
        stdout_tx: mpsc::UnboundedSender<Bytes>,
        metadata: Arc<RwLock<SessionMetadata>>,
        event_bus: EventBus,
    ) -> Result<()> {
        info!("Starting I/O task for session {}", session_id);

        // Update state to active
        let session_metadata = {
            let mut meta = metadata.write();
            meta.state = SessionState::Active;
            meta.last_activity = Utc::now();
            meta.clone()
        };

        event_bus
            .publish(Event::SessionEstablished(session_metadata))
            .await;

        let (mut read_half, mut write_half) = stream.split();
        let mut buffer = vec![0u8; 4096];

        loop {
            tokio::select! {
                // Read from remote target
                read_result = read_half.read(&mut buffer) => {
                    match read_result {
                        Ok(0) => {
                            info!("Session {} closed by remote", session_id);
                            break;
                        }
                        Ok(n) => {
                            let data = Bytes::copy_from_slice(&buffer[..n]);
                            
                            // Update last activity
                            metadata.write().last_activity = Utc::now();
                            
                            // Send output to subscribers
                            if stdout_tx.send(data.clone()).is_err() {
                                warn!("Session {} output receiver dropped", session_id);
                            }
                            
                            // Publish event
                            let output = String::from_utf8_lossy(&data).to_string();
                            event_bus.publish(Event::CommandOutput {
                                session_id,
                                output,
                                is_stderr: false,
                            }).await;
                        }
                        Err(e) => {
                            error!("Session {} read error: {}", session_id, e);
                            break;
                        }
                    }
                }
                
                // Write to remote target
                Some(data) = stdin_rx.recv() => {
                    if let Err(e) = write_half.write_all(&data).await {
                        error!("Session {} write error: {}", session_id, e);
                        break;
                    }
                    metadata.write().last_activity = Utc::now();
                }
            }
        }

        // Update state to disconnected
        metadata.write().state = SessionState::Disconnected;

        event_bus
            .publish(Event::SessionDisconnected {
                session_id,
                reason: "Connection closed".to_string(),
            })
            .await;

        Ok(())
    }

    pub fn id(&self) -> SessionId {
        self.metadata.read().id
    }

    pub fn metadata(&self) -> SessionMetadata {
        self.metadata.read().clone()
    }

    pub fn update_metadata<F>(&self, f: F)
    where
        F: FnOnce(&mut SessionMetadata),
    {
        let mut meta = self.metadata.write();
        f(&mut meta);
    }

    pub async fn send_command(&self, command: &str) -> Result<()> {
        let mut cmd = command.to_string();
        if !cmd.ends_with('\n') {
            cmd.push('\n');
        }

        self.stdin_tx
            .send(Bytes::from(cmd.clone()))
            .map_err(|_| anyhow::anyhow!("Failed to send command: channel closed"))?;

        self.event_bus
            .publish(Event::CommandExecuted {
                session_id: self.id(),
                command: command.to_string(),
            })
            .await;

        Ok(())
    }

    pub fn take_output_receiver(&self) -> Option<mpsc::UnboundedReceiver<Bytes>> {
        self.stdout_rx.write().take()
    }

    pub async fn background(&self) {
        self.update_metadata(|meta| {
            meta.state = SessionState::Background;
        });

        self.event_bus
            .publish(Event::SessionBackgrounded {
                session_id: self.id(),
            })
            .await;
    }

    pub async fn foreground(&self) {
        self.update_metadata(|meta| {
            meta.state = SessionState::Active;
        });

        self.event_bus
            .publish(Event::SessionForegrounded {
                session_id: self.id(),
            })
            .await;
    }
}

/// Session manager handles all active sessions
pub struct SessionManager {
    sessions: Arc<dashmap::DashMap<SessionId, Arc<Session>>>,
    event_bus: EventBus,
}

impl SessionManager {
    pub fn new(event_bus: EventBus) -> Self {
        Self {
            sessions: Arc::new(dashmap::DashMap::new()),
            event_bus,
        }
    }

    pub fn add_session(
        &self,
        remote_addr: std::net::SocketAddr,
        transport: TransportType,
        shell_type: ShellType,
        stream: TcpStream,
    ) -> Arc<Session> {
        let session = Arc::new(Session::new(
            remote_addr,
            transport,
            shell_type,
            stream,
            self.event_bus.clone(),
        ));

        self.sessions.insert(session.id(), session.clone());
        session
    }

    pub fn get_session(&self, id: SessionId) -> Option<Arc<Session>> {
        self.sessions.get(&id).map(|s| s.clone())
    }

    pub fn list_sessions(&self) -> Vec<SessionMetadata> {
        self.sessions
            .iter()
            .map(|entry| entry.value().metadata())
            .collect()
    }

    pub fn active_session_count(&self) -> usize {
        self.sessions
            .iter()
            .filter(|entry| {
                matches!(
                    entry.value().metadata().state,
                    SessionState::Active | SessionState::Background
                )
            })
            .count()
    }

    pub fn remove_session(&self, id: SessionId) {
        self.sessions.remove(&id);
    }
}
