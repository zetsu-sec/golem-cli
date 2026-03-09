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

//! MCP Tool definitions for Golem CLI commands.
//!
//! Each tool corresponds to a CLI subcommand and is executed by invoking
//! `golem-cli` as a subprocess with `--format json` for structured output.

use rmcp::model::{CallToolResult, Content, Tool};
use serde_json::{Map, Value, json};
use std::process::Stdio;
use tokio::process::Command;

/// Build a Tool definition with the given name, description, and JSON schema properties.
fn tool(
    name: &'static str,
    description: &'static str,
    properties: Value,
    required: Vec<&str>,
) -> Tool {
    let mut schema = serde_json::Map::new();
    schema.insert("type".to_string(), json!("object"));
    if let Value::Object(props) = properties {
        if !props.is_empty() {
            schema.insert("properties".to_string(), Value::Object(props));
        }
    }
    if !required.is_empty() {
        schema.insert(
            "required".to_string(),
            Value::Array(
                required
                    .into_iter()
                    .map(|s| Value::String(s.to_string()))
                    .collect(),
            ),
        );
    }

    Tool::new(name, description, schema)
}

/// Return all available MCP tool definitions.
pub fn get_tool_definitions() -> Vec<Tool> {
    vec![
        // ── Generic CLI tool ──────────────────────────────────────
        tool(
            "golem_cli",
            "Execute any golem-cli command with raw arguments. Use this for commands not covered by specific tools.",
            json!({
                "args": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "CLI arguments to pass to golem-cli (e.g. [\"app\", \"build\", \"--force-build\", \"true\"])"
                }
            }),
            vec!["args"],
        ),

        // ── App commands ──────────────────────────────────────────
        tool(
            "golem_app_new",
            "Create a new Golem application. Optionally specify the application folder name and languages.",
            json!({
                "application_name": {
                    "type": "string",
                    "description": "Application folder name where the new application should be created"
                },
                "languages": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Languages that the application should support (e.g. [\"rust\", \"go\", \"typescript\"])"
                }
            }),
            vec![],
        ),
        tool(
            "golem_app_build",
            "Build all or selected components in the application.",
            json!({
                "component_names": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Optional component names to build. If empty, builds all components."
                },
                "force_build": {
                    "type": "boolean",
                    "description": "Skip modification time checks and force rebuild. Default: false"
                },
                "step": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Specific build step(s) to run"
                }
            }),
            vec![],
        ),
        tool(
            "golem_app_deploy",
            "Deploy all or selected components and HTTP APIs. Includes building.",
            json!({
                "component_names": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Optional component names to deploy. If empty, deploys all."
                },
                "force_build": {
                    "type": "boolean",
                    "description": "Force rebuild before deploying. Default: false"
                },
                "update_workers": {
                    "type": "string",
                    "description": "Update existing workers with mode: 'auto' or 'manual'"
                },
                "redeploy_workers": {
                    "type": "boolean",
                    "description": "Delete and recreate existing workers"
                },
                "redeploy_all": {
                    "type": "boolean",
                    "description": "Delete and recreate components and HTTP APIs"
                }
            }),
            vec![],
        ),
        tool(
            "golem_app_clean",
            "Clean all or selected component build artifacts.",
            json!({
                "component_names": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Optional component names to clean. If empty, cleans all."
                }
            }),
            vec![],
        ),

        // ── Component commands ────────────────────────────────────
        tool(
            "golem_component_new",
            "Create a new component in the current application.",
            json!({
                "component_template": {
                    "type": "string",
                    "description": "Template to use for the new component"
                },
                "component_name": {
                    "type": "string",
                    "description": "Name of the new component package in 'package:name' form"
                }
            }),
            vec![],
        ),
        tool(
            "golem_component_list",
            "List deployed component versions' metadata.",
            json!({
                "component_name": {
                    "type": "string",
                    "description": "Optional component name to filter. Formats: <COMPONENT>, <PROJECT>/<COMPONENT>, <ACCOUNT>/<PROJECT>/<COMPONENT>"
                }
            }),
            vec![],
        ),
        tool(
            "golem_component_get",
            "Get latest or selected version of deployed component metadata.",
            json!({
                "component_name": {
                    "type": "string",
                    "description": "Optional component name. Formats: <COMPONENT>, <PROJECT>/<COMPONENT>, <ACCOUNT>/<PROJECT>/<COMPONENT>"
                },
                "version": {
                    "type": "integer",
                    "description": "Optional component version to get"
                }
            }),
            vec![],
        ),
        tool(
            "golem_component_build",
            "Build component(s) based on the current directory or by selection.",
            json!({
                "component_names": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Optional component names to build"
                },
                "force_build": {
                    "type": "boolean",
                    "description": "Force rebuild. Default: false"
                }
            }),
            vec![],
        ),
        tool(
            "golem_component_deploy",
            "Deploy component(s) and dependent HTTP APIs.",
            json!({
                "component_names": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Optional component names to deploy"
                },
                "force_build": {
                    "type": "boolean",
                    "description": "Force rebuild. Default: false"
                },
                "update_workers": {
                    "type": "string",
                    "description": "Update existing workers: 'auto' or 'manual'"
                }
            }),
            vec![],
        ),
        tool(
            "golem_component_templates",
            "List or search component templates.",
            json!({
                "filter": {
                    "type": "string",
                    "description": "Optional filter for language or template name"
                }
            }),
            vec![],
        ),

        // ── Worker commands ───────────────────────────────────────
        tool(
            "golem_worker_new",
            "Create a new worker.",
            json!({
                "worker_name": {
                    "type": "string",
                    "description": "Worker name. Formats: <WORKER>, <COMPONENT>/<WORKER>, <PROJECT>/<COMPONENT>/<WORKER>"
                },
                "arguments": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Worker arguments"
                },
                "env": {
                    "type": "object",
                    "description": "Worker environment variables as key-value pairs"
                }
            }),
            vec!["worker_name"],
        ),
        tool(
            "golem_worker_invoke",
            "Invoke a worker function.",
            json!({
                "worker_name": {
                    "type": "string",
                    "description": "Worker name. Formats: <WORKER>, <COMPONENT>/<WORKER>, <PROJECT>/<COMPONENT>/<WORKER>"
                },
                "function_name": {
                    "type": "string",
                    "description": "Worker function name to invoke"
                },
                "arguments": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Function arguments in WAVE format"
                },
                "enqueue": {
                    "type": "boolean",
                    "description": "Enqueue invocation without waiting for result"
                }
            }),
            vec!["worker_name", "function_name"],
        ),
        tool(
            "golem_worker_get",
            "Get worker metadata.",
            json!({
                "worker_name": {
                    "type": "string",
                    "description": "Worker name. Formats: <WORKER>, <COMPONENT>/<WORKER>, <PROJECT>/<COMPONENT>/<WORKER>"
                }
            }),
            vec!["worker_name"],
        ),
        tool(
            "golem_worker_list",
            "List worker metadata for a component.",
            json!({
                "component_name": {
                    "type": "string",
                    "description": "Optional component name to list workers for"
                },
                "filter": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Filters in 'property op value' form (e.g. 'status = Running')"
                },
                "max_count": {
                    "type": "integer",
                    "description": "Maximum number of workers to return"
                }
            }),
            vec![],
        ),
        tool(
            "golem_worker_delete",
            "Delete a worker.",
            json!({
                "worker_name": {
                    "type": "string",
                    "description": "Worker name. Formats: <WORKER>, <COMPONENT>/<WORKER>, <PROJECT>/<COMPONENT>/<WORKER>"
                }
            }),
            vec!["worker_name"],
        ),
        tool(
            "golem_worker_update",
            "Update a worker to a new version.",
            json!({
                "worker_name": {
                    "type": "string",
                    "description": "Worker name"
                },
                "mode": {
                    "type": "string",
                    "description": "Update mode: 'auto' or 'manual'. Default: auto"
                },
                "target_version": {
                    "type": "integer",
                    "description": "Target version number. Default: latest"
                }
            }),
            vec!["worker_name"],
        ),
        tool(
            "golem_worker_interrupt",
            "Interrupt a running worker.",
            json!({
                "worker_name": {
                    "type": "string",
                    "description": "Worker name"
                }
            }),
            vec!["worker_name"],
        ),
        tool(
            "golem_worker_resume",
            "Resume an interrupted worker.",
            json!({
                "worker_name": {
                    "type": "string",
                    "description": "Worker name"
                }
            }),
            vec!["worker_name"],
        ),

        // ── API commands ──────────────────────────────────────────
        tool(
            "golem_api_deploy",
            "Deploy API Definitions and Deployments.",
            json!({
                "update_workers": {
                    "type": "string",
                    "description": "Update existing workers: 'auto' or 'manual'"
                },
                "redeploy_all": {
                    "type": "boolean",
                    "description": "Delete and recreate everything"
                }
            }),
            vec![],
        ),
        tool(
            "golem_api_definition_list",
            "List all API definitions.",
            json!({
                "project": {
                    "type": "string",
                    "description": "Project filter. Formats: <PROJECT_NAME>, <ACCOUNT>/<PROJECT_NAME>"
                },
                "id": {
                    "type": "string",
                    "description": "API definition id to get all versions"
                }
            }),
            vec![],
        ),
        tool(
            "golem_api_definition_get",
            "Get metadata about an existing API definition.",
            json!({
                "id": {
                    "type": "string",
                    "description": "API definition id"
                },
                "version": {
                    "type": "string",
                    "description": "Version of the API definition"
                },
                "project": {
                    "type": "string",
                    "description": "Project. Formats: <PROJECT_NAME>, <ACCOUNT>/<PROJECT_NAME>"
                }
            }),
            vec!["id", "version"],
        ),
        tool(
            "golem_api_deployment_list",
            "List API deployments.",
            json!({
                "project": {
                    "type": "string",
                    "description": "Project filter"
                },
                "definition": {
                    "type": "string",
                    "description": "API definition id filter"
                }
            }),
            vec![],
        ),
        tool(
            "golem_api_deployment_get",
            "Get an API deployment.",
            json!({
                "site": {
                    "type": "string",
                    "description": "Deployment site (subdomain.host)"
                },
                "project": {
                    "type": "string",
                    "description": "Project"
                }
            }),
            vec!["site"],
        ),

        // ── Plugin commands ───────────────────────────────────────
        tool(
            "golem_plugin_list",
            "List plugins for the selected scope.",
            json!({
                "global": {
                    "type": "boolean",
                    "description": "List globally scoped plugins"
                },
                "project": {
                    "type": "string",
                    "description": "Project name for scope filtering"
                },
                "component": {
                    "type": "string",
                    "description": "Component name for scope filtering"
                }
            }),
            vec![],
        ),
        tool(
            "golem_plugin_get",
            "Get information about a registered plugin.",
            json!({
                "plugin": {
                    "type": "string",
                    "description": "Plugin reference. Formats: <PLUGIN_NAME>/<VERSION>, <ACCOUNT>/<PLUGIN_NAME>/<VERSION>"
                }
            }),
            vec!["plugin"],
        ),

        // ── Profile commands ──────────────────────────────────────
        tool(
            "golem_profile_list",
            "List global CLI profiles.",
            json!({}),
            vec![],
        ),
        tool(
            "golem_profile_get",
            "Show profile details. If no name given, shows the active profile.",
            json!({
                "profile_name": {
                    "type": "string",
                    "description": "Profile name to show"
                }
            }),
            vec![],
        ),
        tool(
            "golem_profile_switch",
            "Switch the active global default profile.",
            json!({
                "profile_name": {
                    "type": "string",
                    "description": "Profile name to switch to"
                }
            }),
            vec!["profile_name"],
        ),

        // ── Cloud commands ────────────────────────────────────────
        tool(
            "golem_cloud_project_list",
            "List cloud projects.",
            json!({}),
            vec![],
        ),
        tool(
            "golem_cloud_token_list",
            "List cloud tokens.",
            json!({}),
            vec![],
        ),
    ]
}

