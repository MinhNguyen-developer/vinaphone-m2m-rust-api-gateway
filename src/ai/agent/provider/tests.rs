//! Contract tests against an HTTP fixture. These run without OpenAI or a database.
use super::*;
use crate::config::Config;
use axum::{Json, Router, http::StatusCode, routing::post};
use sqlx::postgres::PgPoolOptions;

async fn reply(kind: &'static str, body: String) -> ApiResult<ModelOutput> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let provider = Router::new().route(
        "/v1/responses",
        post(
            move |headers: axum::http::HeaderMap, Json(request): Json<Value>| async move {
                assert_eq!(headers["authorization"], "Bearer local-test-key");
                assert_eq!(request["model"], "fixture");
                assert_eq!(request["instructions"], "Trợ lý SIM");
                assert_eq!(request["stream"], true);
                assert_eq!(request["max_output_tokens"], 2000);
                assert_eq!(request["store"], false);
                assert_eq!(request["include"], json!(["reasoning.encrypted_content"]));
                let tools = request["tools"].as_array().unwrap();
                assert_eq!(
                    tools
                        .iter()
                        .map(|t| t["name"].as_str().unwrap())
                        .collect::<Vec<_>>(),
                    [
                        "search_resources",
                        "query_statistics",
                        "export_columns",
                        "prepare_action"
                    ]
                );
                assert!(tools.iter().all(|t| t["strict"] == false));
                assert!(
                    !tools[1]["parameters"]["required"]
                        .as_array()
                        .unwrap()
                        .contains(&json!("month"))
                );
                assert_eq!(request["input"][0]["content"], "Chào");
                ([("content-type", kind)], body)
            },
        ),
    );
    let server = tokio::spawn(async move { axum::serve(listener, provider).await.unwrap() });
    let config = Config::from_lookup(|k| match k {
        "DATABASE_URL" => Some("postgresql://test@localhost/unused".into()),
        "JWT_SECRET" => Some("fixture".into()),
        "OPENAI_MODEL" => Some("fixture".into()),
        "OPENAI_BASE_URL" => Some(base.clone()),
        "OPENAI_API_KEY" => Some("local-test-key".into()),
        _ => None,
    })
    .unwrap();
    let pool = PgPoolOptions::new()
        .connect_lazy(&config.database_url)
        .unwrap();
    let state = AppState::new(pool, config).unwrap();
    let output = model(
        &state,
        "Trợ lý SIM",
        &[json!({"role":"user","content":"Chào"})],
        None,
    )
    .await;
    server.abort();
    output
}

fn completed() -> Value {
    json!({"id":"resp_test","object":"response","status":"completed","output":[{
        "id":"msg_test","type":"message","role":"assistant","content":[
            {"type":"output_text","text":"Xin chào","annotations":[]}]
    }],"usage":{"input_tokens":10,"output_tokens":5,"total_tokens":15}})
}

#[tokio::test]
async fn completed_stream_accepts_sse_carriage_returns() {
    let event = json!({"type":"response.completed","response":completed()});
    let result = reply(
        "text/event-stream",
        format!("event: response.completed\rdata: {event}\r\r"),
    )
    .await
    .unwrap();
    assert_eq!(result.text, "Xin chào");
    assert_eq!((result.input_tokens, result.output_tokens), (10, 5));
}

#[tokio::test]
async fn reads_completed_json_from_compatible_providers() {
    let result = reply("application/json", completed().to_string())
        .await
        .unwrap();
    assert_eq!(result.text, "Xin chào");
}

#[tokio::test]
async fn a_text_delta_alone_does_not_complete_a_turn() {
    let delta = json!({"type":"response.output_text.delta","delta":"partial"});
    let error = reply(
        "text/event-stream",
        format!("data: {delta}\n\ndata: [DONE]\n\n"),
    )
    .await
    .err()
    .unwrap();
    assert_eq!(error.status, StatusCode::BAD_GATEWAY);
}

#[tokio::test]
async fn rejects_explicitly_unsuccessful_or_inconsistent_terminal_statuses() {
    for (event, status) in [
        ("failed", "failed"),
        ("incomplete", "incomplete"),
        ("completed", "in_progress"),
    ] {
        let event =
            json!({"type":format!("response.{event}"),"response":{"status":status,"output":[]}});
        let error = reply("text/event-stream", format!("data: {event}\n\n"))
            .await
            .err()
            .unwrap();
        assert_eq!(error.status, StatusCode::BAD_GATEWAY);
    }
}

#[tokio::test]
async fn only_public_output_text_reaches_the_assistant_message() {
    let hidden =
        json!({"type":"response.refusal.delta","output_index":0,"delta":"refusal metadata"});
    let reasoning = json!({"type":"response.reasoning_summary_text.delta","output_index":1,"delta":"private summary"});
    let mut terminal = completed();
    terminal["output"][0]["content"] = json!([
        {"type":"refusal","refusal":"refusal metadata"},
        {"type":"output_text","text":"Xin chào","annotations":[]}
    ]);
    let end = json!({"type":"response.completed","response":terminal});
    let result = reply(
        "text/event-stream",
        format!("data: {hidden}\n\ndata: {reasoning}\n\ndata: {end}\n\n"),
    )
    .await
    .unwrap();
    assert_eq!(result.text, "Xin chào");
}

#[tokio::test]
async fn rejects_oversized_sse_frames_and_json_replies() {
    let event = json!({"type":"keepalive","padding":"x".repeat(1024*1024)});
    let end = json!({"type":"response.completed","response":completed()});
    assert_eq!(
        reply(
            "text/event-stream",
            format!("data: {event}\n\ndata: {end}\n\n")
        )
        .await
        .err()
        .unwrap()
        .status,
        StatusCode::BAD_GATEWAY
    );
    let mut doc = completed();
    doc["padding"] = json!("x".repeat(2 * 1024 * 1024));
    assert_eq!(
        reply("application/json", doc.to_string())
            .await
            .err()
            .unwrap()
            .status,
        StatusCode::BAD_GATEWAY
    );
}

#[tokio::test]
async fn final_tool_arguments_override_partial_deltas_on_compatible_streams() {
    let frames = [
        json!({"type":"response.output_item.added","output_index":0,
            "item":{"id":"fc_1","type":"function_call","name":"query_statistics","call_id":"call_1","arguments":""}}),
        json!({"type":"response.function_call_arguments.delta","output_index":0,"delta":"{\"res"}),
        json!({"type":"response.function_call_arguments.done","output_index":0,"arguments":"{\"resource\":\"sims\",\"metric\":\"count\"}"}),
        json!({"type":"response.completed","response":{"id":"resp_1","status":"completed","output":[]}}),
    ];
    let body = frames.iter().map(|e| format!("data: {e}\n\n")).collect();
    let result = reply("text/event-stream", body).await.unwrap();
    assert_eq!(result.output[0]["call_id"], "call_1");
    assert_eq!(
        result.output[0]["arguments"],
        r#"{"resource":"sims","metric":"count"}"#
    );
}

#[tokio::test]
async fn a_tool_call_without_arguments_is_not_an_empty_object() {
    let mut response = completed();
    response["output"] = json!([{"type":"function_call","id":"fc_1","name":"export_columns","call_id":"call_1","arguments":""}]);
    let result = reply("application/json", response.to_string())
        .await
        .unwrap();
    assert_eq!(result.output[0]["arguments"], "");
}
