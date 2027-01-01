//! Client-visible initialize metadata and registry consistency.

use rmcp::service::ServiceExt;
use serde_json::{Value, json};

#[tokio::test]
async fn initialize_metadata_matches_registry_and_tool_guidance() {
    let mut state = gotify_mcp::testing::loopback_state();
    state.config.server_name = "custom-server-name".into();
    let server = gotify_mcp::mcp::rmcp_server(state);
    let registry: Value = serde_json::from_str(include_str!("../server.json")).unwrap();
    // In-process transport, no upstream call, no live authentication or network.
    let (client_io, server_io) = tokio::io::duplex(16 * 1024);
    let server_task = tokio::spawn(async move {
        let service = server.serve(server_io).await.unwrap();
        service.waiting().await.unwrap();
    });
    let service = ().serve(client_io).await.unwrap();
    let info = service.peer_info().expect("initialize peer metadata");
    let serialized = serde_json::to_value(info.as_ref()).unwrap();
    assert_eq!(
        serialized["serverInfo"]["name"],
        json!("custom-server-name")
    );
    assert_eq!(serialized["serverInfo"]["title"], registry["title"]);
    assert_eq!(
        serialized["serverInfo"]["description"],
        registry["description"]
    );
    assert_eq!(serialized["serverInfo"]["version"], registry["version"]);
    assert!(serialized["capabilities"]["tools"].is_object());
    let instructions = serialized["instructions"].as_str().unwrap();
    for marker in [
        "gotify_send",
        "gotify:read",
        "gotify:write",
        "confirm=true",
        "gotify_messages",
        "gotify_help",
    ] {
        assert!(
            instructions.contains(marker),
            "missing instruction marker {marker}"
        );
    }
    service.cancel().await.unwrap();
    server_task.await.unwrap();
}
