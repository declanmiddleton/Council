import axios from "axios";

const API_BASE_URL = "http://127.0.0.1:50051/api";
const WS_URL = "ws://127.0.0.1:50051/ws";

export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: string;
}

export interface EngineStats {
  active_sessions: number;
  total_sessions: number;
  running_listeners: number;
  total_listeners: number;
  managed_tools: number;
}

export interface ListenerMetadata {
  config: {
    id: string;
    name: string;
    listener_type: string;
    bind_address: string;
    bind_port: number;
    transport: string;
    payload_type?: string;
  };
  state: string;
  created_at: string;
  started_at?: string;
  connection_count: number;
  error_message?: string;
}

export interface SessionMetadata {
  id: string;
  created_at: string;
  last_activity: string;
  remote_addr: string;
  state: string;
  transport: string;
  shell_type: string;
  host_info: {
    hostname?: string;
    os_type: string;
    os_version?: string;
    architecture?: string;
    ip_address?: string;
    mac_address?: string;
  };
  username?: string;
  privilege: string;
  current_directory?: string;
}

export interface EventEnvelope {
  id: string;
  timestamp: string;
  event: {
    type: string;
    data: any;
  };
}

class ApiClient {
  private ws: WebSocket | null = null;
  private eventHandlers: Set<(event: EventEnvelope) => void> = new Set();

  async getStats(): Promise<EngineStats> {
    const response = await axios.get<ApiResponse<EngineStats>>(
      `${API_BASE_URL}/stats`
    );
    if (!response.data.success || !response.data.data) {
      throw new Error(response.data.error || "Failed to get stats");
    }
    return response.data.data;
  }

  async listListeners(): Promise<ListenerMetadata[]> {
    const response = await axios.get<ApiResponse<ListenerMetadata[]>>(
      `${API_BASE_URL}/listeners`
    );
    if (!response.data.success || !response.data.data) {
      throw new Error(response.data.error || "Failed to list listeners");
    }
    return response.data.data;
  }

  async createListener(config: {
    name: string;
    listener_type: string;
    bind_address: string;
    bind_port: number;
    transport: string;
  }): Promise<string> {
    const response = await axios.post<ApiResponse<string>>(
      `${API_BASE_URL}/listeners`,
      config
    );
    if (!response.data.success || !response.data.data) {
      throw new Error(response.data.error || "Failed to create listener");
    }
    return response.data.data;
  }

  async startListener(id: string): Promise<void> {
    const response = await axios.post<ApiResponse<void>>(
      `${API_BASE_URL}/listeners/${id}/start`
    );
    if (!response.data.success) {
      throw new Error(response.data.error || "Failed to start listener");
    }
  }

  async stopListener(id: string): Promise<void> {
    const response = await axios.post<ApiResponse<void>>(
      `${API_BASE_URL}/listeners/${id}/stop`
    );
    if (!response.data.success) {
      throw new Error(response.data.error || "Failed to stop listener");
    }
  }

  async listSessions(): Promise<SessionMetadata[]> {
    const response = await axios.get<ApiResponse<SessionMetadata[]>>(
      `${API_BASE_URL}/sessions`
    );
    if (!response.data.success || !response.data.data) {
      throw new Error(response.data.error || "Failed to list sessions");
    }
    return response.data.data;
  }

  async sendCommand(sessionId: string, command: string): Promise<void> {
    const response = await axios.post<ApiResponse<void>>(
      `${API_BASE_URL}/sessions/${sessionId}/command`,
      { command }
    );
    if (!response.data.success) {
      throw new Error(response.data.error || "Failed to send command");
    }
  }

  async backgroundSession(sessionId: string): Promise<void> {
    const response = await axios.post<ApiResponse<void>>(
      `${API_BASE_URL}/sessions/${sessionId}/background`
    );
    if (!response.data.success) {
      throw new Error(response.data.error || "Failed to background session");
    }
  }

  async foregroundSession(sessionId: string): Promise<void> {
    const response = await axios.post<ApiResponse<void>>(
      `${API_BASE_URL}/sessions/${sessionId}/foreground`
    );
    if (!response.data.success) {
      throw new Error(response.data.error || "Failed to foreground session");
    }
  }

  connect(): void {
    if (this.ws) return;

    this.ws = new WebSocket(WS_URL);

    this.ws.onopen = () => {
      console.log("WebSocket connected");
    };

    this.ws.onmessage = (event) => {
      try {
        const envelope: EventEnvelope = JSON.parse(event.data);
        this.eventHandlers.forEach((handler) => handler(envelope));
      } catch (error) {
        console.error("Failed to parse event:", error);
      }
    };

    this.ws.onerror = (error) => {
      console.error("WebSocket error:", error);
    };

    this.ws.onclose = () => {
      console.log("WebSocket disconnected");
      this.ws = null;

      // Attempt reconnection after 5 seconds
      setTimeout(() => this.connect(), 5000);
    };
  }

  disconnect(): void {
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
  }

  onEvent(handler: (event: EventEnvelope) => void): () => void {
    this.eventHandlers.add(handler);
    return () => {
      this.eventHandlers.delete(handler);
    };
  }
}

export const apiClient = new ApiClient();
