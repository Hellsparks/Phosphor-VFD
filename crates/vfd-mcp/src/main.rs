//! `phosphor-vfd-mcp`: a Model Context Protocol server for Phosphor VFD.
//!
//! It speaks MCP over stdio (one JSON-RPC message per line) and lets an AI
//! assistant list, create, edit, preview, import and export panel modules,
//! push them live to a running host, and write a Star Citizen control
//! profile for the joystick buttons a module uses.
//!
//! ```text
//! phosphor-vfd-mcp            # stdio server, started by the MCP client
//! phosphor-vfd-mcp --help
//! ```
//!
//! Environment: `PHOSPHOR_VFD_CONFIG` (config folder, default the host's),
//! `PHOSPHOR_VFD_PORT` (host port, default 7766).

use std::io::{BufRead, Write};

use serde_json::{json, Value};

use vfd_mcp::{tools, Ctx};

const PROTOCOLS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

fn main() {
    if std::env::args().any(|a| a == "-h" || a == "--help") {
        println!(
            "phosphor-vfd-mcp: MCP server (stdio) for Phosphor VFD panel modules.\n\
             Add it to your MCP client as a stdio server with this binary as the command.\n\
             Config folder: {}",
            vfd_mcp::config_dir().display()
        );
        return;
    }
    let ctx = Ctx::from_env();
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(Value::Array(batch)) => {
                let r: Vec<Value> = batch.into_iter().filter_map(|m| handle(&ctx, m)).collect();
                (!r.is_empty()).then_some(Value::Array(r))
            }
            Ok(msg) => handle(&ctx, msg),
            Err(e) => Some(json!({"jsonrpc":"2.0","id":null,
                "error":{"code":-32700,"message":format!("parse error: {e}")}})),
        };
        if let Some(r) = reply {
            let _ = writeln!(out, "{r}");
            let _ = out.flush();
        }
    }
}

fn handle(ctx: &Ctx, msg: Value) -> Option<Value> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    // Notifications (no id) never get an answer.
    let id = id?;
    let result: Result<Value, (i64, String)> = match method {
        "initialize" => {
            let asked = params
                .get("protocolVersion")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let version = PROTOCOLS
                .iter()
                .find(|p| **p == asked)
                .copied()
                .unwrap_or(PROTOCOLS[1]);
            Ok(json!({
                "protocolVersion": version,
                "capabilities": {"tools": {}, "prompts": {}},
                "serverInfo": {"name": "phosphor-vfd", "title": "Phosphor VFD", "version": env!("CARGO_PKG_VERSION")},
                "instructions": tools::INSTRUCTIONS,
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tools::list()})),
        "tools/call" => {
            let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            Ok(tools::call(ctx, name, &args))
        }
        "prompts/list" => Ok(json!({"prompts": tools::prompts()})),
        "prompts/get" => {
            let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            tools::prompt(name, &args).ok_or((-32602, format!("unknown prompt {name:?}")))
        }
        "resources/list" => Ok(json!({"resources": []})),
        "resources/templates/list" => Ok(json!({"resourceTemplates": []})),
        other => Err((-32601, format!("method not found: {other}"))),
    };
    Some(match result {
        Ok(r) => json!({"jsonrpc":"2.0","id":id,"result":r}),
        Err((code, message)) => {
            json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
        }
    })
}