/// Execute a tool by building CLI arguments and running golem-cli as a subprocess.
pub async fn execute_tool(
    cli_path: &str,
    tool_name: &str,
    arguments: Option<&Map<String, Value>>,
) -> anyhow::Result<CallToolResult> {
    let args = build_cli_args(tool_name, arguments)?;

    let output = Command::new(cli_path)
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?
        .wait_with_output()
        .await?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    let is_error = !output.status.success();

    let mut content_parts = Vec::new();
    if !stdout.is_empty() {
        content_parts.push(Content::text(stdout));
    }
    if !stderr.is_empty() {
        content_parts.push(Content::text(format!("[stderr] {stderr}")));
    }
    if content_parts.is_empty() {
        content_parts.push(Content::text(if is_error {
            format!("Command failed with exit code: {}", output.status)
        } else {
            "Command completed successfully (no output).".to_string()
        }));
    }

    if is_error {
        Ok(CallToolResult::error(content_parts))
    } else {
        Ok(CallToolResult::success(content_parts))
    }
}

/// Build CLI arguments from tool name and JSON arguments.
pub fn build_cli_args(
    tool_name: &str,
    arguments: Option<&Map<String, Value>>,
) -> anyhow::Result<Vec<String>> {
    let empty_map = Map::new();
    let args = arguments.unwrap_or(&empty_map);

    // Always use JSON format for structured output
    let mut cli_args: Vec<String> = vec!["--format".into(), "json".into()];

    match tool_name {
        "golem_cli" => {
            // Generic pass-through: args is an array of CLI arguments
            if let Some(Value::Array(raw_args)) = args.get("args") {
                for arg in raw_args {
                    if let Value::String(s) = arg {
                        cli_args.push(s.clone());
                    }
                }
            }
            return Ok(cli_args);
        }

        // ── App commands ──────────────────────────────────────
        "golem_app_new" => {
            cli_args.push("app".into());
            cli_args.push("new".into());
            if let Some(Value::String(name)) = args.get("application_name") {
                cli_args.push(name.clone());
            }
            push_string_array(&mut cli_args, args, "languages");
        }
        "golem_app_build" => {
            cli_args.push("app".into());
            cli_args.push("build".into());
            push_string_array(&mut cli_args, args, "component_names");
            push_bool_flag(&mut cli_args, args, "force_build", "--force-build");
            push_string_array_as_repeated_flag(&mut cli_args, args, "step", "--step");
        }
        "golem_app_deploy" => {
            cli_args.push("app".into());
            cli_args.push("deploy".into());
            push_string_array(&mut cli_args, args, "component_names");
            push_bool_flag(&mut cli_args, args, "force_build", "--force-build");
            push_optional_flag(&mut cli_args, args, "update_workers", "--update-workers");
            push_bool_flag(&mut cli_args, args, "redeploy_workers", "--redeploy-workers");
            push_bool_flag(&mut cli_args, args, "redeploy_all", "--redeploy-all");
        }
        "golem_app_clean" => {
            cli_args.push("app".into());
            cli_args.push("clean".into());
            push_string_array(&mut cli_args, args, "component_names");
        }

        // ── Component commands ────────────────────────────────
        "golem_component_new" => {
            cli_args.push("component".into());
            cli_args.push("new".into());
            if let Some(Value::String(template)) = args.get("component_template") {
                cli_args.push(template.clone());
            }
            if let Some(Value::String(name)) = args.get("component_name") {
                cli_args.push(name.clone());
            }
        }
        "golem_component_list" => {
            cli_args.push("component".into());
            cli_args.push("list".into());
            if let Some(Value::String(name)) = args.get("component_name") {
                cli_args.push(name.clone());
            }
        }
        "golem_component_get" => {
            cli_args.push("component".into());
            cli_args.push("get".into());
            if let Some(Value::String(name)) = args.get("component_name") {
                cli_args.push(name.clone());
            }
            if let Some(Value::Number(v)) = args.get("version") {
                if let Some(n) = v.as_u64() {
                    cli_args.push(n.to_string());
                }
            }
        }
        "golem_component_build" => {
            cli_args.push("component".into());
            cli_args.push("build".into());
            push_string_array(&mut cli_args, args, "component_names");
            push_bool_flag(&mut cli_args, args, "force_build", "--force-build");
        }
        "golem_component_deploy" => {
            cli_args.push("component".into());
            cli_args.push("deploy".into());
            push_string_array(&mut cli_args, args, "component_names");
            push_bool_flag(&mut cli_args, args, "force_build", "--force-build");
            push_optional_flag(&mut cli_args, args, "update_workers", "--update-workers");
        }
        "golem_component_templates" => {
            cli_args.push("component".into());
            cli_args.push("templates".into());
            if let Some(Value::String(filter)) = args.get("filter") {
                cli_args.push(filter.clone());
            }
        }

        // ── Worker commands ───────────────────────────────────
        "golem_worker_new" => {
            cli_args.push("worker".into());
            cli_args.push("new".into());
            push_required_string(&mut cli_args, args, "worker_name")?;
            push_string_array(&mut cli_args, args, "arguments");
            push_env_vars(&mut cli_args, args, "env");
        }
        "golem_worker_invoke" => {
            cli_args.push("worker".into());
            cli_args.push("invoke".into());
            push_required_string(&mut cli_args, args, "worker_name")?;
            push_required_string(&mut cli_args, args, "function_name")?;
            push_string_array(&mut cli_args, args, "arguments");
            push_bool_flag(&mut cli_args, args, "enqueue", "--enqueue");
        }
        "golem_worker_get" => {
            cli_args.push("worker".into());
            cli_args.push("get".into());
            push_required_string(&mut cli_args, args, "worker_name")?;
        }
        "golem_worker_list" => {
            cli_args.push("worker".into());
            cli_args.push("list".into());
            if let Some(Value::String(name)) = args.get("component_name") {
                cli_args.push(name.clone());
            }
            push_string_array_as_repeated_flag(&mut cli_args, args, "filter", "--filter");
            if let Some(Value::Number(n)) = args.get("max_count") {
                if let Some(v) = n.as_u64() {
                    cli_args.push("--max-count".into());
                    cli_args.push(v.to_string());
                }
            }
        }
        "golem_worker_delete" => {
            cli_args.push("worker".into());
            cli_args.push("delete".into());
            push_required_string(&mut cli_args, args, "worker_name")?;
        }
        "golem_worker_update" => {
            cli_args.push("worker".into());
            cli_args.push("update".into());
            push_required_string(&mut cli_args, args, "worker_name")?;
            if let Some(Value::String(mode)) = args.get("mode") {
                cli_args.push(mode.clone());
            }
            if let Some(Value::Number(v)) = args.get("target_version") {
                if let Some(n) = v.as_u64() {
                    cli_args.push(n.to_string());
                }
            }
        }
        "golem_worker_interrupt" => {
            cli_args.push("worker".into());
            cli_args.push("interrupt".into());
            push_required_string(&mut cli_args, args, "worker_name")?;
        }
        "golem_worker_resume" => {
            cli_args.push("worker".into());
            cli_args.push("resume".into());
            push_required_string(&mut cli_args, args, "worker_name")?;
        }

        // ── API commands ──────────────────────────────────────
        "golem_api_deploy" => {
            cli_args.push("api".into());
            cli_args.push("deploy".into());
            push_optional_flag(&mut cli_args, args, "update_workers", "--update-workers");
            push_bool_flag(&mut cli_args, args, "redeploy_all", "--redeploy-all");
        }
        "golem_api_definition_list" => {
            cli_args.push("api".into());
            cli_args.push("definition".into());
            cli_args.push("list".into());
            push_optional_flag(&mut cli_args, args, "project", "--project");
            push_optional_flag(&mut cli_args, args, "id", "--id");
        }
        "golem_api_definition_get" => {
            cli_args.push("api".into());
            cli_args.push("definition".into());
            cli_args.push("get".into());
            push_required_flag(&mut cli_args, args, "id", "--id")?;
            push_required_flag(&mut cli_args, args, "version", "--version")?;
            push_optional_flag(&mut cli_args, args, "project", "--project");
        }
        "golem_api_deployment_list" => {
            cli_args.push("api".into());
            cli_args.push("deployment".into());
            cli_args.push("list".into());
            push_optional_flag(&mut cli_args, args, "project", "--project");
            if let Some(Value::String(def)) = args.get("definition") {
                cli_args.push(def.clone());
            }
        }
        "golem_api_deployment_get" => {
            cli_args.push("api".into());
            cli_args.push("deployment".into());
            cli_args.push("get".into());
            push_required_string(&mut cli_args, args, "site")?;
            push_optional_flag(&mut cli_args, args, "project", "--project");
        }

        // ── Plugin commands ───────────────────────────────────
        "golem_plugin_list" => {
            cli_args.push("plugin".into());
            cli_args.push("list".into());
            push_bool_flag(&mut cli_args, args, "global", "--global");
            push_optional_flag(&mut cli_args, args, "project", "--project");
            push_optional_flag(&mut cli_args, args, "component", "--component");
        }
        "golem_plugin_get" => {
            cli_args.push("plugin".into());
            cli_args.push("get".into());
            push_required_string(&mut cli_args, args, "plugin")?;
        }

        // ── Profile commands ──────────────────────────────────
        "golem_profile_list" => {
            cli_args.push("profile".into());
            cli_args.push("list".into());
        }
        "golem_profile_get" => {
            cli_args.push("profile".into());
            cli_args.push("get".into());
            if let Some(Value::String(name)) = args.get("profile_name") {
                cli_args.push(name.clone());
            }
        }
        "golem_profile_switch" => {
            cli_args.push("profile".into());
            cli_args.push("switch".into());
            push_required_string(&mut cli_args, args, "profile_name")?;
        }

        // ── Cloud commands ────────────────────────────────────
        "golem_cloud_project_list" => {
            cli_args.push("cloud".into());
            cli_args.push("project".into());
            cli_args.push("list".into());
        }
        "golem_cloud_token_list" => {
            cli_args.push("cloud".into());
            cli_args.push("token".into());
            cli_args.push("list".into());
        }

        _ => {
            anyhow::bail!("Unknown tool: {tool_name}");
        }
    }

    Ok(cli_args)
}

