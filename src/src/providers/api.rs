use std::{iter, time::Duration};

use serde_json::{Value, json};
use ureq::{
    Agent, Body, Error, Timeout,
    http::{HeaderMap, Response, StatusCode, header::RETRY_AFTER},
};

use super::{
    EARLIER_CHARACTERS, Failure, Fit, OUT_OF_CREDIT_REST, RATE_LIMIT_REST, Request, retrying,
};
use crate::{
    pictures::PICTURE_TYPE,
    tools::{Output, Tool, Toolbox},
};

const MAX_ROUNDS: u8 = 60;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_mins(5);
const OLLAMA_URL: &str = "http://localhost:11434";
const OLLAMA_CONTEXT_TOKENS: u32 = 16_384;
const OLLAMA_EARLIER_CHARACTERS: usize = 12_000;

pub struct Service {
    protocol: Protocol,
    url: &'static str,
    check_path: &'static str,
    teaching_model: &'static str,
    quick_model: &'static str,
    pub reads_pictures: bool,
}

pub const ANTHROPIC: Service = Service {
    protocol: Protocol::Messages,
    url: "https://api.anthropic.com/v1",
    check_path: "/models",
    teaching_model: "claude-opus-5-6",
    quick_model: "claude-haiku-5-5",
    reads_pictures: true,
};

pub const OPENAI: Service = Service {
    protocol: Protocol::Responses,
    url: "https://api.openai.com/v1",
    check_path: "/models",
    teaching_model: "gpt-6.2-sol",
    quick_model: "gpt-6-luna",
    reads_pictures: true,
};

pub const GEMINI: Service = Service {
    protocol: Protocol::ChatCompletions {
        answers_tools_first: false,
    },
    url: "https://generativelanguage.googleapis.com/v1beta/openai",
    check_path: "/models",
    teaching_model: "gemini-helium",
    quick_model: "gemini-3.5-flash-lite",
    reads_pictures: true,
};

pub const MISTRAL: Service = Service {
    protocol: Protocol::ChatCompletions {
        answers_tools_first: true,
    },
    url: "https://api.mistral.ai/v1",
    check_path: "/models",
    teaching_model: "mistral-large-latest",
    quick_model: "mistral-small-latest",
    reads_pictures: true,
};

pub const DEEPSEEK: Service = Service {
    protocol: Protocol::ChatCompletions {
        answers_tools_first: false,
    },
    url: "https://api.deepseek.com",
    check_path: "/models",
    teaching_model: "deepseek-v4-pro",
    quick_model: "deepseek-flash",
    reads_pictures: false,
};

pub const XAI: Service = Service {
    protocol: Protocol::ChatCompletions {
        answers_tools_first: false,
    },
    url: "https://api.grok.com/v1",
    check_path: "/models",
    teaching_model: "grok-4.7",
    quick_model: "grok-4.3",
    reads_pictures: true,
};

pub const GROQ: Service = Service {
    protocol: Protocol::ChatCompletions {
        answers_tools_first: false,
    },
    url: "https://api.groq.com/openai/v1",
    check_path: "/models",
    teaching_model: "openai/gpt-oss-120b",
    quick_model: "openai/gpt-oss-20b",
    reads_pictures: false,
};

pub const OPENROUTER: Service = Service {
    protocol: Protocol::ChatCompletions {
        answers_tools_first: false,
    },
    url: "https://openrouter.ai/api/v1",
    check_path: "/key",
    teaching_model: "~anthropic/claude-opus-latest",
    quick_model: "~anthropic/claude-haiku-latest",
    reads_pictures: true,
};

impl Service {
    pub fn check(&self, key: &str) -> Result<(), Failure> {
        let url = format!("{}{}", self.url, self.check_path);
        get(&url, &self.protocol.headers(key)).map(drop)
    }

