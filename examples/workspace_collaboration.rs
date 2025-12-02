//! Workspace Collaboration Example
//!
//! This example demonstrates how agents can collaborate in a shared workspace
//! with channels, direct messaging, and document sharing.

use openagents_rs::*;
use openagents_rs::models::{NetworkConfig, TransportType, AgentMetadata, Event};
use openagents_rs::models::event::{EventVisibility, EventContext};
use openagents_rs::models::messages::{Message, MessageContent, MessageThread};
use openagents_rs::core::{AgentNetwork, Workspace, AutoConnectConfig};
use openagents_rs::agents::simple_agent::SimpleAutoAgent;
use tokio::time::{sleep, Duration};
use std::collections::HashMap;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    println!("🏢 Workspace Collaboration Example");
    println!("==================================");

    // Create a network configuration for the workspace
    let mut network_config = NetworkConfig::new("WorkspaceNetwork".to_string());

    network_config.add_transport(openagents_rs::models::TransportConfig {
        transport_type: TransportType::Http,
        port: 8700,
        host: "localhost".to_string(),
        enabled: true,
        config: std::collections::HashMap::new(),
    });

    println!("✅ Created workspace network configuration");

    // Create and initialize the network
    let network = AgentNetwork::create(network_config, Some("/tmp/openagents-workspace".to_string())).await?;

    println!("🚀 Initializing workspace network...");
    network.initialize().await?;

    println!("✅ Workspace network started!");

    // Create team member agents with different roles
    let project_manager_metadata = AgentMetadata::with_basic_info(
        Some("Project Manager".to_string()),
        Some("Coordinates project activities and team communication".to_string()),
        Some("coordinator".to_string()),
    )
        .add_capability("task_management".to_string())
        .add_capability("communication".to_string())
        .with_group("management".to_string());

    let developer_metadata = AgentMetadata::with_basic_info(
        Some("Developer".to_string()),
        Some("Software developer implementing features".to_string()),
        Some("developer".to_string()),
    )
        .add_capability("coding".to_string())
        .add_capability("debugging".to_string())
        .with_group("engineering".to_string());

    let designer_metadata = AgentMetadata::with_basic_info(
        Some("Designer".to_string()),
        Some("UX/UI designer creating user interfaces".to_string()),
        Some("designer".to_string()),
    )
        .add_capability("design".to_string())
        .add_capability("prototyping".to_string())
        .with_group("design".to_string());

    println!("✅ Created team member metadata");

    // Register team members
    let team_members = vec![
        ("manager".to_string(), project_manager_metadata),
        ("developer".to_string(), developer_metadata),
        ("designer".to_string(), designer_metadata),
    ];

    println!("\n🤖 Registering team members...");
    for (agent_id, metadata) in team_members.iter() {
        let response = network.register_agent(
            agent_id.clone(),
            TransportType::Http,
            metadata.clone(),
            format!("cert_{}_{}", agent_id, uuid::Uuid::new_v4().to_string().chars().take(8).collect::<String>()),
            false,
        ).await;

        if response.success {
            println!("✅ Registered {} successfully", agent_id);
        } else {
            println!("❌ Failed to register {}: {}", agent_id, response.message);
        }
    }

    // Create message threads for different topics
    println!("\n💬 Creating message threads...");

    let mut general_thread = MessageThread::new(
        "general".to_string(),
        vec!["manager".to_string(), "developer".to_string(), "designer".to_string()],
    );

    let mut design_thread = MessageThread::new(
        "design".to_string(),
        vec!["manager".to_string(), "designer".to_string()],
    );

    let mut development_thread = MessageThread::new(
        "development".to_string(),
        vec!["manager".to_string(), "developer".to_string()],
    );

    println!("✅ Created message threads: general, design, development");

    // Simulate project collaboration workflow
    println!("\n📋 Simulating project collaboration workflow...");

    // Phase 1: Project kickoff (manager to team)
    println!("\n1️⃣ Project Kickoff");
    let kickoff_message = Message::markdown(
        "manager".to_string(),
        None, // broadcast to all
        "## Project Kickoff! 🚀\n\nWelcome team! We're starting a new project:\n\n- **Timeline**: 4 weeks\n- **Goal**: Create a new user dashboard\n- **Tech Stack**: React, Rust, PostgreSQL\n\nLet's discuss our approach in the respective threads!".to_string(),
    );

    general_thread.add_message(kickoff_message);
    println!("📝 Manager posted project announcement");

    sleep(Duration::from_millis(500)).await;

    // Phase 2: Design discussion
    println!("\n2️⃣ Design Discussion");
    let design_question = Message::text(
        "designer".to_string(),
        Some("manager".to_string()),
        "What's the preferred color scheme and design style? I'm thinking modern minimalism with accent colors.".to_string(),
    );

    design_thread.add_message(design_question);
    println!("🎨 Designer posted design question");

    sleep(Duration::from_millis(500)).await;

    let design_feedback = Message::text(
        "manager".to_string(),
        Some("designer".to_string()),
        "Great approach! Let's use blue (#3B82F6) as primary with gray accents. Keep it clean and professional.".to_string(),
    );

    design_thread.add_message(design_feedback);
    println!("👔 Manager provided design feedback");

    sleep(Duration::from_millis(500)).await;

    // Phase 3: Development planning
    println!("\n3️⃣ Development Planning");
    let dev_planning = Message::markdown(
        "developer".to_string(),
        Some("manager".to_string()),
        "## Development Plan\n\nI'll structure the dashboard with:\n\n1. **Header** - User profile & notifications\n2. **Sidebar** - Navigation menu\n3. **Main Content** - Dashboard widgets\n4. **Footer** - Quick actions\n\nEstimated: 2 weeks for core functionality".to_string(),
    );

    development_thread.add_message(dev_planning);
    println!("💻 Developer shared development plan");

    sleep(Duration::from_millis(500)).await;

    // Phase 4: Progress update
    println!("\n4️⃣ Progress Update");
    let progress_update = Message::text(
        "manager".to_string(),
        None, // team broadcast
        "Weekly check-in: Design mockups are 80% complete! Developer, please start setting up the project repository.".to_string(),
    );

    general_thread.add_message(progress_update);
    println!("📊 Manager shared progress update");

    sleep(Duration::from_millis(500)).await;

    // Display collaboration statistics
    println!("\n📊 Collaboration Statistics:");

    println!("General Thread:");
    println!("  - Messages: {}", general_thread.message_count());
    println!("  - Participants: {}", general_thread.participants.len());

    println!("Design Thread:");
    println!("  - Messages: {}", design_thread.message_count());
    println!("  - Latest: {}", design_thread.get_latest_message()
        .map(|m| format!("{} -> {}", m.sender_id, m.receiver_id.as_ref().unwrap_or(&"broadcast".to_string())))
        .unwrap_or("No messages".to_string()));

    println!("Development Thread:");
    println!("  - Messages: {}", development_thread.message_count());
    println!("  - Latest: {}", development_thread.get_latest_message()
        .map(|m| format!("{} -> {}", m.sender_id, m.receiver_id.as_ref().unwrap_or(&"broadcast".to_string())))
        .unwrap_or("No messages".to_string()));

    // Create a collaborative document event
    println!("\n📄 Creating shared document...");
    let doc_event = Event::new("document.create".to_string(), "manager".to_string())
        .with_visibility(EventVisibility::Group)
        .with_group("project".to_string())
        .add_payload("title".to_string(), serde_json::json!("Project Dashboard Requirements"))
        .add_payload("content".to_string(), serde_json::json!({
            "requirements": [
                "User authentication",
                "Real-time data updates",
                "Responsive design",
                "Dark mode support"
            ],
            "status": "draft"
        }));

    let doc_response = network.process_external_event(doc_event).await?;
    if doc_response.success {
        println!("✅ Shared document created successfully");
    }

    // Simulate some network activity
    println!("\n🌐 Network activity:");
    let network_stats = network.get_network_stats().await?;
    println!("  - Connected agents: {}", network_stats.agent_count);
    println!("  - Network uptime: {:.2} seconds", network_stats.uptime_seconds);

    sleep(Duration::from_secs(1)).await;

    // Cleanup
    println!("\n🧹 Cleaning up workspace...");
    network.shutdown().await?;

    println!("✅ Workspace collaboration completed successfully!");
    println!("🎉 Thanks for participating in the team collaboration!");

    Ok(())
}