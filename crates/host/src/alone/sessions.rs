//! A session of a person's own machine: on the design, through its holder, and with no design at all.

use std::sync::Arc;
use std::time::Duration;

use rmcp::ServiceExt as _;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt as _, AsyncRead, AsyncWrite, AsyncWriteExt as _, BufReader};

use super::stand_in::StandIn;
use super::{Folder, args};
use crate::holder::{Hello, Joined, Meeting, OneCall, Way};
use crate::local::{Local, Making, OwnDesign};
use crate::roots::NoDesign;

/// The client's end of a session.
struct Client<R, W> {
    from: BufReader<R>,
    to: W,
}

impl<R: AsyncRead + Unpin, W: AsyncWrite + Unpin> Client<R, W> {
    async fn say(&mut self, message: Value) {
        let line = format!("{message}\n");
        self.to.write_all(line.as_bytes()).await.unwrap();
    }

    /// The next message, or a failed test when none comes in time.
    async fn hear(&mut self) -> Value {
        let mut line = String::new();
        let read = self.from.read_line(&mut line);
        let read = tokio::time::timeout(Duration::from_secs(20), read).await;
        assert!(read.expect("an answer in time").unwrap() > 0, "it ended");
        serde_json::from_str(&line).unwrap()
    }

    /// Open the session: what the server says of itself.
    async fn open(&mut self) -> Value {
        self.say(json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "alone", "version": "0"}}}))
            .await;
        let said = self.hear().await;
        self.say(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
            .await;
        said["result"].clone()
    }

    async fn ask(&mut self, id: u32, method: &str, params: Value) {
        self.say(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .await;
    }

    async fn call(&mut self, tool: &str, given: Value) -> Value {
        let params = json!({"name": tool, "arguments": given});
        self.ask(7, "tools/call", params).await;
        let said = self.hear().await;
        assert_eq!(said["id"], 7, "{said}");
        said.get("result").unwrap_or(&said["error"]).clone()
    }
}

