use std::process::Stdio;

use rmcp::{
    model::CallToolRequestParams,
    service::ServiceExt,
    transport::{ConfigureCommandExt, TokioChildProcess},
};
use serde_json::json;
use tempfile::TempDir;
use tokio::{io::AsyncReadExt, process::Command};

async fn stdio_client(
    _db_path: &std::path::Path,
) -> anyhow::Result<(
    rmcp::service::RunningService<rmcp::RoleClient, ()>,
    Option<tokio::process::ChildStderr>,
)> {
    let binary = env!("CARGO_BIN_EXE_rgotify");
    let (transport, stderr) = TokioChildProcess::builder(Command::new(binary).configure(|cmd| {
        cmd.arg("mcp")
            .env("GOTIFY_URL", "http://localhost:1")
            .env("GOTIFY_CLIENT_TOKEN", "test-client")
            .env("GOTIFY_APP_TOKEN", "test-app")
            .env("GOTIFY_MCP_NO_AUTH", "true")
            .env("RUST_LOG", "warn")
            .env_remove("GOTIFY_MCP_TOKEN");
    }))
    .stderr(Stdio::piped())
    .spawn()?;
    let service = ().serve(transport).await?;
    Ok((service, stderr))
}

fn text_content_json(result: &rmcp::model::CallToolResult) -> serde_json::Value {
    let value = serde_json::to_value(result).expect("tool result should serialize");
    let text = value["content"][0]["text"]
        .as_str()
        .expect("tool result should contain text content");
    serde_json::from_str(text).expect("tool text content should be JSON")
}

#[tokio::test]
async fn stdio_child_process_lists_tools_and_calls_queries() {
    let temp = TempDir::new().unwrap();
    let db_path = temp.path().join("stdio-mcp.db");
    let (service, stderr) = stdio_client(&db_path).await.unwrap();

    let tools = service.list_tools(Default::default()).await.unwrap();
    let names: Vec<&str> = tools.tools.iter().map(|tool| tool.name.as_ref()).collect();
    assert_eq!(names.len(), 27);
    assert!(names.contains(&"gotify"));
    assert!(names.contains(&"gotify_plugins"));
    let definitions = serde_json::to_value(&tools.tools).unwrap();
    let actions = definitions[0]["inputSchema"]["properties"]["action"]["enum"]
        .as_array()
        .unwrap();
    assert_eq!(actions.len(), 26);
    for action in actions {
        let expected = format!("gotify_{}", action.as_str().unwrap());
        let schema = &definitions
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == expected)
            .unwrap()["inputSchema"];
        assert_eq!(schema["additionalProperties"], false);
        let properties = schema["properties"].as_object().unwrap();
        assert!(!properties.contains_key("action"));
        for required in schema["required"].as_array().unwrap() {
            assert!(properties.contains_key(required.as_str().unwrap()));
        }
        if expected == "gotify_send" {
            assert_eq!(schema["required"], json!(["message"]));
            assert_eq!(properties["priority"]["type"], "integer");
            assert_eq!(properties.len(), 4);
        }
    }
    let direct = service
        .call_tool(CallToolRequestParams::new("gotify_help"))
        .await
        .unwrap();
    assert!(text_content_json(&direct)["help"].is_string());

    let status = service
        .call_tool(
            CallToolRequestParams::new("gotify")
                .with_arguments(json!({"action": "status"}).as_object().unwrap().clone()),
        )
        .await
        .unwrap();
    let status = text_content_json(&status);
    assert!(status["status"].is_string());

    let help = service
        .call_tool(
            CallToolRequestParams::new("gotify")
                .with_arguments(json!({"action": "help"}).as_object().unwrap().clone()),
        )
        .await
        .unwrap();
    let help = text_content_json(&help);
    assert!(help["help"].as_str().unwrap_or("").contains("gotify"));

    service.cancel().await.unwrap();

    if let Some(mut stderr) = stderr {
        let mut logs = String::new();
        match tokio::time::timeout(
            std::time::Duration::from_secs(1),
            stderr.read_to_string(&mut logs),
        )
        .await
        {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => panic!("failed to read stdio child stderr: {error}"),
            Err(_) => panic!("stdio child stderr did not close after cancellation"),
        }
        assert!(
            !logs.contains("gotify listener") && !logs.contains("MCP server listening"),
            "stdio mode must not start network services; stderr was: {logs}"
        );
    }
}
