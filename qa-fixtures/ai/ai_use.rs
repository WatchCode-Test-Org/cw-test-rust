// AI usage planted on purpose: see expected-findings.json. Nothing here runs.
use async_openai::types::{CreateChatCompletionRequestArgs, CreateEmbeddingRequestArgs};
use async_openai::Client;
use hf_hub::api::sync::Api;
use ollama_rs::generation::completion::request::GenerationRequest;
use ollama_rs::Ollama;

// We compared gpt-4-turbo last year and dropped it (a comment is not usage).
pub const PRINTER_MODEL: &str = "LaserJet-4000";

pub async fn chat() {
    let client = Client::new();
    let request = CreateChatCompletionRequestArgs::default().model("gpt-4o-mini").build().unwrap();
    client.chat().create(request).await.unwrap();
    let e = CreateEmbeddingRequestArgs::default().model("text-embedding-3-small").input("hello").build().unwrap();
    client.embeddings().create(e).await.unwrap();
}

pub async fn local() {
    let ollama = Ollama::new("http://localhost".to_string(), 11434);
    ollama.generate(GenerationRequest::new("llama3.1:8b".to_string(), "hello")).await.unwrap();
}

pub fn weights() {
    let api = Api::new().unwrap();
    api.model("sentence-transformers/all-MiniLM-L6-v2".to_string()).get("model.safetensors").unwrap();
}

pub async fn claude() {
    let body = serde_json::json!({ "model": "claude-sonnet-4-5", "max_tokens": 256 });
    reqwest::Client::new().post("https://api.anthropic.com/v1/messages").json(&body).send().await.unwrap();
}
