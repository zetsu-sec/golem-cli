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

//! MCP Resource definitions for Golem manifest files.
//!
//! Discovers and exposes `golem.yaml` manifest files in the current directory,
//! ancestor directories, and child directories as MCP resources.

use rmcp::model::{ErrorData as McpError, RawResource, ReadResourceResult, Resource, ResourceContents};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const MANIFEST_FILENAME: &str = "golem.yaml";

/// Discover manifest files in current, ancestor, and child directories.
pub fn discover_manifests() -> Vec<Resource> {
    let mut manifest_paths = BTreeSet::new();

    let cwd = match std::env::current_dir() {
        Ok(d) => d,
        Err(_) => return vec![],
    };

    // Check current directory
    check_manifest(&cwd, &mut manifest_paths);

    // Check ancestor directories (up to 10 levels)
    let mut parent = cwd.parent().map(Path::to_path_buf);
    let mut depth = 0;
    while let Some(p) = parent {
        if depth >= 10 {
            break;
        }
        check_manifest(&p, &mut manifest_paths);
        parent = p.parent().map(Path::to_path_buf);
        depth += 1;
    }

    // Check child directories (2 levels deep)
    scan_children(&cwd, 2, &mut manifest_paths);

    manifest_paths
        .into_iter()
        .map(|path| {
            let uri = path_to_uri(&path);
            let name = path
                .strip_prefix(&cwd)
                .unwrap_or(&path)
                .to_string_lossy()
                .to_string();

            let display_name = if name.is_empty() {
                MANIFEST_FILENAME.to_string()
            } else {
                name
            };

            let mut raw = RawResource::new(uri, display_name);
            raw.description = Some(format!("Golem application manifest at {}", path.display()));
            raw.mime_type = Some("application/x-yaml".into());
            raw.no_annotation()
        })
        .collect()
}

/// Read a resource by URI.
pub fn read_resource(uri: &str) -> Result<ReadResourceResult, McpError> {
    let path = uri_to_path(uri).map_err(|e| {
        McpError::invalid_params(format!("Invalid resource URI: {e}"), None)
    })?;

    let content = std::fs::read_to_string(&path).map_err(|e| {
        McpError::internal_error(format!("Failed to read {}: {e}", path.display()), None)
    })?;

    Ok(ReadResourceResult::new(vec![ResourceContents::text(
        content, uri,
    )]))
}

fn check_manifest(dir: &Path, paths: &mut BTreeSet<PathBuf>) {
    let manifest = dir.join(MANIFEST_FILENAME);
    if manifest.is_file() {
        if let Ok(canonical) = manifest.canonicalize() {
            paths.insert(canonical);
        } else {
            paths.insert(manifest);
        }
    }
}

fn scan_children(dir: &Path, max_depth: usize, paths: &mut BTreeSet<PathBuf>) {
    if max_depth == 0 {
        return;
    }

    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            // Skip hidden directories and common non-project directories
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if name_str.starts_with('.')
                || name_str == "node_modules"
                || name_str == "target"
                || name_str == "__pycache__"
            {
                continue;
            }

            check_manifest(&path, paths);
            scan_children(&path, max_depth - 1, paths);
        }
    }
}

fn path_to_uri(path: &Path) -> String {
    let path_str = path.to_string_lossy();

    #[cfg(windows)]
    {
        let normalized = path_str.replace('\\', "/");
        if normalized.starts_with('/') {
            format!("file://{normalized}")
        } else {
            format!("file:///{normalized}")
        }
    }

    #[cfg(not(windows))]
    {
        format!("file://{path_str}")
    }
}

fn uri_to_path(uri: &str) -> Result<PathBuf, String> {
    if let Some(path) = uri.strip_prefix("file:///") {
        Ok(PathBuf::from(path))
    } else if let Some(path) = uri.strip_prefix("file://") {
        Ok(PathBuf::from(path))
    } else {
        Err(format!("Unsupported URI scheme: {uri}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_path_to_uri_and_back() {
        let path = PathBuf::from("/tmp/test/golem.yaml");
        let uri = path_to_uri(&path);
        assert!(uri.starts_with("file://"));

        let recovered = uri_to_path(&uri).unwrap();
        assert!(
            recovered.to_string_lossy().contains("golem.yaml"),
            "recovered path should contain golem.yaml"
        );
    }

    #[test]
    fn test_uri_to_path_invalid() {
        let result = uri_to_path("https://example.com/file");
        assert!(result.is_err());
    }
}
