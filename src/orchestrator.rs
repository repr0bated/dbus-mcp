use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Command;
use std::sync::Arc;
use tokio::sync::RwLock;
use zbus::{dbus_interface, ConnectionBuilder, SignalContext};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AgentInfo {
    agent_id: String,
    agent_type: String,
    status: String,
    pid: Option<u32>,
}

struct OrchestratorState {
    agents: HashMap<String, AgentInfo>,
}

struct Orchestrator {
    state: Arc<RwLock<OrchestratorState>>,
}

#[dbus_interface(name = "org.wayfire.Orchestrator")]
impl Orchestrator {
    /// Spawn a new agent of the given type
    async fn spawn_agent(&mut self, agent_type: String) -> zbus::fdo::Result<String> {
        let agent_id = format!("{}-{}", agent_type, uuid::Uuid::new_v4().to_string()[..8].to_string());

        println!("Spawning agent: {} (type: {})", agent_id, agent_type);

        // Spawn agent process based on type
        let child = match agent_type.as_str() {
            "dotfile" => {
                Command::new("wayfire-agent-dotfile")
                    .arg(&agent_id)
                    .spawn()
            }
            "config" => {
                Command::new("wayfire-agent-config")
                    .arg(&agent_id)
                    .spawn()
            }
            "windowmgr" => {
                Command::new("wayfire-agent-windowmgr")
                    .arg(&agent_id)
                    .spawn()
            }
            "sysinfo" => {
                Command::new("wayfire-agent-sysinfo")
                    .arg(&agent_id)
                    .spawn()
            }
            _ => {
                return Err(zbus::fdo::Error::InvalidArgs(
                    format!("Unknown agent type: {}", agent_type)
                ));
            }
        };

        match child {
            Ok(child) => {
                let agent_info = AgentInfo {
                    agent_id: agent_id.clone(),
                    agent_type: agent_type.clone(),
                    status: "spawning".to_string(),
                    pid: Some(child.id()),
                };

                let mut state = self.state.write().await;
                state.agents.insert(agent_id.clone(), agent_info);

                Ok(agent_id)
            }
            Err(e) => {
                Err(zbus::fdo::Error::Failed(
                    format!("Failed to spawn agent: {}", e)
                ))
            }
        }
    }

    /// Send a task to an agent
    async fn send_task(&self, agent_id: String, task_json: String) -> zbus::fdo::Result<String> {
        let state = self.state.read().await;

        if !state.agents.contains_key(&agent_id) {
            return Err(zbus::fdo::Error::Failed(
                format!("Agent not found: {}", agent_id)
            ));
        }

        // TODO: Send task to agent via D-Bus
        // For now, return mock response
        Ok(format!("Task sent to agent {}", agent_id))
    }

    /// Get agent status
    async fn get_agent_status(&self, agent_id: String) -> zbus::fdo::Result<String> {
        let state = self.state.read().await;

        match state.agents.get(&agent_id) {
            Some(agent) => Ok(agent.status.clone()),
            None => Err(zbus::fdo::Error::Failed(
                format!("Agent not found: {}", agent_id)
            )),
        }
    }

    /// List all active agents
    async fn list_agents(&self) -> zbus::fdo::Result<Vec<String>> {
        let state = self.state.read().await;
        Ok(state.agents.keys().cloned().collect())
    }

    /// Broadcast signal when task completes
    #[dbus_interface(signal)]
    async fn task_completed(signal_ctx: &SignalContext<'_>, agent_id: String, result: String) -> zbus::Result<()>;
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting Wayfire D-Bus Orchestrator...");

    let state = Arc::new(RwLock::new(OrchestratorState {
        agents: HashMap::new(),
    }));

    let orchestrator = Orchestrator {
        state: state.clone(),
    };

    let _conn = ConnectionBuilder::session()?
        .name("org.wayfire.Orchestrator")?
        .serve_at("/org/wayfire/Orchestrator", orchestrator)?
        .build()
        .await?;

    println!("Orchestrator ready on D-Bus: org.wayfire.Orchestrator");
    println!("Listening for agent spawn requests...");

    // Keep running
    std::future::pending::<()>().await;

    Ok(())
}
