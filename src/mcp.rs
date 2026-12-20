//! Model Context Protocol server over stdio (newline-delimited JSON-RPC 2.0).
//! Exposes the same tools as the built-in agent to Claude Code, Cursor and other clients.
use crate::tools::{self, Ctx};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

const PROTOCOL_VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const CURRENT: &str = "2026-07-28";

fn response(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn tool_list(access: tools::Access) -> Value {
    let tools: Vec<Value> = tools::definitions(access)
        .into_iter()
        .map(|t| {
            json!({
                "name": t.name,
                "title": t.title,
                "description": t.description,
                "inputSchema": t.schema, "outputSchema":{"type":"object"},
                "annotations": {
                    "title": t.title,
                    "readOnlyHint": t.read_only,
                    "destructiveHint": t.destructive,
                    "idempotentHint": t.read_only,
                    "openWorldHint": true
                }
            })
        })
        .collect();
    json!({"tools": tools})
}

fn handle(ctx: &mut Ctx, message: &Value, access: tools::Access) -> Option<Value> {
    let id = message.get("id").cloned();
    let method = message.get("method").and_then(Value::as_str).unwrap_or("");
    // Notifications (no id) never get a response.
    let id = id?;
    if message.get("jsonrpc").and_then(Value::as_str) != Some("2.0") || method.is_empty() {
        return Some(error(&id, -32600, "Invalid request"));
    }
    let params = message.get("params").cloned().unwrap_or(json!({}));
    let requested = &params["_meta"]["io.modelcontextprotocol/protocolVersion"];
    let modern = requested == CURRENT || method == "server/discover";
    let versions = || {
        std::iter::once(CURRENT)
            .chain(PROTOCOL_VERSIONS.iter().copied())
            .collect::<Vec<_>>()
    };
    if !requested.is_null() && !versions().iter().any(|v| requested == *v) {
        return Some(json!({"jsonrpc":"2.0","id":id,"error":{"code":-32022,
            "message":"Unsupported protocol version","data":{"requested":requested,"supported":versions()}}}));
    }
    let mut reply = match method {
        "server/discover" => response(
            &id,
            json!({"supportedVersions":versions(),"capabilities":{"tools":{}},"instructions":access.instructions()}),
        ),
        "initialize" => {
            let requested = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or(PROTOCOL_VERSIONS[0]);
            let version = PROTOCOL_VERSIONS
                .iter()
                .find(|v| **v == requested)
                .copied()
                .unwrap_or(PROTOCOL_VERSIONS[0]);
            response(
                &id,
                json!({
                    "protocolVersion": version,
                    "capabilities": {"tools": {"listChanged": false}},
                    "serverInfo": {"name": "stackpaca", "title": "Stackpaca", "version": env!("CARGO_PKG_VERSION")},
                    "instructions": access.instructions()
                }),
            )
        }
        "ping" => response(&id, json!({})),
        "tools/list" => response(&id, tool_list(access)),
        "tools/call" => {
            let Some(name) = params.get("name").and_then(Value::as_str) else {
                return Some(error(&id, -32602, "tools/call requires a tool name"));
            };
            if !tools::definitions(access).iter().any(|t| t.name == name) {
                return Some(error(&id, -32602, &format!("Unknown tool: {name}")));
            }
            let arguments = params.get("arguments").cloned().unwrap_or(json!({}));
            match tools::call(ctx, name, &arguments, access) {
                Ok(value) => {
                    let text = serde_json::to_string(&value).unwrap_or_default();
                    let structured = if value.is_object() {
                        value
                    } else {
                        json!({"result": value})
                    };
                    response(
                        &id,
                        json!({
                            "content": [{"type": "text", "text": text}],
                            "structuredContent": structured,
                            "isError": tools::failed(&structured)
                        }),
                    )
                }
                Err(message) => response(
                    &id,
                    json!({"content": [{"type": "text", "text": crate::redact::text(&message)}], "structuredContent":{"status":"failed","error":{"code":"tool_error","message":crate::redact::text(&message)}},"isError": true}),
                ),
            }
        }
        "resources/list" => response(&id, json!({"resources": []})),
        "prompts/list" => response(&id, json!({"prompts": []})),
        _ => error(&id, -32601, &format!("Method not found: {method}")),
    };
    if modern && let Some(result) = reply.get_mut("result") {
        result["resultType"] = json!("complete");
        result["_meta"] = json!({"io.modelcontextprotocol/serverInfo":{"name":"stackpaca","version":env!("CARGO_PKG_VERSION")}});
    }
    Some(reply)
}

pub fn serve(mut ctx: Ctx, access: tools::Access) -> Result<(), String> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    eprintln!(
        "stackpaca MCP server {} on stdio ({} providers, exec {})",
        env!("CARGO_PKG_VERSION"),
        ctx.catalog.providers.len(),
        match access {
            tools::Access::ReadOnly => "disabled",
            tools::Access::CatalogOnly => "catalog only",
            tools::Access::Full => "enabled",
            tools::Access::ApprovedOnly => "approved plans only",
        }
    );
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| format!("Cannot read stdin: {e}"))?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(Value::Array(batch)) => {
                let replies: Vec<Value> = batch
                    .iter()
                    .filter_map(|m| handle(&mut ctx, m, access))
                    .collect();
                (!replies.is_empty()).then_some(Value::Array(replies))
            }
            Ok(message) => handle(&mut ctx, &message, access),
            Err(_) => Some(error(&Value::Null, -32700, "Parse error")),
        };
        if let Some(reply) = reply {
            let text = serde_json::to_string(&reply).map_err(|e| e.to_string())?;
            writeln!(stdout, "{text}").map_err(|e| format!("Cannot write stdout: {e}"))?;
            stdout
                .flush()
                .map_err(|e| format!("Cannot write stdout: {e}"))?;
        }
    }
    Ok(())
}
