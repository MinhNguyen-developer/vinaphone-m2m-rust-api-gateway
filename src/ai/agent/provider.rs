//! OpenAI Responses via Rig. The application decides which tools may run.
use super::{AppState, Emitter, TOOLS, cap_text, model_error};
use crate::error::ApiResult;
use futures_util::StreamExt;
use rig::{
    completion::{CompletionRequest, Message},
    driver::{Exchange, Model, Opened, Opening, Transport},
    error::ProviderError,
    http_client::framing::SseFramer,
    providers::openai::{
        OpenAIConfig,
        extension::{Include, OpenAiOptions, OpenAiResponsesOptions},
        responses_api::wire::Responses,
    },
    wire::{Body, Encoded, WireFrame},
};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
};

// Some compatible providers return a single JSON document to a streaming request.
// Both formats share the existing gateway response budget and HTTP client.
const RESPONSE_BYTES: usize = 2 * 1024 * 1024;
const FRAME_BYTES: usize = 1024 * 1024;

#[derive(Clone)]
struct GatewayTransport {
    http: reqwest::Client,
    emitter: Option<Emitter>,
    completed: Arc<OnceLock<CompletedTurn>>,
}

struct CompletedTurn {
    text: String,
    // Only used when the terminal response omits its output items. Rig's
    // native item may then contain only the initial, empty arguments string.
    arguments: HashMap<String, String>,
}

#[derive(Default)]
struct StreamedCall {
    id: Option<String>,
    arguments: String,
}

// LangChain exposes only output_text to the SIM UI. Rig also presents refusal
// blocks as text, so project public text from the original Responses events.
struct TurnStream {
    calls: HashMap<u64, StreamedCall>,
    text: String,
    remaining: usize,
    emitter: Option<Emitter>,
}

impl TurnStream {
    fn event(
        &mut self,
        event: &Value,
        completed: &OnceLock<CompletedTurn>,
    ) -> Result<(), &'static str> {
        let index = event["output_index"].as_u64().unwrap_or(0);
        match event["type"].as_str() {
            Some("response.output_text.delta") => {
                if let Some(delta) = event["delta"].as_str() {
                    self.append(delta);
                }
            }
            Some("response.output_item.added" | "response.output_item.done")
                if event["item"]["type"] == "function_call" =>
            {
                let item = &event["item"];
                let call = self.calls.entry(index).or_default();
                call.id = item["call_id"].as_str().map(str::to_owned);
                if let Some(full) = item["arguments"].as_str().filter(|s| !s.is_empty()) {
                    call.arguments = full.to_owned();
                }
            }
            Some("response.function_call_arguments.delta") => {
                if let Some(delta) = event["delta"].as_str() {
                    self.calls
                        .entry(index)
                        .or_default()
                        .arguments
                        .push_str(delta);
                }
            }
            Some("response.function_call_arguments.done") => {
                if let Some(full) = event["arguments"].as_str() {
                    self.calls.entry(index).or_default().arguments = full.to_owned();
                }
            }
            Some("response.completed") => return self.complete(&event["response"], completed),
            Some("response.failed" | "response.incomplete" | "error") | None => {
                return Err("OpenAI response did not complete");
            }
            _ => {}
        }
        Ok(())
    }

    fn append(&mut self, delta: &str) {
        let part = cap_text(delta, self.remaining);
        if part.is_empty() {
            return;
        }
        self.remaining -= part.encode_utf16().count();
        self.text.push_str(part);
        if let Some(emit) = &self.emitter {
            emit.emit(json!({"type":"text", "text":part}));
        }
    }

    fn complete(
        &mut self,
        response: &Value,
        completed: &OnceLock<CompletedTurn>,
    ) -> Result<(), &'static str> {
        if response["status"] != "completed" {
            return Err("OpenAI response did not complete");
        }
        if self.text.is_empty() {
            for part in response["output"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|item| item["type"] == "message")
                .flat_map(|item| item["content"].as_array().into_iter().flatten())
                .filter(|part| part["type"] == "output_text")
            {
                if let Some(text) = part["text"].as_str() {
                    self.append(text);
                }
            }
        }
        let mut arguments = HashMap::new();
        if response["output"].as_array().is_none_or(Vec::is_empty) {
            for (_, call) in self.calls.drain() {
                if !call.arguments.is_empty()
                    && let Some(id) = call.id
                {
                    arguments.insert(id, call.arguments);
                }
            }
        }
        completed
            .set(CompletedTurn {
                text: std::mem::take(&mut self.text),
                arguments,
            })
            .map_err(|_| "Duplicate OpenAI terminal response")
    }
}