/// A session with `server`, in this process.
fn with<S: rmcp::ServerHandler>(
    server: S,
) -> Client<impl AsyncRead + Unpin, impl AsyncWrite + Unpin> {
    let (ours, theirs) = tokio::io::duplex(1 << 16);
    let (read, write) = tokio::io::split(theirs);
    let transport = rmcp::transport::async_rw::AsyncRwTransport::new_server(read, write);
    tokio::spawn(async move {
        if let Ok(running) = server.serve(transport).await {
            let _ = running.waiting().await;
        }
    });
    let (from, to) = tokio::io::split(ours);
    Client {
        from: BufReader::new(from),
        to,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_session_lists_calls_and_cancels_on_the_one_design() {
    let (below, folder) = (StandIn::default(), Folder::new("session"));
    let place = folder.store("one");
    let own = OwnDesign::waiting(below.clone(), place.clone(), Making::AtFirstWrite, false);
    let own = Arc::new(own);
    let server = Local::through_the_holder(Arc::clone(&own), place, false, folder.0.clone(), false);
    let mut client = with(server);
    let said = client.open().await;
    assert_eq!(said["instructions"], "for reading only: false");
    client.ask(1, "tools/list", json!({})).await;
    let listed = client.hear().await;
    assert_eq!(listed["result"]["tools"].as_array().unwrap().len(), 7);
    let early = client.call("read", json!({"key": "a"})).await;
    assert_eq!(early["isError"], true, "there is no design yet: {early}");
    let wrote = client
        .call("write", json!({"key": "a", "text": "It opens."}))
        .await;
    assert!(wrote["structuredContent"]["id"].is_string(), "{wrote}");
    let read = client.call("read", json!({"key": "a"})).await;
    assert_eq!(read["structuredContent"]["text"], "It opens.");
    // Cancelled, a call is stopped, and the design is let go.
    let wait = json!({"name": "wait", "arguments": {}});
    client.ask(9, "tools/call", wait).await;
    while below.waiting() == 0 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    client
        .say(json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": 9}}))
        .await;
    let until = tokio::time::Instant::now() + Duration::from_secs(10);
    while own.try_close() != crate::local::Closing::Closed {
        assert!(
            tokio::time::Instant::now() < until,
            "the call was not stopped"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_session_with_no_design_serves_the_list_and_refuses_what_needs_one() {
    let why = "there is no folder to keep it in".to_string();
    let below = StandIn::default();
    let mut client = with(NoDesign::new(below.clone(), why.clone(), true));
    let said = client.open().await;
    assert_eq!(said["instructions"], "for reading only: true");
    client.ask(1, "tools/list", json!({})).await;
    let listed = client.hear().await;
    assert_eq!(listed["result"]["tools"].as_array().unwrap().len(), 7);
    let refused = client.call("read", json!({"key": "a"})).await;
    assert_eq!(refused["content"][0]["text"], why);
    let unknown = client.call("nothing", json!({})).await;
    assert_eq!(unknown["message"], "no tool here is called nothing");
    assert_eq!(below.asked("open"), 0);
}

/// The holder of a design: it answers a call from the shell and a session, opens the store when the first comes and
/// closes it before the last one's connection ends.
#[tokio::test(flavor = "multi_thread")]
async fn a_holder_opens_the_design_for_who_comes_and_closes_it_when_the_last_has_left() {
    let (below, folder) = (StandIn::default(), Folder::new("holder"));
    let id = folder.design(&below, "one");
    let place = folder.store("one");
    let account = crate::holder::this_account().await.unwrap();
    let meeting = Meeting::for_place(&place, account).unwrap();
    let holds = tokio::spawn(crate::holder::hold(below.clone(), place.clone()));
    let one_call = |tool: &'static str, given: Value| {
        let place = place.clone();
        tokio::task::spawn_blocking(move || {
            let given = args(given).unwrap_or_default();
            crate::holder::one_call(&place, tool, &given, false)
        })
    };
    let wrote = loop {
        let given = json!({"key": "a", "text": "It opens."});
        match one_call("write", given).await.unwrap() {
            OneCall::NoHolder(_) => {
                assert!(!holds.is_finished(), "the holder ended");
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            OneCall::Answered(answer) => break answer.unwrap(),
            OneCall::Refused(why) => panic!("{why}"),
        }
    };
    assert_eq!(wrote.structured_content.unwrap(), json!({"id": id}));
    assert!(!below.is_open(&meeting.place), "the last has left");
    let unknown = one_call("nothing", json!({})).await.unwrap();
    assert!(
        matches!(&unknown, OneCall::Answered(Err(e)) if e.message.contains("nothing")),
        "{unknown:?}"
    );

    let hello = Hello::new(Way::Session, &place, false, false);
    assert_eq!(hello.program, crate::holder::this_program());
    assert!(hello.program.is_some());
    let Joined { from, to, .. } = crate::holder::join(&place, &hello).await.unwrap();
    let mut client = Client { from, to };
    client.open().await;
    let read = client.call("read", json!({"key": "a"})).await;
    assert_eq!(read["structuredContent"]["text"], "It opens.");
    assert!(below.is_open(&meeting.place));
    drop(client);
    below.fail("open", "the disk said no");
    let until = tokio::time::Instant::now() + Duration::from_secs(20);
    while below.is_open(&meeting.place) {
        assert!(tokio::time::Instant::now() < until, "it was not closed");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let refused = one_call("read", json!({"key": "a"})).await.unwrap();
    assert!(
        matches!(&refused, OneCall::Refused(why) if why.contains("the disk said no")),
        "{refused:?}"
    );
    holds.abort();
    let _ = holds.await;
    let _ = std::fs::remove_file(&meeting.socket);
    let _ = std::fs::remove_file(&meeting.log);
}
