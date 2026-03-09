// Copyright 2024-2025 Golem Cloud
//
// Licensed under the Golem Source License v1.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://license.golem.cloud/LICENSE
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! End-to-end integration tests for the MCP Server.
//!
//! These tests verify the MCP server by using in-process duplex channels
//! with AsyncRwTransport, connecting a real MCP client to the server handler.

#![cfg(feature = "mcp")]

use golem_cli::mcp::handler::GolemMcpServer;
use rmcp::model::*;
use rmcp::service::{RoleClient, RoleServer, RunningService};
use rmcp::transport::async_rw::AsyncRwTransport;
use std::time::Duration;
use tokio::time::timeout;

/// Create an MCP client + server pair connected via in-process duplex channels.
/// The client can be used to send MCP requests and receive responses.
async fn setup() -> (
    RunningService<RoleClient, ()>,
    RunningService<RoleServer, GolemMcpServer>,
) {
    let (client_stream, server_stream) = tokio::io::duplex(65536);
    let (server_read, server_write) = tokio::io::split(server_stream);
    let (client_read, client_write) = tokio::io::split(client_stream);

    // Start the server
    let server = GolemMcpServer::new();
    let server_transport =
        AsyncRwTransport::<RoleServer, _, _>::new_server(server_read, server_write);
    let server_handle = rmcp::serve_server(server, server_transport)
        .await
        .expect("Server should start");

    // Start the client (connects and initializes automatically)
    let client_transport =
        AsyncRwTransport::<RoleClient, _, _>::new_client(client_read, client_write);
    let client_handle = rmcp::service::serve_client((), client_transport)
        .await
        .expect("Client should connect and initialize");

    (client_handle, server_handle)
}

async fn teardown(
    client: RunningService<RoleClient, ()>,
    server: RunningService<RoleServer, GolemMcpServer>,
) {
    client.cancel().await.ok();
    server.cancel().await.ok();
}

#[tokio::test]
async fn test_mcp_server_initialize() {
    let (client, server) = setup().await;

    // The client should have received server info during initialization
    let peer_info = client.peer_info().expect("Should have peer info");
    assert_eq!(peer_info.server_info.name.as_ref(), "golem-cli");
    assert!(
        peer_info.capabilities.tools.is_some(),
        "Server should declare tools capability"
    );
    assert!(
        peer_info.capabilities.resources.is_some(),
        "Server should declare resources capability"
    );

    teardown(client, server).await;
}

#[tokio::test]
async fn test_mcp_list_all_tools() {
    let (client, server) = setup().await;

    let tools = timeout(Duration::from_secs(5), client.list_all_tools())
        .await
        .expect("Should not timeout")
        .expect("Should list tools");

    // Should have multiple tools
    assert!(tools.len() >= 20, "Expected ≥20 tools, got {}", tools.len());

    // Verify key tools are present
    let names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
    assert!(names.contains(&"golem_cli"), "Missing generic golem_cli tool");
    assert!(names.contains(&"golem_app_build"), "Missing golem_app_build");
    assert!(names.contains(&"golem_app_deploy"), "Missing golem_app_deploy");
    assert!(
        names.contains(&"golem_component_list"),
        "Missing golem_component_list"
    );
    assert!(
        names.contains(&"golem_worker_invoke"),
        "Missing golem_worker_invoke"
    );
    assert!(
        names.contains(&"golem_worker_list"),
        "Missing golem_worker_list"
    );
    assert!(
        names.contains(&"golem_api_deploy"),
        "Missing golem_api_deploy"
    );
    assert!(
        names.contains(&"golem_profile_list"),
        "Missing golem_profile_list"
    );

    teardown(client, server).await;
}

#[tokio::test]
async fn test_mcp_tool_schemas_are_valid() {
    let (client, server) = setup().await;

    let tools = timeout(Duration::from_secs(5), client.list_all_tools())
        .await
        .expect("Should not timeout")
        .expect("Should list tools");

    for tool in &tools {
        // Every tool should have a description
        assert!(
            tool.description.is_some(),
            "Tool {} should have description",
            tool.name
        );

        // Every tool's input schema should be type "object"
        assert_eq!(
            tool.input_schema.get("type").and_then(|v| v.as_str()),
            Some("object"),
            "Tool {} schema should be type 'object'",
            tool.name
        );
    }

    teardown(client, server).await;
}

#[tokio::test]
async fn test_mcp_list_resources() {
    let (client, server) = setup().await;

    let resources = timeout(Duration::from_secs(5), client.list_all_resources())
        .await
        .expect("Should not timeout")
        .expect("Should list resources");

    // Resources depend on working directory; just verify the call succeeds
    for resource in &resources {
        assert!(
            !resource.raw.name.is_empty(),
            "Resource should have a name"
        );
        assert!(!resource.raw.uri.is_empty(), "Resource should have a URI");
        assert!(
            resource.raw.uri.starts_with("file://"),
            "Resource URI should use file:// scheme"
        );
    }

    teardown(client, server).await;
}