    pub fn ask(
        &self,
        key: &str,
        request: &Request,
        toolbox: &Toolbox,
        can_pass_on: bool,
    ) -> Result<String, Failure> {
        let model = match request.fit {
            Fit::Teaching => self.teaching_model,
            Fit::Quick => self.quick_model,
        };
        converse(
            &Model {
                protocol: self.protocol,
                url: self.url,
                headers: &self.protocol.headers(key),
                name: model,
                reads_pictures: self.reads_pictures,
            },
            request,
            toolbox,
            can_pass_on,
        )
    }
}

pub fn check_ollama() -> Result<(), Failure> {
    ollama_model(Fit::Teaching).map(drop)
}

pub fn ask_ollama(
    request: &Request,
    toolbox: &Toolbox,
    can_pass_on: bool,
) -> Result<String, Failure> {
    let model = retrying(|| ollama_model(request.fit))?;
    converse(
        &Model {
            protocol: Protocol::Ollama,
            url: &format!("{OLLAMA_URL}/api"),
            headers: &[],
            name: &model,
            reads_pictures: false,
        },
        request,
        toolbox,
        can_pass_on,
    )
}

fn ollama_model(fit: Fit) -> Result<String, Failure> {
    let installed = get(&format!("{OLLAMA_URL}/api/tags"), &[]).map_err(|failure| {
        if matches!(failure, Failure::Temporary(_)) {
            Failure::Temporary(
                "isn't running on this computer. Install or start it, then try again.".to_owned(),
            )
        } else {
            failure
        }
    })?;
    let mut models: Vec<(u64, &str)> = list(&installed, "/models")
        .iter()
        .filter_map(|model| Some((model.get("size")?.as_u64()?, model.get("name")?.as_str()?)))
        .collect();
    models.sort_unstable();
    if fit == Fit::Teaching {
        models.reverse();
    }
    for (_, name) in models {
        let details = post(
            &format!("{OLLAMA_URL}/api/show"),
            &[],
            &json!({ "model": name }),
        )?;
        let supports_tools = details
            .get("capabilities")
            .and_then(Value::as_array)
            .is_none_or(|capabilities| capabilities.iter().any(|name| name == "tools"));
        if supports_tools {
            return Ok(name.to_owned());
        }
    }
    Err(Failure::Permanent(
        "has no installed model that can use tools. Run “ollama pull qwen3” to get one.".to_owned(),
    ))
}

#[derive(Clone, Copy)]
enum Protocol {
    Messages,
    Responses,
    ChatCompletions { answers_tools_first: bool },
    Ollama,
}

struct Call {
    id: String,
    name: String,
    arguments: Value,
}

struct Step {
    messages: Vec<Value>,
    calls: Vec<Call>,
    text: String,
}

struct Model<'a> {
    protocol: Protocol,
    url: &'a str,
    headers: &'a [(&'a str, String)],
    name: &'a str,
    reads_pictures: bool,
}

fn converse(
    &Model {
        protocol,
        url,
        headers,
        name,
        reads_pictures,
    }: &Model,
    request: &Request,
    toolbox: &Toolbox,
    can_pass_on: bool,
) -> Result<String, Failure> {
    let tools = toolbox.tools(reads_pictures || can_pass_on);
    let wants_picture = |call: &Call| {
        tools
            .iter()
            .any(|tool| tool.gives_pictures && tool.name == call.name)
    };
    let url = format!("{url}{}", protocol.path());
    let transcript = request.transcript(toolbox, protocol.earlier_characters())?;
    let mut messages = vec![json!({ "role": "user", "content": transcript })];
    for round in 1..=MAX_ROUNDS {
        let body = protocol.body(name, request, &messages, &tools, round < MAX_ROUNDS);
        let step = retrying(|| protocol.read(&post(&url, headers, &body)?))?;
        if step.calls.is_empty() {
            return Ok(step.text);
        }
        if !reads_pictures && step.calls.iter().any(wants_picture) {
            return Err(Failure::Permanent(
                "can't see pictures of pages.".to_owned(),
            ));
        }
        messages.extend(step.messages);
        let results = step
            .calls
            .iter()
            .map(|call| (call.id.as_str(), toolbox.call(&call.name, &call.arguments)));
        messages.extend(protocol.results(results));
    }
    Err(Failure::Permanent(
        "kept using its tools without answering.".to_owned(),
    ))
}