// ── Argument builder helpers ──────────────────────────────────────────

fn push_required_string(
    cli_args: &mut Vec<String>,
    args: &Map<String, Value>,
    key: &str,
) -> anyhow::Result<()> {
    match args.get(key) {
        Some(Value::String(s)) => {
            cli_args.push(s.clone());
            Ok(())
        }
        _ => anyhow::bail!("Missing required argument: {key}"),
    }
}

fn push_required_flag(
    cli_args: &mut Vec<String>,
    args: &Map<String, Value>,
    key: &str,
    flag: &str,
) -> anyhow::Result<()> {
    match args.get(key) {
        Some(Value::String(s)) => {
            cli_args.push(flag.into());
            cli_args.push(s.clone());
            Ok(())
        }
        _ => anyhow::bail!("Missing required argument: {key}"),
    }
}

fn push_optional_flag(cli_args: &mut Vec<String>, args: &Map<String, Value>, key: &str, flag: &str) {
    if let Some(Value::String(s)) = args.get(key) {
        cli_args.push(flag.into());
        cli_args.push(s.clone());
    }
}

fn push_bool_flag(cli_args: &mut Vec<String>, args: &Map<String, Value>, key: &str, flag: &str) {
    if let Some(Value::Bool(true)) = args.get(key) {
        cli_args.push(flag.into());
    }
}

