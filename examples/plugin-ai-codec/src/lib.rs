use aether_plugin_sdk::v05::{Guest, Operation, Provider};
use serde_json::{Value, json};

pub struct Codec;

impl Guest for Codec {
    fn activate() {}
    fn deactivate() {}
    fn transform(
        provider: Provider,
        operation: Operation,
        input: Vec<u8>,
    ) -> Result<Vec<u8>, String> {
        if input.len() > 4 * 1024 * 1024 {
            return Err("AI codec input exceeds 4 MiB".into());
        }
        let value: Value = serde_json::from_slice(&input).map_err(|_| "Invalid AI codec JSON")?;
        let output = match operation {
            Operation::Request => {
                let field = |name| {
                    value
                        .get(name)
                        .and_then(Value::as_str)
                        .ok_or("Missing AI request field")
                };
                let (model, system, user) = (field("model")?, field("system")?, field("user")?);
                if model.trim().is_empty() {
                    return Err("Select a model".into());
                }
                let body = match provider {
                    Provider::Claude => {
                        json!({"model":model,"max_tokens":8192,"system":system,"messages":[{"role":"user","content":user}]})
                    }
                    Provider::Openai => {
                        json!({"model":model,"messages":[{"role":"system","content":system},{"role":"user","content":user}],"temperature":0.2})
                    }
                    Provider::Ollama => {
                        json!({"model":model,"stream":false,"format":"json","messages":[{"role":"system","content":system},{"role":"user","content":user}]})
                    }
                };
                serde_json::to_vec(&body).map_err(|_| "AI request encoding failed")?
            }
            Operation::Response => {
                let text = match provider {
                    Provider::Claude => {
                        let blocks = value
                            .get("content")
                            .and_then(Value::as_array)
                            .ok_or("Claude response has no content")?;
                        let text = blocks
                            .iter()
                            .filter(|b| b["type"].as_str() == Some("text"))
                            .filter_map(|b| b["text"].as_str())
                            .collect::<Vec<_>>()
                            .join("");
                        if text.is_empty() {
                            return Err("Claude response has no text".into());
                        }
                        text
                    }
                    Provider::Openai => value
                        .pointer("/choices/0/message/content")
                        .and_then(Value::as_str)
                        .ok_or("OpenAI response has no message content")?
                        .into(),
                    Provider::Ollama => value
                        .pointer("/message/content")
                        .and_then(Value::as_str)
                        .ok_or("Ollama response has no message content")?
                        .into(),
                };
                text.into_bytes()
            }
            Operation::Models => {
                let (array, field) = if provider == Provider::Ollama {
                    ("models", "name")
                } else {
                    ("data", "id")
                };
                let items = value
                    .get(array)
                    .and_then(Value::as_array)
                    .ok_or("Provider model list has an unexpected schema")?;
                if items.len() > 10_000 {
                    return Err("Provider returned too many models".into());
                }
                let mut models = items
                    .iter()
                    .map(|item| {
                        item.get(field)
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                            .ok_or("Provider returned a model without an ID")
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                models.sort();
                models.dedup();
                serde_json::to_vec(&models).map_err(|_| "Model list encoding failed")?
            }
        };
        if output.len() > 4 * 1024 * 1024 {
            return Err("AI codec output exceeds 4 MiB".into());
        }
        Ok(output)
    }
}

aether_plugin_sdk::export_ai_codec!(Codec);

#[cfg(test)]
mod tests {
    use super::*;

    fn transform(provider: Provider, operation: Operation, value: Value) -> Vec<u8> {
        Codec::transform(provider, operation, serde_json::to_vec(&value).unwrap()).unwrap()
    }

    #[test]
    fn formats_real_provider_requests_and_decodes_their_responses() {
        for provider in [Provider::Claude, Provider::Openai, Provider::Ollama] {
            let request: Value = serde_json::from_slice(&transform(
                provider,
                Operation::Request,
                json!({"model":"fixture","system":"Policy","user":"已审阅的指令"}),
            ))
            .unwrap();
            assert_eq!(request["model"], "fixture");
            assert!(!request.to_string().contains("Authorization"));
            let (response, expected) = match provider {
                Provider::Claude => {
                    assert_eq!(request["system"], "Policy");
                    assert_eq!(request["max_tokens"], 8192);
                    (
                        json!({"content":[{"type":"text","text":"甲"},{"type":"tool_use"},{"type":"text","text":"乙"}]}),
                        "甲乙",
                    )
                }
                Provider::Openai => {
                    assert_eq!(request["temperature"], 0.2);
                    (json!({"choices":[{"message":{"content":"完成"}}]}), "完成")
                }
                Provider::Ollama => {
                    assert_eq!(request["stream"], false);
                    assert_eq!(request["format"], "json");
                    (json!({"message":{"content":"完成"}}), "完成")
                }
            };
            assert_eq!(
                transform(provider, Operation::Response, response),
                expected.as_bytes()
            );
        }
    }

    #[test]
    fn model_lists_are_bounded_sorted_and_deduplicated() {
        for provider in [Provider::Claude, Provider::Openai, Provider::Ollama] {
            let value = if provider == Provider::Ollama {
                json!({"models":[{"name":"z"},{"name":"a"},{"name":"a"}]})
            } else {
                json!({"data":[{"id":"z"},{"id":"a"},{"id":"a"}]})
            };
            assert_eq!(
                serde_json::from_slice::<Vec<String>>(&transform(
                    provider,
                    Operation::Models,
                    value
                ))
                .unwrap(),
                ["a", "z"]
            );
        }
        assert!(
            Codec::transform(
                Provider::Openai,
                Operation::Models,
                br#"{"data":[{}]}"#.to_vec()
            )
            .is_err()
        );
        assert!(
            Codec::transform(
                Provider::Claude,
                Operation::Response,
                br#"{"content":[]}"#.to_vec()
            )
            .is_err()
        );
        assert!(
            Codec::transform(Provider::Openai, Operation::Request, b"{bad-json}".to_vec()).is_err()
        );
        assert!(
            Codec::transform(
                Provider::Openai,
                Operation::Request,
                vec![0; 4 * 1024 * 1024 + 1]
            )
            .is_err()
        );
    }

    #[test]
    fn request_output_accepts_exact_budget_and_rejects_one_more_byte() {
        let overhead = transform(
            Provider::Openai,
            Operation::Request,
            json!({"model":"m","system":"","user":""}),
        )
        .len();
        for extra in [0, 1] {
            let input = serde_json::to_vec(&json!({"model":"m","system":"","user":"a".repeat(4 * 1024 * 1024 - overhead + extra)})).unwrap();
            let result = Codec::transform(Provider::Openai, Operation::Request, input);
            if extra == 0 {
                assert_eq!(result.unwrap().len(), 4 * 1024 * 1024);
            } else {
                assert!(result.is_err());
            }
        }
    }
}