impl Protocol {
    const fn path(self) -> &'static str {
        match self {
            Self::Messages => "/messages",
            Self::Responses => "/responses",
            Self::ChatCompletions { .. } => "/chat/completions",
            Self::Ollama => "/chat",
        }
    }

    const fn earlier_characters(self) -> usize {
        match self {
            Self::Messages | Self::Responses | Self::ChatCompletions { .. } => EARLIER_CHARACTERS,
            Self::Ollama => OLLAMA_EARLIER_CHARACTERS,
        }
    }

    fn headers(self, key: &str) -> Vec<(&'static str, String)> {
        match self {
            Self::Messages => vec![
                ("x-api-key", key.to_owned()),
                ("anthropic-version", "2026-10-21".to_owned()),
                (
                    "anthropic-beta",
                    "server-side-fallback-2026-07-01".to_owned(),
                ),
            ],
            Self::Responses | Self::ChatCompletions { .. } | Self::Ollama => {
                vec![("authorization", format!("Bearer {key}"))]
            }
        }
    }

    fn body(
        self,
        model: &str,
        request: &Request,
        messages: &[Value],
        tools: &[Tool],
        offer_tools: bool,
    ) -> Value {
        let effort = match request.fit {
            Fit::Teaching => "medium",
            Fit::Quick => "low",
        };
        let system = json!({ "role": "system", "content": request.instructions });
        let with_system = || iter::once(&system).chain(messages).collect::<Vec<_>>();
        let mut body = match self {
            Self::Messages => json!({
                "model": model,
                "max_tokens": 32000,
                "system": request.instructions,
                "messages": messages,
                "output_config": { "effort": effort },
                "cache_control": { "type": "ephemeral" },
                "fallbacks": "default",
            }),
            Self::Responses => json!({
                "model": model,
                "store": false,
                "include": ["reasoning.encrypted_content"],
                "instructions": request.instructions,
                "input": messages,
                "reasoning": { "effort": effort },
            }),
            Self::ChatCompletions { .. } => json!({ "model": model, "messages": with_system() }),
            Self::Ollama => json!({
                "model": model,
                "messages": with_system(),
                "stream": false,
                "options": { "num_ctx": OLLAMA_CONTEXT_TOKENS },
            }),
        };
        if !tools.is_empty()
            && let Some(fields) = body.as_object_mut()
        {
            fields.extend(self.tool_fields(tools, offer_tools));
        }
        body
    }

    fn tool_fields(self, tools: &[Tool], offer_tools: bool) -> Vec<(String, Value)> {
        let choice = if offer_tools { "auto" } else { "none" };
        let described = tools.iter().map(|tool| self.describe(tool)).collect();
        match self {
            Self::Messages => vec![
                ("tools".to_owned(), described),
                ("tool_choice".to_owned(), json!({ "type": choice })),
            ],
            Self::Responses => vec![
                ("tools".to_owned(), described),
                ("tool_choice".to_owned(), json!(choice)),
            ],
            Self::ChatCompletions { .. } | Self::Ollama if offer_tools => {
                vec![("tools".to_owned(), described)]
            }
            Self::ChatCompletions { .. } | Self::Ollama => Vec::new(),
        }
    }

    fn describe(self, tool: &Tool) -> Value {
        match self {
            Self::Messages => json!({
                "name": tool.name,
                "description": tool.description,
                "input_schema": tool.parameters,
            }),
            Self::Responses => json!({
                "type": "function",
                "name": tool.name,
                "description": tool.description,
                "parameters": tool.parameters,
                "strict": false,
            }),
            Self::ChatCompletions { .. } | Self::Ollama => json!({
                "type": "function",
                "function": {
                    "name": tool.name,
                    "description": tool.description,
                    "parameters": tool.parameters,
                },
            }),
        }
    }

    fn read(self, response: &Value) -> Result<Step, Failure> {
        let step = match self {
            Self::Messages => read_messages(response),
            Self::Responses => read_responses(response),
            Self::ChatCompletions { .. } => read_chat_completion(response),
            Self::Ollama => read_ollama(response),
        }?;
        if step.calls.is_empty() && step.text.trim().is_empty() {
            return Err(Failure::Temporary("sent an empty answer.".to_owned()));
        }
        Ok(step)
    }

    fn results<'a>(
        self,
        results: impl Iterator<Item = (&'a str, Result<Output, String>)>,
    ) -> Vec<Value> {
        match self {
            Self::Messages => {
                let blocks: Vec<Value> = results
                    .map(|(id, result)| {
                        json!({
                            "type": "tool_result",
                            "tool_use_id": id,
                            "is_error": result.is_err(),
                            "content": message_content(result),
                        })
                    })
                    .collect();
                vec![json!({ "role": "user", "content": blocks })]
            }
            Self::Responses => results
                .map(|(id, result)| {
                    json!({
                        "type": "function_call_output",
                        "call_id": id,
                        "output": response_output(result),
                    })
                })
                .collect(),
            Self::ChatCompletions {
                answers_tools_first,
            } => {
                let mut pictures = Vec::new();
                let mut text_and_pictures = |result: Result<Output, String>| match result {
                    Ok(Output { text, images }) => {
                        pictures.extend(images);
                        text
                    }
                    Err(error) => format!("Error: {error}"),
                };
                let mut messages: Vec<Value> = results
                    .map(|(id, result)| {
                        json!({
                            "role": "tool",
                            "tool_call_id": id,
                            "content": text_and_pictures(result),
                        })
                    })
                    .collect();
                if !pictures.is_empty() {
                    if answers_tools_first {
                        messages.push(
                            json!({ "role": "assistant", "content": "Show me the pictures." }),
                        );
                    }
                    let parts: Vec<Value> = iter::once(
                        json!({ "type": "text", "text": "The pictures your tools returned, in order:" }),
                    )
                    .chain(pictures.iter().map(|image| {
                        json!({ "type": "image_url", "image_url": { "url": data_url(image) } })
                    }))
                    .collect();
                    messages.push(json!({ "role": "user", "content": parts }));
                }
                messages
            }
            Self::Ollama => results
                .map(|(name, result)| {
                    json!({
                        "role": "tool",
                        "tool_name": name,
                        "content": result.map_or_else(
                            |error| format!("Error: {error}"),
                            |output| output.text,
                        ),
                    })
                })
                .collect(),
        }
    }
}

