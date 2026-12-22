use std::{
    io::{self, BufRead, Write},
    iter,
};

use serde_json::{Value, json};

use crate::{
    pictures::PICTURE_TYPE,
    tools::{Output, Toolbox},
};

const PROTOCOL_VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

pub fn serve(toolbox: &Toolbox) -> io::Result<()> {
    let mut output = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(response) = respond(&line, toolbox) {
            writeln!(output, "{response}")?;
            output.flush()?;
        }
    }
    Ok(())
}

fn respond(line: &str, toolbox: &Toolbox) -> Option<Value> {
    let Ok(message) = serde_json::from_str::<Value>(line) else {
        return Some(failed(
            &Value::Null,
            -32700,
            "The message is not valid JSON.",
        ));
    };
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        return Some(failed(&Value::Null, -32600, "The message has no method."));
    };
    let id = message.get("id")?;
    let parameters = message.get("params").unwrap_or(&Value::Null);
    let result = match method {
        "initialize" => {
            let requested = parameters.get("protocolVersion").and_then(Value::as_str);
            let version = PROTOCOL_VERSIONS
                .into_iter()
                .find(|version| Some(*version) == requested)
                .unwrap_or("2025-11-25");
            json!({
                "protocolVersion": version,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "StudySlime", "version": env!("CARGO_PKG_VERSION") },
            })
        }
        "ping" => json!({}),
        "tools/list" => {
            let tools: Vec<Value> = toolbox
                .tools(true)
                .into_iter()
                .map(|tool| {
                    json!({
                        "name": tool.name,
                        "description": tool.description,
                        "inputSchema": tool.parameters,
                    })
                })
                .collect();
            json!({ "tools": tools })
        }
        "tools/call" => {
            let Some(name) = parameters.get("name").and_then(Value::as_str) else {
                return Some(failed(id, -32602, "The tool call has no tool name."));
            };
            let arguments = parameters
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let result = toolbox.call(name, &arguments);
            let is_error = result.is_err();
            let Output { text, images } = result.unwrap_or_else(Output::from);
            let content: Vec<Value> = iter::once(json!({ "type": "text", "text": text }))
                .chain(images.iter().map(
                    |image| json!({ "type": "image", "data": image, "mimeType": PICTURE_TYPE }),
                ))
                .collect();
            json!({ "isError": is_error, "content": content })
        }
        _ => return Some(failed(id, -32601, "StudySlime has no such method.")),
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

fn failed(id: &Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}
