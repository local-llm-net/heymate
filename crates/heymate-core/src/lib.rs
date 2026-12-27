use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OpenAIChatResponse {
    pub choices: Vec<OpenAIChoice>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OpenAIChoice {
    pub message: ChatMessage,
}

#[derive(Deserialize)]
pub struct Turn {
    pub user: String,
    pub assistant: String,
}

#[derive(Deserialize)]
pub struct Conversation {
    pub text: String,
    #[serde(default)]
    pub history: Vec<Turn>,
}

impl Conversation {
    fn messages(&self) -> Result<Vec<ChatMessage>, String> {
        if self.text.trim().is_empty() {
            return Err("Enter a message first.".into());
        }
        let mut messages = vec![ChatMessage {
            role: "system".into(),
            content: "You're HeyMate. Give a short spoken answer. Ask if unsure. Only the separate desktop controls can perform actions. Never claim to have executed one.".into(),
        }];
        for turn in self
            .history
            .iter()
            .skip(self.history.len().saturating_sub(6))
        {
            messages.push(ChatMessage {
                role: "user".into(),
                content: turn.user.clone(),
            });
            messages.push(ChatMessage {
                role: "assistant".into(),
                content: turn.assistant.clone(),
            });
        }
        messages.push(ChatMessage {
            role: "user".into(),
            content: self.text.trim().into(),
        });
        Ok(messages)
    }

    pub async fn reply(&self) -> Result<String, String> {
        complete(&local_model(), self.messages()?, 0.2).await
    }

    pub async fn stream(&self, emit: impl FnMut(&str)) -> Result<String, String> {
        stream_response(port()?, &local_model(), self.messages()?, emit).await
    }
}

pub fn local_model() -> String {
    std::env::var("HEYMATE_MULLAMA_MODEL").unwrap_or_else(|_| "qwen2.5-0.5b-instruct".into())
}

pub async fn complete(
    model: &str,
    messages: Vec<ChatMessage>,
    temperature: f32,
) -> Result<String, String> {
    request(port()?, model, messages, temperature).await
}

fn port() -> Result<u16, String> {
    Ok(match std::env::var("HEYMATE_MULLAMA_PORT") {
        Ok(value) => value
            .parse::<u16>()
            .ok()
            .filter(|p| *p > 0)
            .ok_or("Invalid Mullama port.")?,
        Err(_) => 8080,
    })
}

async fn request(
    port: u16,
    model: &str,
    messages: Vec<ChatMessage>,
    temperature: f32,
) -> Result<String, String> {
    let response = send(port, model, messages, temperature, false).await?;
    read_reply(response).await
}

async fn send(
    port: u16,
    model: &str,
    messages: Vec<ChatMessage>,
    temperature: f32,
    stream: bool,
) -> Result<reqwest::Response, String> {
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(90))
        .build()
        .map_err(|e| e.to_string())?;
    let mut builder = client.post(format!("http://127.0.0.1:{port}/v1/chat/completions"));
    if let Ok(key) = std::env::var("HEYMATE_SESSION_KEY") {
        builder = builder.bearer_auth(key);
    }
    let response = builder
        .json(&serde_json::json!({
            "model": model, "messages": messages, "temperature": temperature,
            "max_tokens": 128, "stream": stream
        }))
        .send()
        .await
        .map_err(|e| {
            if e.is_timeout() {
                "Mullama timed out. Try a smaller model.".to_string()
            } else {
                format!("Cannot reach Mullama on port {port}. Restart HeyMate or check your local model server.")
            }
        })?;
    if !response.status().is_success() {
        return Err(format!(
            "Mullama returned {}. Check that {model} is loaded.",
            response.status()
        ));
    }
    Ok(response)
}

async fn read_reply(response: reqwest::Response) -> Result<String, String> {
    let body: OpenAIChatResponse = response
        .json()
        .await
        .map_err(|_| "Invalid Mullama response.")?;
    body.choices
        .into_iter()
        .next()
        .map(|c| c.message.content.trim().to_owned())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Mullama returned no reply.".into())
}

