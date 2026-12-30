//! The door of a hosted program: which layer answers a request, what a call is handed, and what a stop leaves.

use std::path::Path;
use std::time::Duration;

use bytes::Bytes;
use http::Request;
use http_body_util::{BodyExt as _, Full};
use serde_json::{Value, json};

use super::stand_in::StandIn;
use super::{Folder, named};
use crate::below::Below as _;
use crate::designs::{Designs, Settings};
use crate::door::{Answer, Door, Hosted};
use crate::session::CallerRule;

fn door(below: &StandIn, folder: &Folder, gateway: Option<&str>, call_time: Duration) -> Opened {
    let settings = Settings {
        read_only: false,
        max_open: 2,
        idle: None,
    };
    let designs = Designs::new(below.clone(), folder.0.clone(), settings);
    let hosted = Hosted {
        root: Path::new("not looked at here"),
        http: "127.0.0.1:0",
        allow_hosts: &[],
        caller: CallerRule::hosted(gateway),
        max_request_bytes: 64 * 1024,
        read_only: false,
        max_open: 2,
        idle: Duration::ZERO,
        calls_at_once: 4,
        call_time,
        replies_kept: Duration::from_secs(5),
        grace: Duration::from_secs(1),
        checkpoint_dir: None,
    };
    Opened {
        door: Door::new(designs.clone(), &hosted),
        designs,
        session: None,
    }
}

/// A door, and the session a client has through it.
#[derive(Clone)]
struct Opened {
    door: Door<StandIn>,
    designs: Designs<StandIn>,
    session: Option<String>,
}

impl Opened {
    async fn send(&self, path: &str, host: &str, message: &Value) -> Answer {
        let mut request = Request::builder()
            .method("POST")
            .uri(path)
            .header(http::header::HOST, host)
            .header(http::header::CONTENT_TYPE, "application/json")
            .header(http::header::ACCEPT, "application/json, text/event-stream");
        if let Some(session) = &self.session {
            request = request.header("mcp-session-id", session);
        }
        let body = Full::new(Bytes::from(message.to_string()));
        self.door.answer(request.body(body).unwrap()).await
    }

    /// Open a session on the design `id`.
    async fn open(&mut self, id: &str) -> Value {
        self.session = None;
        let path = format!("/g/{id}/");
        let opening = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "alone", "version": "0"}}});
        let answer = self.send(&path, "localhost", &opening).await;
        assert_eq!(answer.status(), 200);
        let session = answer.headers().get("mcp-session-id").unwrap();
        self.session = Some(session.to_str().unwrap().to_string());
        let said = message_in(answer).await;
        let ready = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        drop(self.send(&path, "localhost", &ready).await);
        said
    }

    /// One ask of the session, with what a gateway sends beside it; the answer's `result`, or its `error`.
    async fn ask(&self, id: &str, method: &str, params: Value, meta: Value) -> Value {
        let mut params = params;
        params["_meta"] = meta;
        let asked = json!({"jsonrpc": "2.0", "id": 2, "method": method, "params": params});
        let answer = self.send(&format!("/g/{id}/"), "localhost", &asked).await;
        let said = message_in(answer).await;
        said.get("result").unwrap_or(&said["error"]).clone()
    }

    async fn call(&self, id: &str, tool: &str, given: Value, meta: Value) -> Value {
        let params = json!({"name": tool, "arguments": given});
        self.ask(id, "tools/call", params, meta).await
    }
}