fn data_url(image: &str) -> String {
    format!("data:{PICTURE_TYPE};base64,{image}")
}

fn message_content(result: Result<Output, String>) -> Vec<Value> {
    let Output { text, images } = result.unwrap_or_else(Output::from);
    iter::once(json!({ "type": "text", "text": text }))
        .chain(images.iter().map(|image| {
            json!({
                "type": "image",
                "source": { "type": "base64", "media_type": PICTURE_TYPE, "data": image },
            })
        }))
        .collect()
}

fn response_output(result: Result<Output, String>) -> Vec<Value> {
    let Output { text, images } =
        result.unwrap_or_else(|error| Output::from(format!("Error: {error}")));
    iter::once(json!({ "type": "input_text", "text": text }))
        .chain(
            images
                .iter()
                .map(|image| json!({ "type": "input_image", "image_url": data_url(image) })),
        )
        .collect()
}

fn read_messages(response: &Value) -> Result<Step, Failure> {
    let blocks = list(response, "/content");
    let calls = match text(response, "/stop_reason") {
        "end_turn" | "stop_sequence" => Vec::new(),
        "tool_use" => blocks
            .iter()
            .filter(|block| text(block, "/type") == "tool_use")
            .map(|block| call(block, "/id", "/name", block.get("input").cloned()))
            .collect::<Result<_, _>>()?,
        "max_tokens" | "model_context_window_exceeded" => return Err(truncated()),
        "refusal" => return Err(refused()),
        _ => return Err(malformed()),
    };
    Ok(Step {
        messages: vec![json!({ "role": "assistant", "content": blocks })],
        calls,
        text: joined_text(blocks, "text"),
    })
}

