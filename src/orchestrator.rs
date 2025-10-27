use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Command;
use std::sync::Arc;
use tokio::sync::RwLock;
use zbus::{dbus_interface, Connection, ConnectionBuilder, SignalContext};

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

impl Orchestrator {
    /// Find agent binary in common locations
    fn find_agent_binary(agent_type: &str) -> String {
        let binary_name = format!("dbus-agent-{}", agent_type);

        // Try common locations in order
        let locations = vec![
            format!("./target/debug/{}", binary_name),              // Debug build (dev)
            format!("./target/release/{}", binary_name),            // Release build
            format!("/usr/local/bin/{}", binary_name),              // System install
            format!("/usr/bin/{}", binary_name),                    // System install
        ];

        for location in locations {
            if std::path::Path::new(&location).exists() {
                return location;
            }
        }

        // Last resort: try just the name and hope it's in PATH
        binary_name
    }
}

#[dbus_interface(name = "org.dbusmcp.Orchestrator")]
impl Orchestrator {
    /// Spawn a new agent of the given type
    async fn spawn_agent(&mut self, agent_type: String) -> zbus::fdo::Result<String> {
        let agent_id = format!("{}-{}", agent_type, uuid::Uuid::new_v4().to_string()[..8].to_string());

        println!("Spawning agent: {} (type: {})", agent_id, agent_type);

        // Spawn agent process based on type
        let valid_types = ["executor", "systemd", "file", "monitor", "network"];
        if !valid_types.contains(&agent_type.as_str()) {
            return Err(zbus::fdo::Error::InvalidArgs(
                format!("Unknown agent type: {}", agent_type)
            ));
        }

        // Find the agent binary
        let binary_path = Self::find_agent_binary(&agent_type);
        println!("Using agent binary: {}", binary_path);

        let child = Command::new(&binary_path)
            .arg(&agent_id)
            .spawn();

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
        let agent_info = {
            let state = self.state.read().await;

            match state.agents.get(&agent_id) {
                Some(info) => info.clone(),
                None => {
                    return Err(zbus::fdo::Error::Failed(
                        format!("Agent not found: {}", agent_id)
                    ));
                }
            }
        };

        // Convert agent_id to D-Bus format (replace dashes with underscores)
        let dbus_id = agent_id.replace('-', "_");

        // Build D-Bus service name and path based on agent type
        let (service_name, object_path, interface_name) = match agent_info.agent_type.as_str() {
            "executor" => (
                format!("org.dbusmcp.Agent.Executor.{}", dbus_id),
                format!("/org/dbusmcp/Agent/Executor/{}", dbus_id),
                "org.dbusmcp.Agent.Executor"
            ),
            "systemd" => (
                format!("org.dbusmcp.Agent.Systemd.{}", dbus_id),
                format!("/org/dbusmcp/Agent/Systemd/{}", dbus_id),
                "org.dbusmcp.Agent.Systemd"
            ),
            "file" => (
                format!("org.dbusmcp.Agent.File.{}", dbus_id),
                format!("/org/dbusmcp/Agent/File/{}", dbus_id),
                "org.dbusmcp.Agent.File"
            ),
            "monitor" => (
                format!("org.dbusmcp.Agent.Monitor.{}", dbus_id),
                format!("/org/dbusmcp/Agent/Monitor/{}", dbus_id),
                "org.dbusmcp.Agent.Monitor"
            ),
            "network" => (
                format!("org.dbusmcp.Agent.Network.{}", dbus_id),
                format!("/org/dbusmcp/Agent/Network/{}", dbus_id),
                "org.dbusmcp.Agent.Network"
            ),
            _ => {
                return Err(zbus::fdo::Error::Failed(
                    format!("Unknown agent type: {}", agent_info.agent_type)
                ));
            }
        };

        // Connect to the agent via D-Bus and call Execute method
        let connection = Connection::session().await
            .map_err(|e| zbus::fdo::Error::Failed(format!("D-Bus connection failed: {}", e)))?;

        // Wait briefly for agent to register on D-Bus (it was just spawned)
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;

        // Call the agent's Execute method directly
        let proxy = zbus::Proxy::new(
            &connection,
            service_name.as_str(),
            object_path.as_str(),
            interface_name,
        ).await
            .map_err(|e| zbus::fdo::Error::Failed(format!("Failed to create proxy to agent: {}", e)))?;

        // Call the Execute method
        let result: String = proxy.call("Execute", &(task_json,)).await
            .map_err(|e| zbus::fdo::Error::Failed(format!("Agent execution failed: {}", e)))?;

        // Update agent status
        {
            let mut state = self.state.write().await;
            if let Some(agent) = state.agents.get_mut(&agent_id) {
                agent.status = "completed".to_string();
            }
        }

        Ok(result)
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
        .name("org.dbusmcp.Orchestrator")?
        .serve_at("/org/dbusmcp/Orchestrator", orchestrator)?
        .build()
        .await?;

    println!("Orchestrator ready on D-Bus: org.dbusmcp.Orchestrator");
    println!("Listening for agent spawn requests...");

    // Keep running
    std::future::pending::<()>().await;

    Ok(())
}