async fn text_of(answer: Answer) -> String {
    let bytes = answer.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The message an answer holds: its body, or the last event that carries one.
async fn message_in(answer: Answer) -> Value {
    let text = text_of(answer).await;
    let lines = text.lines().rev();
    lines
        .map(|line| line.strip_prefix("data:").unwrap_or(line).trim())
        .find_map(|line| serde_json::from_str::<Value>(line).ok())
        .unwrap_or_else(|| panic!("no message in {text:?}"))
}

#[tokio::test(flavor = "multi_thread")]
async fn each_layer_answers_for_itself_and_no_store_is_opened_before_the_last() {
    let (below, folder) = (StandIn::default(), Folder::new("layers"));
    let id = folder.design(&below, "one");
    let opened = door(&below, &folder, None, Duration::from_secs(20));
    below.set_memory_limit(64 * 1024 * 1024).unwrap();
    let ready = Request::builder()
        .uri("/readyz")
        .body(Full::<Bytes>::default());
    let ready = text_of(opened.door.answer(ready.unwrap()).await).await;
    assert!(
        ready.contains("memory the stores share: 5 of 64 MiB"),
        "{ready}"
    );
    let opens = below.asked("open");
    let (here, small) = (format!("/g/{id}/"), json!({}));
    let large = json!("x".repeat(64 * 1024));
    for (path, host, message, status) in [
        (here.as_str(), "elsewhere.example", &small, 403),
        (here.as_str(), "localhost", &large, 413),
        ("/mcp", "localhost", &small, 404),
        ("/g/0000000000000000/", "localhost", &small, 404),
    ] {
        let answer = opened.send(path, host, message).await;
        assert_eq!(answer.status().as_u16(), status, "{path} {host}");
    }
    assert_eq!(below.asked("open"), opens);
    below.fail("open", "the disk said no");
    let failed = opened.send(&here, "localhost", &small).await;
    assert_eq!(failed.status(), 503);
    assert!(text_of(failed).await.contains("the disk said no"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_session_calls_its_design_and_is_handed_what_the_gateway_sent_with_each_call() {
    let (below, folder) = (StandIn::default(), Folder::new("hosted-calls"));
    let [hub, member, other] = ["hub", "member", "other"].map(|name| folder.design(&below, name));
    let mut opened = door(&below, &folder, Some("a gateway"), Duration::from_secs(20));
    let said = opened.open(&hub).await;
    assert_eq!(said["result"]["instructions"], "for reading only: false");
    let none = json!({});
    let wrote = json!({"key": "a", "text": "It opens."});
    let wrote = opened.call(&hub, "write", wrote, none.clone()).await;
    assert_eq!(wrote["structuredContent"], json!({"id": hub}));
    let read = opened
        .call(&hub, "read", json!({"key": "a"}), none.clone())
        .await;
    assert_eq!(read["structuredContent"]["text"], "It opens.");
    let unknown = opened.call(&hub, "nothing", json!({}), none.clone()).await;
    assert_eq!(unknown["message"], "no tool here is called nothing");

    let meta = json!({"reflow2/writes_for": "who:ann", "reflow2/seat": "s1",
        "reflow2/readable_graph_ids": [hub, member], "reflow2/view_graph_ids": [hub, member, other]});
    let who = opened.call(&hub, "who", json!({}), meta.clone()).await;
    assert_eq!(
        who["structuredContent"],
        json!({"for": "who:ann", "seat": "s1", "members": [member], "no_hub": false})
    );
    // Nothing the gateway sent with one call is there on the next.
    let next = opened.call(&hub, "who", json!({}), none.clone()).await;
    assert_eq!(
        next["structuredContent"],
        json!({"for": null, "seat": null, "members": null, "no_hub": false})
    );
    let find = |id: &str| json!({"design": id});
    let found = opened.call(&hub, "find", find(&member), meta.clone()).await;
    assert_eq!(found["structuredContent"], json!({"found": member}));
    let refused = opened.call(&hub, "find", find(&other), meta.clone()).await;
    assert_eq!(refused["isError"], true);
    assert!(!below.is_open(&folder.store("other")));
    // The list has a hub's form when a hub's members came with the asking, and only then.
    let on_a_hub = opened.ask(&hub, "tools/list", json!({}), meta).await;
    assert_eq!(on_a_hub["tools"][0]["name"], "on_a_hub");
    let plain = opened.ask(&hub, "tools/list", json!({}), none).await;
    assert_eq!(plain["tools"].as_array().unwrap().len(), 7);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_call_past_its_time_is_stopped_and_an_import_is_followed_by_the_identity_file() {
    let (below, folder) = (StandIn::default(), Folder::new("hosted-time"));
    let id = folder.design(&below, "one");
    let mut opened = door(&below, &folder, None, Duration::from_millis(200));
    opened.open(&id).await;
    let waited = opened.call(&id, "wait", json!({}), json!({})).await;
    assert_eq!(waited["structuredContent"], json!({"stopped": true}));
    let document = json!({"graph_id": "bbbbbbbbbbbbbbbb", "name": "Another", "version": 1});
    let given = json!({"document": document});
    opened.call(&id, "import_graph", given, json!({})).await;
    assert_eq!(named(&folder.store("one")), "bbbbbbbbbbbbbbbb");
}

/// The room for calls is kept until a call has ended, and once every design is closed a request is told so.
#[tokio::test(flavor = "multi_thread")]
async fn a_stop_ends_the_sessions_closes_the_designs_and_answers_that_it_is_stopping() {
    let (below, folder) = (StandIn::default(), Folder::new("hosted-stop"));
    let id = folder.design(&below, "one");
    let mut opened = door(&below, &folder, None, Duration::from_secs(20));
    opened.open(&id).await;
    let runs = {
        let (opened, id) = (opened.clone(), id.clone());
        tokio::spawn(async move { opened.call(&id, "wait", json!({}), json!({})).await })
    };
    while below.waiting() == 0 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let ended = opened.door.end_sessions().await;
    assert_eq!((ended.total, ended.by_address.get(&id)), (1, Some(&1)));
    // The end of its session stops the call, and with it the design is let go.
    let by = tokio::time::Instant::now() + Duration::from_secs(20);
    let all = opened.designs.close_all(by, &ended.by_address).await;
    assert_eq!((all.designs, all.still_held.len()), (1, 0));
    assert!(!below.is_open(&folder.store("one")));
    runs.abort();
    let late = opened
        .send(&format!("/g/{id}/"), "localhost", &json!({}))
        .await;
    assert_eq!(late.status(), 503);
    assert!(text_of(late).await.contains("this server is stopping"));
}
