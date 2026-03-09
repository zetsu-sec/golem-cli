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

//! MCP (Model Context Protocol) Server for Golem CLI.
//!
//! When `golem-cli --serve` is used, the CLI enters MCP serve mode,
//! exposing CLI commands as MCP tools and manifest files as MCP resources.
//!
//! Transports:
//! - `--serve` alone uses stdio transport (compatible with Claude Desktop, Cursor, etc.)
//! - `--serve --serve-port <PORT>` uses Streamable HTTP transport

pub mod handler;
pub mod resources;
pub mod tools;

use std::process::ExitCode;

/// Run the MCP server. If `port` is Some, use HTTP transport; otherwise use stdio.
pub async fn run_mcp_server(port: Option<u16>) -> ExitCode {
    match port {
        Some(port) => run_http_server(port).await,
        None => run_stdio_server().await,
    }
}

async fn run_stdio_server() -> ExitCode {
    eprintln!("golem-cli MCP server running via stdio");

    let transport = rmcp::transport::io::stdio();
    let server = handler::GolemMcpServer::new();

    match rmcp::serve_server(server, transport).await {
        Ok(ct) => {
            // Wait for the server to finish
            match ct.waiting().await {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("MCP server error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Err(e) => {
            eprintln!("Failed to start MCP server: {e}");
            ExitCode::FAILURE
        }
    }
}

async fn run_http_server(port: u16) -> ExitCode {
    use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
    use rmcp::transport::streamable_http_server::StreamableHttpServerConfig;
    use rmcp::transport::streamable_http_server::StreamableHttpService;

    eprintln!("golem-cli MCP server running at http://0.0.0.0:{port}/mcp");

    let ct = tokio_util::sync::CancellationToken::new();
    let ct_clone = ct.clone();

    let service = StreamableHttpService::new(
        || Ok(handler::GolemMcpServer::new()),
        LocalSessionManager::default().into(),
        StreamableHttpServerConfig {
            cancellation_token: ct.child_token(),
            ..Default::default()
        },
    );

    let router = axum::Router::new().nest_service("/mcp", service);

    let listener = match tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Failed to bind to port {port}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let _ = axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            tokio::signal::ctrl_c().await.ok();
            ct_clone.cancel();
        })
        .await;

    ExitCode::SUCCESS
}