fn push_string_array(cli_args: &mut Vec<String>, args: &Map<String, Value>, key: &str) {
    if let Some(Value::Array(arr)) = args.get(key) {
        for item in arr {
            if let Value::String(s) = item {
                cli_args.push(s.clone());
            }
        }
    }
}

fn push_string_array_as_repeated_flag(
    cli_args: &mut Vec<String>,
    args: &Map<String, Value>,
    key: &str,
    flag: &str,
) {
    if let Some(Value::Array(arr)) = args.get(key) {
        for item in arr {
            if let Value::String(s) = item {
                cli_args.push(flag.into());
                cli_args.push(s.clone());
            }
        }
    }
}

fn push_env_vars(cli_args: &mut Vec<String>, args: &Map<String, Value>, key: &str) {
    if let Some(Value::Object(env_map)) = args.get(key) {
        for (k, v) in env_map {
            if let Value::String(val) = v {
                cli_args.push("--env".into());
                cli_args.push(format!("{k}={val}"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_cli_args_generic() {
        let args = serde_json::from_str::<Map<String, Value>>(
            r#"{"args": ["app", "build", "--force-build", "true"]}"#,
        )
        .unwrap();
        let result = build_cli_args("golem_cli", Some(&args)).unwrap();
        assert_eq!(
            result,
            vec!["--format", "json", "app", "build", "--force-build", "true"]
        );
    }

    #[test]
    fn test_build_cli_args_worker_invoke() {
        let args = serde_json::from_str::<Map<String, Value>>(
            r#"{"worker_name": "my-worker", "function_name": "golem:it/api.run", "arguments": ["\"hello\""]}"#,
        )
        .unwrap();
        let result = build_cli_args("golem_worker_invoke", Some(&args)).unwrap();
        assert_eq!(
            result,
            vec![
                "--format",
                "json",
                "worker",
                "invoke",
                "my-worker",
                "golem:it/api.run",
                "\"hello\""
            ]
        );
    }

    #[test]
    fn test_build_cli_args_component_list() {
        let result = build_cli_args("golem_component_list", None).unwrap();
        assert_eq!(result, vec!["--format", "json", "component", "list"]);
    }

    #[test]
    fn test_build_cli_args_app_deploy_with_flags() {
        let args = serde_json::from_str::<Map<String, Value>>(
            r#"{"force_build": true, "redeploy_all": true}"#,
        )
        .unwrap();
        let result = build_cli_args("golem_app_deploy", Some(&args)).unwrap();
        assert_eq!(
            result,
            vec![
                "--format",
                "json",
                "app",
                "deploy",
                "--force-build",
                "--redeploy-all"
            ]
        );
    }

    #[test]
    fn test_build_cli_args_unknown_tool() {
        let result = build_cli_args("unknown_tool", None);
        assert!(result.is_err());
    }
}