fn invalid_reply() -> ProviderError {
    ProviderError::Response("Invalid OpenAI Responses reply".into())
}

impl Transport<Responses> for GatewayTransport {
    fn send(&self, encoded: Encoded, _: Exchange) -> Opening<WireFrame> {
        let client = self.http.clone();
        let completed = self.completed.clone();
        let mut turn = TurnStream {
            calls: HashMap::new(),
            text: String::new(),
            remaining: 6000,
            emitter: self.emitter.clone(),
        };
        Opening::new(async move {
            let (parts, body) = encoded.request.into_parts();
            let Body::Bytes(body) = body else {
                return Err(invalid_reply());
            };
            let response = client
                .request(parts.method, parts.uri.to_string())
                .headers(parts.headers)
                .body(body)
                .send()
                .await
                .map_err(|_| invalid_reply())?;
            if !response.status().is_success() {
                return Err(invalid_reply());
            }
            let json_body = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|header| header.to_str().ok())
                .is_some_and(|kind| {
                    kind.split(';')
                        .next()
                        .is_some_and(|t| t.trim().eq_ignore_ascii_case("application/json"))
                });
            let mut bytes = response.bytes_stream();
            let frames = async_stream::try_stream! {
                let mut framer = SseFramer::with_limit(FRAME_BYTES);
                let mut document = Vec::new();
                let mut size = 0;
                while let Some(chunk) = bytes.next().await {
                    let chunk = chunk.map_err(|_| invalid_reply())?;
                    size += chunk.len();
                    if size > RESPONSE_BYTES {
                        Err(invalid_reply())?;
                    }
                    if json_body {
                        document.extend_from_slice(&chunk);
                        continue;
                    }
                    for event in framer.push(&chunk) {
                        let data = event.map_err(|_| invalid_reply())?.data;
                        if data.trim().is_empty() || data == "[DONE]" {
                            continue;
                        }
                        let value: Value = serde_json::from_str(&data).map_err(|_| invalid_reply())?;
                        turn.event(&value, &completed).map_err(|reason| ProviderError::Response(reason.into()))?;
                        yield WireFrame::Text(data);
                    }
                }
                if json_body {
                    let value: Value = serde_json::from_slice(&document).map_err(|_| invalid_reply())?;
                    turn.complete(&value, &completed).map_err(|reason| ProviderError::Response(reason.into()))?;
                    yield WireFrame::Bytes(document);
                }
            };
            Ok(Opened::new(frames))
        })
    }
}

pub(super) struct ModelOutput {
    pub(super) text: String,
    pub(super) output: Vec<Value>,
    pub(super) input_tokens: u64,
    pub(super) output_tokens: u64,
}

pub(super) async fn model(
    state: &AppState,
    instructions: &str,
    input: &[Value],
    emit: Option<&Emitter>,
) -> ApiResult<ModelOutput> {
    let config = OpenAIConfig::new(state.config.openai_api_key.clone())
        .with_base_url(state.config.openai_base_url.trim_end_matches('/'));
    let wire = Responses::new(config, &state.config.openai_model)
        .with_tools(TOOLS.iter().cloned())
        .with_store(false);
    let completed = Arc::new(OnceLock::new());
    let transport = GatewayTransport {
        http: state.http.clone(),
        emitter: emit.cloned(),
        completed: completed.clone(),
    };
    let model = Model::new(wire, transport);
    // Native history includes encrypted reasoning and the original provider call IDs.
    let options = OpenAiResponsesOptions::default()
        .input(input.iter().cloned())
        .include([Include::ReasoningEncryptedContent]);
    let request = CompletionRequest::new(Message::system(instructions))
        .max_tokens(2000)
        .provider_option(OpenAiOptions::new().responses(options));
    let response = model
        .stream(request)
        .map_err(|_| model_error())?
        .finish()
        .await
        .map_err(|_| model_error())?;
    let completed = completed.get().ok_or_else(model_error)?;
    let mut output = response.raw["output"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    if output.len() > 32 {
        return Err(model_error());
    }
    for item in &mut output {
        if item["type"] == "function_call"
            && let Some(args) = item["call_id"]
                .as_str()
                .and_then(|id| completed.arguments.get(id))
        {
            item["arguments"] = json!(args);
        }
    }
    Ok(ModelOutput {
        text: completed.text.clone(),
        output,
        input_tokens: response.usage.input_tokens.unwrap_or(0),
        output_tokens: response.usage.output_tokens.unwrap_or(0),
    })
}

#[cfg(test)]
mod tests;
