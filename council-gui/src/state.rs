use council_core::*;
use council_engine::CouncilEngine;
use std::collections::VecDeque;
use std::sync::Arc;
use tokio::runtime::Runtime;

pub struct AppState {
    pub engine: Arc<CouncilEngine>,
    pub rt: Arc<Runtime>,
    
    // Cached data
    pub stats: Option<EngineStats>,
    pub listeners: Vec<ListenerMetadata>,
    pub sessions: Vec<SessionMetadata>,
    pub events: VecDeque<EventEnvelope>,
    
    // UI state
    pub selected_session: Option<SessionId>,
    pub session_command_input: String,
    pub session_output: Vec<String>,
    
    // Listener creation
    pub listener_name: String,
    pub listener_address: String,
    pub listener_port: String,
    pub show_create_listener: bool,
    
    // Payload generation
    pub payload_os: String,
    pub payload_lhost: String,
    pub payload_lport: String,
}

impl AppState {
    pub fn new(engine: Arc<CouncilEngine>, rt: Arc<Runtime>) -> Self {
        Self {
            engine,
            rt,
            stats: None,
            listeners: Vec::new(),
            sessions: Vec::new(),
            events: VecDeque::with_capacity(1000),
            selected_session: None,
            session_command_input: String::new(),
            session_output: Vec::new(),
            listener_name: String::from("listener-1"),
            listener_address: String::from("0.0.0.0"),
            listener_port: String::from("4444"),
            show_create_listener: false,
            payload_os: String::from("Linux"),
            payload_lhost: String::from("10.10.10.10"),
            payload_lport: String::from("4444"),
        }
    }
    
    pub fn poll_events(&mut self) {
        // This would poll from engine event channel
        // For now, refresh data periodically
        self.refresh_data();
    }
    
    pub fn refresh_data(&mut self) {
        let engine = self.engine.clone();
        
        // Get stats
        self.stats = Some(engine.stats());
        
        // Get listeners
        self.listeners = engine.list_listeners();
        
        // Get sessions
        self.sessions = engine.list_sessions();
    }
    
    pub fn add_event(&mut self, event: EventEnvelope) {
        self.events.push_front(event);
        if self.events.len() > 1000 {
            self.events.pop_back();
        }
    }
}