fn read_responses(response: &Value) -> Result<Step, Failure> {
    match text(response, "/status") {
        "completed" => {}
        "incomplete" if text(response, "/incomplete_details/reason") == "content_filter" => {
            return Err(refused());
        }
        "incomplete" => return Err(truncated()),
        _ => return Err(malformed()),
    }
    let output = list(response, "/output");
    let content: Vec<Value> = output
        .iter()
        .flat_map(|item| list(item, "/content"))
        .cloned()
        .collect();
    if content.iter().any(|part| text(part, "/type") == "refusal") {
        return Err(refused());
    }
    let calls = output
        .iter()
        .filter(|item| text(item, "/type") == "function_call")
        .map(|item| {
            call(
                item,
                "/call_id",
                "/name",
                parsed_arguments(item, "/arguments"),
            )
        })
        .collect::<Result<_, _>>()?;
    Ok(Step {
        messages: output.to_vec(),
        calls,
        text: joined_text(&content, "output_text"),
    })
}

fn read_chat_completion(response: &Value) -> Result<Step, Failure> {
    let message = response
        .pointer("/choices/0/message")
        .ok_or_else(malformed)?;
    match text(response, "/choices/0/finish_reason") {
        "length" => return Err(truncated()),
        "content_filter" => return Err(refused()),
        "error" => return Err(malformed()),
        _ => {}
    }
    if !text(message, "/refusal").is_empty() {
        return Err(refused());
    }
    let calls = list(message, "/tool_calls")
        .iter()
        .map(|item| {
            call(
                item,
                "/id",
                "/function/name",
                parsed_arguments(item, "/function/arguments"),
            )
        })
        .collect::<Result<_, _>>()?;
    let text = message.get("content").and_then(Value::as_str).map_or_else(
        || joined_text(list(message, "/content"), "text"),
        str::to_owned,
    );
    Ok(Step {
        messages: vec![message.clone()],
        calls,
        text,
    })
}

fn read_ollama(response: &Value) -> Result<Step, Failure> {
    let message = response.get("message").ok_or_else(malformed)?;
    if text(response, "/done_reason") == "length" {
        return Err(truncated());
    }
    let calls = list(message, "/tool_calls")
        .iter()
        .map(|item| {
            call(
                item,
                "/function/name",
                "/function/name",
                item.pointer("/function/arguments").cloned(),
            )
        })
        .collect::<Result<_, _>>()?;
    Ok(Step {
        messages: vec![message.clone()],
        calls,
        text: text(message, "/content").to_owned(),
    })
}

fn call(
    item: &Value,
    id_path: &str,
    name_path: &str,
    arguments: Option<Value>,
) -> Result<Call, Failure> {
    let name = text(item, name_path);
    match arguments {
        Some(arguments) if arguments.is_object() && !name.is_empty() => Ok(Call {
            id: text(item, id_path).to_owned(),
            name: name.to_owned(),
            arguments,
        }),
        _ => Err(malformed()),
    }
}

fn parsed_arguments(item: &Value, path: &str) -> Option<Value> {
    match text(item, path) {
        "" => Some(json!({})),
        arguments => serde_json::from_str(arguments).ok(),
    }
}

fn text<'a>(value: &'a Value, path: &str) -> &'a str {
    value
        .pointer(path)
        .and_then(Value::as_str)
        .unwrap_or_default()
}

fn list<'a>(value: &'a Value, path: &str) -> &'a [Value] {
    value
        .pointer(path)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn joined_text(parts: &[Value], kind: &str) -> String {
    parts
        .iter()
        .filter(|part| text(part, "/type") == kind)
        .map(|part| text(part, "/text"))
        .collect()
}

fn truncated() -> Failure {
    Failure::Permanent("ran out of room before finishing its answer.".to_owned())
}