async fn stream_response(
    port: u16,
    model: &str,
    messages: Vec<ChatMessage>,
    mut emit: impl FnMut(&str),
) -> Result<String, String> {
    let mut response = send(port, model, messages, 0.2, true).await?;
    if !response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .starts_with("text/event-stream")
    {
        return read_reply(response).await;
    }
    let mut buffer = Vec::new();
    let mut reply = String::new();
    let mut finished = false;
    while let Some(bytes) = response
        .chunk()
        .await
        .map_err(|_| "Local stream interrupted.")?
    {
        buffer.extend_from_slice(&bytes);
        if buffer.len() > 262144 || reply.len() > 65536 {
            return Err("Local reply too large.".into());
        }
        while let Some(end) = buffer.iter().position(|b| *b == b'\n') {
            let line = buffer.drain(..=end).collect::<Vec<_>>();
            let line = std::str::from_utf8(&line).map_err(|_| "Invalid local text.")?;
            let Some(data) = line.trim().strip_prefix("data:") else {
                continue;
            };
            if data.trim() == "[DONE]" {
                finished = true;
                break;
            }
            let event: serde_json::Value =
                serde_json::from_str(data).map_err(|_| "Invalid local stream.")?;
            let choice = &event["choices"][0];
            if let Some(text) = choice["delta"]["content"].as_str() {
                reply.push_str(text);
                emit(text);
            }
            if choice["finish_reason"].is_string() {
                finished = true;
            }
        }
        if finished {
            break;
        }
    }
    if !finished || reply.trim().is_empty() {
        return Err("Incomplete local reply.".into());
    }
    Ok(reply.trim().into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_recent_pairs() {
        let mut chat = Conversation {
            text: " next ".into(),
            history: (0..7)
                .map(|n| Turn {
                    user: n.to_string(),
                    assistant: "ok".into(),
                })
                .collect(),
        };
        let messages = chat.messages().unwrap();
        assert_eq!(messages.len(), 14);
        assert_eq!(messages[1].content, "1");
        assert_eq!(messages[12].role, "assistant");
        assert_eq!(messages[13].content, "next");
        chat.text.clear();
        assert!(chat.messages().is_err());
    }

    #[tokio::test]
    async fn local_chat_contract() {
        let result = mock_request(
            "200 OK",
            r#"{"choices":[{"message":{"role":"assistant","content":" Hello "}}]}"#,
        )
        .await;
        assert_eq!(result.unwrap(), "Hello");
    }

    #[tokio::test]
    async fn refuses_invalid_replies() {
        let invalid = mock_request("200 OK", "invalid").await.unwrap_err();
        assert!(invalid.contains("Invalid"));
        let empty = mock_request("200 OK", r#"{"choices":[]}"#)
            .await
            .unwrap_err();
        assert!(empty.contains("no reply"));
        let failure = mock_request("503 Service Unavailable", "private detail")
            .await
            .unwrap_err();
        assert!(failure.contains("503"));
        assert!(!failure.contains("private detail"));
    }

    #[tokio::test]
    async fn refuses_redirects() {
        let error = mock_request(
            "307 Temporary Redirect\r\nLocation: http://127.0.0.1:1/",
            "",
        )
        .await
        .unwrap_err();
        assert!(error.contains("307"));
    }

    #[tokio::test]
    async fn streams_unicode_and_rejects_truncation() {
        let status = "200 OK\r\nContent-Type: text/event-stream; charset=utf-8";
        let (reply, chunks) = mock_exchange(
            status,
            concat!(
                "data: {\"choices\":[{\"delta\":{\"content\":\"Café\"}}]}\r\n\r\n",
                "data: {\"choices\":[{\"delta\":{\"content\":\" ready.\"}}]}\n\n",
                "data: [DONE]\n\n"
            ),
            true,
        )
        .await;
        assert_eq!(chunks, ["Café", " ready."]);
        assert_eq!(reply.unwrap(), "Café ready.");
        let (reply, _) = mock_exchange(
            status,
            "data: {\"choices\":[{\"delta\":{\"content\":\"partial\"}}]}\n\n",
            true,
        )
        .await;
        assert!(reply.unwrap_err().contains("Incomplete"));
    }

    async fn mock_request(status: &'static str, body: &'static str) -> Result<String, String> {
        mock_exchange(status, body, false).await.0
    }

    async fn mock_exchange(
        status: &'static str,
        body: &'static str,
        stream: bool,
    ) -> (Result<String, String>, Vec<String>) {
        mock_http(status, MockBody::Plain(body), stream).await
    }

    #[tokio::test]
    async fn streams_across_split_crlf_and_utf8_chunks() {
        let status = "200 OK\r\nContent-Type: text/event-stream";
        let emoji = "🦀".as_bytes();
        for complete in [true, false] {
            let mut parts: Vec<&[u8]> = vec![
                b"data: {\"choices\":[{\"delta\":{\"content\":\"Hi \"}}]}\r",
                b"\n\r\ndata: {\"choices\":[{\"delta\":{\"content\":\"",
                &emoji[..2],
                &emoji[2..],
                b"\"}}]}\r\n\r\n",
            ];
            if complete {
                parts.push(b"data: [DONE]\r\n\r\n");
            }
            let (reply, chunks) = mock_http(status, MockBody::Chunked(parts), true).await;
            assert_eq!(chunks, ["Hi ", "🦀"]);
            if complete {
                assert_eq!(reply.unwrap(), "Hi 🦀");
            } else {
                assert!(reply.unwrap_err().contains("Incomplete"));
            }
        }
    }

    enum MockBody {
        Plain(&'static str),
        Chunked(Vec<&'static [u8]>),
    }

    async fn mock_http(
        status: &'static str,
        body: MockBody,
        stream: bool,
    ) -> (Result<String, String>, Vec<String>) {
        use std::io::{BufRead, BufReader, Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(&socket);
            let mut headers = String::new();
            while !headers.ends_with("\r\n\r\n") {
                assert!(reader.read_line(&mut headers).unwrap() > 0);
            }
            assert!(headers.starts_with("POST /v1/chat/completions "));
            let size = headers
                .to_lowercase()
                .lines()
                .find_map(|l| {
                    l.strip_prefix("content-length: ")
                        .map(|s| s.parse::<usize>().unwrap())
                })
                .unwrap();
            let mut buf = vec![0; size];
            reader.read_exact(&mut buf).unwrap();
            let payload: serde_json::Value = serde_json::from_slice(&buf).unwrap();
            assert_eq!(payload["model"], "test");
            assert_eq!(payload["stream"], stream);
            assert_eq!(payload["messages"][0]["content"], "hi");
            match body {
                MockBody::Plain(body) => write!(
                    socket,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\n\r\n{}",
                    body.len(),
                    body
                )
                .unwrap(),
                MockBody::Chunked(parts) => {
                    // HTTP framing controls the boundaries independently of TCP buffering.
                    write!(
                        socket,
                        "HTTP/1.1 {status}\r\nTransfer-Encoding: chunked\r\n\r\n"
                    )
                    .unwrap();
                    for part in parts {
                        write!(socket, "{:x}\r\n", part.len()).unwrap();
                        socket.write_all(part).unwrap();
                        socket.write_all(b"\r\n").unwrap();
                    }
                    socket.write_all(b"0\r\n\r\n").unwrap();
                }
            }
        });
        let messages = vec![ChatMessage {
            role: "user".into(),
            content: "hi".into(),
        }];
        let mut chunks = Vec::new();
        let result = if stream {
            stream_response(port, "test", messages, |s| chunks.push(s.to_string())).await
        } else {
            request(port, "test", messages, 0.5).await
        };
        server.join().unwrap();
        (result, chunks)
    }
}
