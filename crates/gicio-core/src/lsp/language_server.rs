use super::identifier::identifier_at;
use super::uri::{from_uri, to_uri};
use super::{LspClient, LspStatus, ServerKind};
use crate::ai::{login_path, resolve_program};
use crate::domain::{FilePath, RepoRoot};
use anyhow::{Context, Result};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;
use tokio::sync::Mutex;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
/// How long workspace-wide requests wait for the project to load.
const LOAD_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceLocation {
    /// Absolute path (may be outside the repo, e.g. std or a dependency).
    pub abs_path: String,
    /// Repo-relative path when the target is inside the repository.
    pub repo_path: Option<FilePath>,
    pub line: u32,
    pub character: u32,
    /// The target line's text, for listing references.
    pub preview: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Symbol {
    pub name: String,
    /// LSP SymbolKind (12 = function, 6 = method, 5 = class, 23 = struct, …).
    pub kind: u32,
    pub start: u32,
    pub end: u32,
}

/// A running language server (rust-analyzer, csharp-ls) for one repository.
pub struct LanguageServer {
    kind: ServerKind,
    client: LspClient,
    root: RepoRoot,
    open_docs: Mutex<HashMap<String, (i32, String)>>,
    /// Whether the server answers `textDocument/prepareRename`.
    prepare_rename: bool,
}

impl LanguageServer {
    pub async fn start(kind: ServerKind, root: RepoRoot) -> Result<Self> {
        let name = kind.name();
        let program = resolve_program(name).with_context(|| format!("{name} not found ({})", kind.install_command()))?;
        let client = LspClient::spawn(&program, &kind.args(&root), login_path(), root.path())?;
        let params = json!({
            "processId": std::process::id(),
            "rootUri": to_uri(root.path()),
            "workspaceFolders": [{"uri": to_uri(root.path()), "name": "repo"}],
            "capabilities": {
                "window": {"workDoneProgress": true},
                "textDocument": {
                    "hover": {"contentFormat": ["markdown", "plaintext"]},
                    "definition": {"linkSupport": true},
                    "documentSymbol": {"hierarchicalDocumentSymbolSupport": true},
                    "rename": {"prepareSupport": true},
                    "synchronization": {"didSave": false}
                },
                "general": {"positionEncodings": ["utf-16"]},
                "experimental": {"serverStatusNotification": true},
                "workspace": {"workspaceEdit": {"documentChanges": true, "resourceOperations": ["rename"]}}
            },
            "initializationOptions": kind.initialization_options()
        });
        let init = client.request("initialize", params, Duration::from_secs(60)).await?;
        let prepare_rename = init.pointer("/capabilities/renameProvider/prepareProvider").and_then(Value::as_bool).unwrap_or(false);
        client.notify("initialized", json!({})).await?;
        if kind.reports_quiescence() {
            client.set_status(LspStatus::Indexing { detail: "loading workspace".into() });
        } else {
            client.mark_loaded();
            client.set_status(LspStatus::Ready);
        }
        Ok(Self { kind, client, root, open_docs: Mutex::new(HashMap::new()), prepare_rename })
    }

    pub fn kind(&self) -> ServerKind {
        self.kind
    }

    pub fn status(&self) -> LspStatus {
        self.client.status()
    }

    /// Makes sure the server sees the file as it is on disk right now.
    async fn sync(&self, path: &FilePath) -> Result<String> {
        let abs = self.root.join(path);
        let uri = to_uri(&abs);
        let text = std::fs::read_to_string(&abs).with_context(|| format!("cannot read {path}"))?;
        let mut docs = self.open_docs.lock().await;
        match docs.get_mut(&uri) {
            None => {
                self.client.notify("textDocument/didOpen", json!({"textDocument": {"uri": uri, "languageId": self.kind.language_id(), "version": 1, "text": text}})).await?;
                docs.insert(uri.clone(), (1, text));
            }
            Some((version, old)) if *old != text => {
                *version += 1;
                self.client.notify("textDocument/didChange", json!({"textDocument": {"uri": uri, "version": *version}, "contentChanges": [{"text": text}]})).await?;
                *old = text;
            }
            Some(_) => {}
        }
        Ok(uri)
    }

    fn position(uri: &str, line: u32, character: u32) -> Value {
        json!({"textDocument": {"uri": uri}, "position": {"line": line, "character": character}})
    }

    pub async fn hover(&self, path: &FilePath, line: u32, character: u32) -> Result<Option<String>> {
        let uri = self.sync(path).await?;
        let res = self.client.request("textDocument/hover", Self::position(&uri, line, character), REQUEST_TIMEOUT).await?;
        let contents = res.get("contents").cloned().unwrap_or(Value::Null);
        let text = match &contents {
            Value::String(s) => s.clone(),
            Value::Object(o) => o.get("value").and_then(Value::as_str).unwrap_or_default().to_string(),
            Value::Array(a) => a.iter().map(|v| v.as_str().map(str::to_string).or_else(|| v.get("value").and_then(Value::as_str).map(str::to_string)).unwrap_or_default()).collect::<Vec<_>>().join("\n\n"),
            _ => String::new(),
        };
        Ok(Some(text).filter(|t| !t.trim().is_empty()))
    }

    pub async fn definition(&self, path: &FilePath, line: u32, character: u32) -> Result<Vec<SourceLocation>> {
        let uri = self.sync(path).await?;
        let res = self.client.request("textDocument/definition", Self::position(&uri, line, character), REQUEST_TIMEOUT).await?;
        Ok(self.locations(res))
    }

    pub async fn references(&self, path: &FilePath, line: u32, character: u32) -> Result<Vec<SourceLocation>> {
        // Before the workspace is loaded only the opened files would be searched.
        self.client.wait_until_loaded(LOAD_TIMEOUT).await?;
        let uri = self.sync(path).await?;
        let mut params = Self::position(&uri, line, character);
        params["context"] = json!({"includeDeclaration": true});
        let res = self.client.request_retrying("textDocument/references", params, REQUEST_TIMEOUT).await?;
        Ok(self.locations(res))
    }

    /// The name a rename at this position would change, or `None` if nothing renamable is there.
    pub async fn prepare_rename(&self, path: &FilePath, line: u32, character: u32) -> Result<Option<String>> {
        if !self.prepare_rename {
            let text = std::fs::read_to_string(self.root.join(path)).with_context(|| format!("cannot read {path}"))?;
            return Ok(text.lines().nth(line as usize).and_then(|l| identifier_at(l, character)));
        }
        let uri = self.sync(path).await?;
        let res = self.client.request("textDocument/prepareRename", Self::position(&uri, line, character), REQUEST_TIMEOUT).await?;
        if res.is_null() {
            return Ok(None);
        }
        if let Some(p) = res.get("placeholder").and_then(Value::as_str) {
            return Ok(Some(p.to_string()));
        }
        // A bare range: read the name from the file.
        let range = res.get("range").unwrap_or(&res);
        let (Some(l), Some(s), Some(e)) = (range.pointer("/start/line").and_then(Value::as_u64), range.pointer("/start/character").and_then(Value::as_u64), range.pointer("/end/character").and_then(Value::as_u64)) else {
            return Ok(None);
        };
        let text = std::fs::read_to_string(self.root.join(path)).with_context(|| format!("cannot read {path}"))?;
        let line: Vec<u16> = text.lines().nth(l as usize).unwrap_or_default().encode_utf16().collect();
        Ok(line.get(s as usize..e as usize).map(String::from_utf16_lossy))
    }

    /// The file operations renaming the symbol at this position to `new_name` everywhere.
    pub async fn rename(&self, path: &FilePath, line: u32, character: u32, new_name: &super::NewName) -> Result<Vec<super::FileOp>> {
        self.client.wait_until_loaded(LOAD_TIMEOUT).await?;
        let uri = self.sync(path).await?;
        let mut params = Self::position(&uri, line, character);
        params["newName"] = json!(new_name.as_str());
        let res = self.client.request_retrying("textDocument/rename", params, Duration::from_secs(60)).await?;
        Ok(super::workspace_edit::parse_workspace_edit(&res))
    }

    /// Tells the server about files changed on disk by us (after applying a rename).
    pub async fn files_changed(&self, paths: &[FilePath]) {
        for p in paths {
            if self.root.join(p).exists() {
                let _ = self.sync(p).await;
            }
        }
    }

    /// Functions, methods, impls etc. of a file as flat line ranges (1-based, inclusive).
    pub async fn symbols(&self, path: &FilePath) -> Result<Vec<Symbol>> {
        let uri = self.sync(path).await?;
        let res = self.client.request("textDocument/documentSymbol", json!({"textDocument": {"uri": uri}}), REQUEST_TIMEOUT).await?;
        let mut out = Vec::new();
        fn walk(items: &[Value], out: &mut Vec<Symbol>) {
            for it in items {
                let range = it.get("range").or_else(|| it.pointer("/location/range"));
                if let Some(r) = range {
                    out.push(Symbol {
                        name: it.get("name").and_then(Value::as_str).unwrap_or_default().to_string(),
                        kind: it.get("kind").and_then(Value::as_u64).unwrap_or(0) as u32,
                        start: r.pointer("/start/line").and_then(Value::as_u64).unwrap_or(0) as u32 + 1,
                        end: r.pointer("/end/line").and_then(Value::as_u64).unwrap_or(0) as u32 + 1,
                    });
                }
                if let Some(children) = it.get("children").and_then(Value::as_array) {
                    walk(children, out);
                }
            }
        }
        if let Value::Array(items) = res {
            walk(&items, &mut out);
        }
        Ok(out)
    }

    /// Normalises Location | Location[] | LocationLink[] and attaches line previews.
    fn locations(&self, res: Value) -> Vec<SourceLocation> {
        let items = match res {
            Value::Array(a) => a,
            Value::Null => Vec::new(),
            single => vec![single],
        };
        let mut files: HashMap<String, Vec<String>> = HashMap::new();
        items
            .iter()
            .filter_map(|item| {
                let uri = item.get("targetUri").or_else(|| item.get("uri"))?.as_str()?;
                let range = item.get("targetSelectionRange").or_else(|| item.get("range"))?;
                let abs = from_uri(uri)?;
                let abs_str = abs.to_string_lossy().into_owned();
                let line = range.pointer("/start/line")?.as_u64()? as u32;
                let lines = files.entry(abs_str.clone()).or_insert_with(|| std::fs::read_to_string(&abs).map(|t| t.lines().map(str::to_string).collect()).unwrap_or_default());
                Some(SourceLocation {
                    repo_path: self.root.relative(Path::new(&abs)),
                    abs_path: abs_str,
                    line,
                    character: range.pointer("/start/character")?.as_u64()? as u32,
                    preview: lines.get(line as usize).map(|l| l.trim().to_string()),
                })
            })
            .collect()
    }
}