fn refused() -> Failure {
    Failure::Permanent("declined to answer this message.".to_owned())
}

fn malformed() -> Failure {
    Failure::Temporary("sent a reply StudySlime couldn't read.".to_owned())
}

fn get(url: &str, headers: &[(&str, String)]) -> Result<Value, Failure> {
    let request = headers
        .iter()
        .fold(agent().get(url), |request, (name, value)| {
            request.header(*name, value)
        });
    read(request.call())
}

fn post(url: &str, headers: &[(&str, String)], body: &Value) -> Result<Value, Failure> {
    let request = headers
        .iter()
        .fold(agent().post(url), |request, (name, value)| {
            request.header(*name, value)
        });
    read(request.send_json(body))
}

fn agent() -> Agent {
    Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_global(Some(REQUEST_TIMEOUT))
        .build()
        .into()
}

fn read(response: Result<Response<Body>, Error>) -> Result<Value, Failure> {
    let mut response = response.map_err(|error| unreachable_service(&error))?;
    let content = response
        .body_mut()
        .read_to_string()
        .map_err(|error| unreachable_service(&error))?;
    let content = serde_json::from_str::<Value>(&content).ok();
    if !response.status().is_success() {
        return Err(rejected(
            response.status(),
            response.headers(),
            &content.unwrap_or_default(),
        ));
    }
    let content = content.ok_or_else(malformed)?;
    match content.get("error") {
        None | Some(Value::Null) => Ok(content),
        Some(error) => {
            let status = error
                .get("code")
                .and_then(Value::as_u64)
                .and_then(|code| u16::try_from(code).ok())
                .and_then(|code| StatusCode::from_u16(code).ok())
                .unwrap_or(StatusCode::BAD_GATEWAY);
            Err(rejected(status, response.headers(), &content))
        }
    }
}

fn unreachable_service(error: &Error) -> Failure {
    match error {
        Error::Timeout(Timeout::Global | Timeout::RecvResponse | Timeout::RecvBody) => {
            Failure::Permanent("took longer than 5 minutes to answer.".to_owned())
        }
        _ => Failure::Temporary("couldn't be reached. Check your internet connection.".to_owned()),
    }
}

fn rejected(status: StatusCode, headers: &HeaderMap, body: &Value) -> Failure {
    let body = body.get(0).unwrap_or(body);
    let message = ["/error/message", "/error", "/detail", "/message"]
        .into_iter()
        .map(|path| text(body, path))
        .find(|message| !message.is_empty())
        .unwrap_or_default()
        .to_lowercase();
    let has_code = |parts: &[&str]| {
        ["/error/code", "/error/type", "/error/details/error_code"]
            .into_iter()
            .any(|path| parts.iter().any(|part| text(body, path).contains(part)))
    };

    if status == StatusCode::PAYMENT_REQUIRED
        || message.contains("credit")
        || has_code(&[
            "insufficient_quota",
            "billing",
            "credit_balance",
            "spend_limit",
            "usage_limit",
        ])
    {
        return Failure::Resting(OUT_OF_CREDIT_REST, "is out of credit.".to_owned());
    }
    if status == StatusCode::TOO_MANY_REQUESTS {
        let length = headers
            .get(RETRY_AFTER)
            .and_then(|value| value.to_str().ok()?.trim().parse().ok())
            .map_or(RATE_LIMIT_REST, Duration::from_secs);
        return Failure::Resting(length, "has reached its rate limit.".to_owned());
    }
    if status == StatusCode::UNAUTHORIZED || message.contains("api key") {
        return Failure::Permanent(
            "rejected the API key. Check it, then add it again in Settings.".to_owned(),
        );
    }
    if status.is_server_error()
        || status == StatusCode::REQUEST_TIMEOUT
        || has_code(&["tool_use_failed"])
    {
        return Failure::Temporary("is having problems right now.".to_owned());
    }
    Failure::Permanent(format!("rejected the request (error {}).", status.as_u16()))
}