#[tokio::test]
async fn test_mcp_call_unknown_tool() {
    let (client, server) = setup().await;

    let result = timeout(
        Duration::from_secs(5),
        client.call_tool(CallToolRequestParams::new("nonexistent_tool")),
    )
    .await
    .expect("Should not timeout")
    .expect("Should return error result");

    assert_eq!(
        result.is_error,
        Some(true),
        "Unknown tool should return error"
    );
    assert!(
        !result.content.is_empty(),
        "Error should have content message"
    );

    teardown(client, server).await;
}

#[tokio::test]
async fn test_mcp_call_tool_profile_list() {
    let (client, server) = setup().await;

    // Profile list reads local config and should work without a remote server.
    let result = timeout(
        Duration::from_secs(15),
        client.call_tool(CallToolRequestParams::new("golem_profile_list")),
    )
    .await
    .expect("Should not timeout")
    .expect("Should return result");

    // Should return some content (profiles or an error about no profiles)
    assert!(
        !result.content.is_empty(),
        "Profile list should return content"
    );

    teardown(client, server).await;
}

/// Unit tests for the argument building logic (no server required).
#[cfg(test)]
mod arg_building_tests {
    use golem_cli::mcp::tools;
    use serde_json::{Map, Value};

    #[test]
    fn test_generic_cli_args() {
        let args = serde_json::from_str::<Map<String, Value>>(
            r#"{"args": ["app", "build", "--force-build"]}"#,
        )
        .unwrap();
        let result = tools::build_cli_args("golem_cli", Some(&args)).unwrap();
        assert_eq!(
            result,
            vec!["--format", "json", "app", "build", "--force-build"]
        );
    }

    #[test]
    fn test_worker_invoke_args() {
        let args = serde_json::from_str::<Map<String, Value>>(
            r#"{"worker_name": "w1", "function_name": "golem:it/api.run", "arguments": ["\"hello\""]}"#,
        )
        .unwrap();
        let result = tools::build_cli_args("golem_worker_invoke", Some(&args)).unwrap();
        assert_eq!(
            result,
            vec!["--format", "json", "worker", "invoke", "w1", "golem:it/api.run", "\"hello\""]
        );
    }

    #[test]
    fn test_app_deploy_with_bool_flags() {
        let args = serde_json::from_str::<Map<String, Value>>(
            r#"{"force_build": true, "redeploy_all": true}"#,
        )
        .unwrap();
        let result = tools::build_cli_args("golem_app_deploy", Some(&args)).unwrap();
        assert_eq!(
            result,
            vec!["--format", "json", "app", "deploy", "--force-build", "--redeploy-all"]
        );
    }

    #[test]
    fn test_component_list_no_args() {
        let result = tools::build_cli_args("golem_component_list", None).unwrap();
        assert_eq!(result, vec!["--format", "json", "component", "list"]);
    }

    #[test]
    fn test_worker_new_with_env() {
        let args = serde_json::from_str::<Map<String, Value>>(
            r#"{"worker_name": "my-worker", "env": {"FOO": "bar"}}"#,
        )
        .unwrap();
        let result = tools::build_cli_args("golem_worker_new", Some(&args)).unwrap();
        assert!(result.contains(&"worker".to_string()));
        assert!(result.contains(&"new".to_string()));
        assert!(result.contains(&"my-worker".to_string()));
        assert!(result.contains(&"--env".to_string()));
        assert!(result.contains(&"FOO=bar".to_string()));
    }

    #[test]
    fn test_unknown_tool_error() {
        let result = tools::build_cli_args("nonexistent_tool", None);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_required_arg_error() {
        let args =
            serde_json::from_str::<Map<String, Value>>(r#"{"worker_name": "w1"}"#).unwrap();
        let result = tools::build_cli_args("golem_worker_invoke", Some(&args));
        assert!(result.is_err(), "Should fail without required function_name");
    }

    #[test]
    fn test_profile_list() {
        let result = tools::build_cli_args("golem_profile_list", None).unwrap();
        assert_eq!(result, vec!["--format", "json", "profile", "list"]);
    }

    #[test]
    fn test_api_definition_get() {
        let args = serde_json::from_str::<Map<String, Value>>(
            r#"{"id": "my-api", "version": "1.0.0", "project": "my-project"}"#,
        )
        .unwrap();
        let result = tools::build_cli_args("golem_api_definition_get", Some(&args)).unwrap();
        assert_eq!(
            result,
            vec![
                "--format",
                "json",
                "api",
                "definition",
                "get",
                "--id",
                "my-api",
                "--version",
                "1.0.0",
                "--project",
                "my-project"
            ]
        );
    }
}
