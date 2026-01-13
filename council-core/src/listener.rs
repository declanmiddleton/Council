use crate::events::{Event, EventBus};
use crate::session::SessionManager;
use crate::types::*;
use anyhow::Result;
use chrono::Utc;
use parking_lot::RwLock;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tracing::{debug, error, info};

/// Listener accepts incoming connections and creates sessions
pub struct Listener {
    metadata: Arc<RwLock<ListenerMetadata>>,
    shutdown_tx: Option<mpsc::Sender<()>>,
    event_bus: EventBus,
}

impl Listener {
    pub fn new(config: ListenerConfig, event_bus: EventBus) -> Self {
        let metadata = ListenerMetadata {
            config,
            state: ListenerState::Stopped,
            created_at: Utc::now(),
            started_at: None,
            connection_count: 0,
            error_message: None,
        };

        Self {
            metadata: Arc::new(RwLock::new(metadata)),
            shutdown_tx: None,
            event_bus,
        }
    }

    pub fn metadata(&self) -> ListenerMetadata {
        self.metadata.read().clone()
    }

    pub fn id(&self) -> ListenerId {
        self.metadata.read().config.id
    }

    pub async fn start(&mut self, session_manager: Arc<SessionManager>) -> Result<()> {
        let bind_addr = {
            let meta = self.metadata.read();
            format!("{}:{}", meta.config.bind_address, meta.config.bind_port)
        };

        info!("Starting listener on {}", bind_addr);

        // Update state to starting
        {
            let mut meta = self.metadata.write();
            meta.state = ListenerState::Starting;
            meta.started_at = Some(Utc::now());
            meta.error_message = None;
        }

        let tcp_listener = TcpListener::bind(&bind_addr).await?;
        let listener_id = self.id();

        // Update state to running
        {
            let mut meta = self.metadata.write();
            meta.state = ListenerState::Running;
        }

        self.event_bus
            .publish(Event::ListenerStarted {
                listener_id,
                address: bind_addr.clone(),
            })
            .await;

        let (shutdown_tx, mut shutdown_rx) = mpsc::channel::<()>(1);
        self.shutdown_tx = Some(shutdown_tx);

        let metadata_clone = self.metadata.clone();
        let event_bus_clone = self.event_bus.clone();
        let transport = self.metadata.read().config.transport;

        tokio::spawn(async move {
            loop {
                tokio::select! {
                    accept_result = tcp_listener.accept() => {
                        match accept_result {
                            Ok((stream, addr)) => {
                                info!("Accepted connection from {} on listener {}", addr, listener_id);
                                
                                // Increment connection count
                                metadata_clone.write().connection_count += 1;
                                
                                // Create new session
                                let session = session_manager.add_session(
                                    addr,
                                    transport,
                                    ShellType::Bash, // Default, will be detected
                                    stream,
                                );
                                
                                debug!("Created session {} for connection from {}", session.id(), addr);
                            }
                            Err(e) => {
                                error!("Error accepting connection on listener {}: {}", listener_id, e);
                                
                                metadata_clone.write().error_message = Some(e.to_string());
                                
                                event_bus_clone.publish(Event::ListenerError {
                                    listener_id,
                                    error: e.to_string(),
                                }).await;
                            }
                        }
                    }
                    
                    _ = shutdown_rx.recv() => {
                        info!("Listener {} shutting down", listener_id);
                        break;
                    }
                }
            }

            metadata_clone.write().state = ListenerState::Stopped;
            
            event_bus_clone
                .publish(Event::ListenerStopped {
                    listener_id,
                    reason: "Stopped by user".to_string(),
                })
                .await;
        });

        Ok(())
    }

    pub async fn stop(&mut self) -> Result<()> {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(()).await;
        }

        self.metadata.write().state = ListenerState::Stopped;

        Ok(())
    }
}

/// Listener manager handles all listeners
pub struct ListenerManager {
    listeners: Arc<dashmap::DashMap<ListenerId, Arc<RwLock<Listener>>>>,
    session_manager: Arc<SessionManager>,
    event_bus: EventBus,
}

impl ListenerManager {
    pub fn new(session_manager: Arc<SessionManager>, event_bus: EventBus) -> Self {
        Self {
            listeners: Arc::new(dashmap::DashMap::new()),
            session_manager,
            event_bus,
        }
    }

    pub async fn create_listener(&self, config: ListenerConfig) -> Result<ListenerId> {
        let listener_id = config.id;
        let listener = Arc::new(RwLock::new(Listener::new(config, self.event_bus.clone())));

        self.event_bus
            .publish(Event::ListenerCreated(listener.read().metadata()))
            .await;

        self.listeners.insert(listener_id, listener);

        Ok(listener_id)
    }

    pub async fn start_listener(&self, id: ListenerId) -> Result<()> {
        let listener = self
            .listeners
            .get(&id)
            .ok_or_else(|| anyhow::anyhow!("Listener not found"))?
            .clone();

        listener
            .write()
            .start(self.session_manager.clone())
            .await?;

        Ok(())
    }

    pub async fn stop_listener(&self, id: ListenerId) -> Result<()> {
        let listener = self
            .listeners
            .get(&id)
            .ok_or_else(|| anyhow::anyhow!("Listener not found"))?
            .clone();

        listener.write().stop().await?;

        Ok(())
    }

    pub fn get_listener(&self, id: ListenerId) -> Option<ListenerMetadata> {
        self.listeners.get(&id).map(|l| l.read().metadata())
    }

    pub fn list_listeners(&self) -> Vec<ListenerMetadata> {
        self.listeners
            .iter()
            .map(|entry| entry.value().read().metadata())
            .collect()
    }

    pub fn running_listener_count(&self) -> usize {
        self.listeners
            .iter()
            .filter(|entry| {
                matches!(
                    entry.value().read().metadata().state,
                    ListenerState::Running
                )
            })
            .count()
    }

    pub async fn remove_listener(&self, id: ListenerId) -> Result<()> {
        if let Some(listener) = self.listeners.get(&id) {
            listener.write().stop().await?;
        }
        self.listeners.remove(&id);
        Ok(())
    }
}
