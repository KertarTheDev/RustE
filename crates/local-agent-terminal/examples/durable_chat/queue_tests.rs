use super::*;
use local_agent_core::{
    chat::{Finish, Usage},
    harness::ContextMessage,
};
use std::{
    cell::Cell,
    fs,
    os::unix::fs::DirBuilderExt,
    sync::atomic::AtomicU64,
    time::{SystemTime, UNIX_EPOCH},
};

const TEXT: &str = "Keep this queued request 界";
static NEXT: AtomicU64 = AtomicU64::new(0);

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "durable-input-ack-{}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
        Self(path)
    }
    fn journal(&self, completed: bool) -> FileJournal {
        let binding = Binding {
            application: "durable-input-ack-fixture".into(),
            identity: json!("queue-fixture"),
            system_prompt: "Return fixture data".into(),
            summary_prompt: "Summarize fixture history".into(),
            tools: vec![],
        };
        let mut journal = FileJournal::create(&self.0.join("session.log"), &binding).unwrap();
        if completed {
            journal
                .append(Event::User {
                    text: "previous".into(),
                })
                .unwrap();
            journal
                .append(Event::Assistant { message: answer() })
                .unwrap();
        }
        journal
    }
    fn bytes(&self) -> Vec<u8> {
        fs::read(self.0.join("session.log")).unwrap()
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn answer() -> Assistant {
    Assistant {
        text: "fixture complete".into(),
        reasoning: String::new(),
        reasoning_field: None,
        reasoning_details: vec![],
        calls: vec![],
        finish: Finish::Stop,
        usage: Usage::default(),
        response_model: None,
    }
}

#[derive(Default)]
struct FixtureModel {
    checks: Cell<usize>,
    cancel_at: Option<usize>,
    at_admission: Option<Box<dyn Fn()>>,
    stop_before_reply: bool,
    requests: usize,
}
impl Model for FixtureModel {
    fn identity(&self) -> Value {
        json!("queue-fixture")
    }
    fn check(&self) -> Result<()> {
        let check = self.checks.get() + 1;
        self.checks.set(check);
        if check == 2
            && let Some(hook) = &self.at_admission
        {
            hook();
        }
        if self.cancel_at == Some(check) {
            return fail("Fixture cancelled before append");
        }
        Ok(())
    }
    fn reply(
        &mut self,
        _: &[Value],
        _: &[Value],
        _: &mut dyn FnMut(Delta) -> Result<()>,
    ) -> Result<Assistant> {
        self.requests += 1;
        if self.stop_before_reply {
            return fail("Fixture stops after admission");
        }
        Ok(answer())
    }
}

struct FaultingJournal {
    journal: FileJournal,
    refuse_user: bool,
}
impl Journal for FaultingJournal {
    fn identity(&self) -> &Value {
        self.journal.identity()
    }
    fn context(&self) -> Result<Vec<ContextMessage>> {
        self.journal.context()
    }
    fn recover_pending(&mut self) -> Result<()> {
        self.journal.recover_pending()
    }
    fn append(&mut self, event: Event) -> Result<()> {
        if self.refuse_user && matches!(event, Event::User { .. }) {
            return fail("Fixture refuses queued user append");
        }
        self.journal.append(event)
    }
    fn tool_definitions(&self) -> Result<Vec<Value>> {
        self.journal.tool_definitions()
    }
    fn resolve_tool_call(&self, call: &ToolCall) -> Result<ToolCall> {
        self.journal.resolve_tool_call(call)
    }
}

fn run(journal: &mut dyn Journal, model: &mut dyn Model, queue: Arc<Mutex<Queue>>) -> Result<()> {
    let limits = Limits {
        max_turns: 32,
        context_window: 8192,
        max_output: 256,
    };
    let runtime = Runtime {
        limits: &limits,
        prompts: local_agent_core::harness::Prompts {
            system: "Return fixture data",
            summary: "Summarize fixture history",
        },
    };
    run_agent(
        &runtime,
        journal,
        None,
        model,
        &mut |_| Ok(()),
        queue,
        Token::default(),
    )
}

fn queue(follow: bool) -> Arc<Mutex<Queue>> {
    let queue = Arc::new(Mutex::new(Queue::default()));
    queue.lock().unwrap().push(TEXT.into(), follow).unwrap();
    queue
}
fn retained(queue: &Arc<Mutex<Queue>>, follow: bool) {
    let queue = queue.lock().unwrap();
    assert_eq!(queue.steering.len() + queue.follow.len(), 1);
    assert_eq!(
        if follow {
            &queue.follow
        } else {
            &queue.steering
        }
        .front()
        .unwrap()
        .as_str(),
        TEXT
    );
}

#[test]
fn queue_cancellation_before_append_keeps_exact_steering_and_follow_up() {
    for follow in [false, true] {
        let directory = Directory::new();
        let mut journal = directory.journal(true);
        let before = directory.bytes();
        let queue = queue(follow);
        let mut model = FixtureModel {
            cancel_at: Some(2),
            ..Default::default()
        };
        assert!(
            run(&mut journal, &mut model, queue.clone())
                .unwrap_err()
                .to_string()
                .contains("cancelled")
        );
        retained(&queue, follow);
        assert_eq!(model.requests, 0);
        assert_eq!(directory.bytes(), before);
    }
}

#[test]
fn queue_append_failure_retains_input_until_a_successful_retry() {
    for follow in [false, true] {
        let directory = Directory::new();
        let mut journal = FaultingJournal {
            journal: directory.journal(true),
            refuse_user: true,
        };
        let before = directory.bytes();
        let queue = queue(follow);
        let mut model = FixtureModel::default();
        assert!(
            run(&mut journal, &mut model, queue.clone())
                .unwrap_err()
                .to_string()
                .contains("refuses queued")
        );
        retained(&queue, follow);
        assert_eq!(directory.bytes(), before);
        assert_eq!(model.requests, 0);
        journal.refuse_user = false;
        run(&mut journal, &mut model, queue.clone()).unwrap();
        let queue = queue.lock().unwrap();
        assert!(queue.steering.is_empty() && queue.follow.is_empty());
        assert_eq!(model.requests, 1);
        assert_eq!(
            journal
                .journal
                .entries()
                .filter(|entry| matches!(&entry.event, Event::User { text } if text == TEXT))
                .count(),
            1
        );
        assert!(directory.bytes().starts_with(&before));
    }
}

#[test]
fn queue_acknowledgement_cannot_remove_identical_replacement_after_discard() {
    for follow in [false, true] {
        let directory = Directory::new();
        let mut journal = directory.journal(true);
        let queue = queue(follow);
        let replacement = queue.clone();
        let mut model = FixtureModel {
            at_admission: Some(Box::new(move || {
                let mut queue = replacement.lock().unwrap();
                *queue = Queue::default();
                queue.push(TEXT.into(), follow).unwrap();
            })),
            stop_before_reply: true,
            ..Default::default()
        };
        assert!(run(&mut journal, &mut model, queue.clone()).is_err());
        retained(&queue, follow);
        assert_eq!(model.requests, 1);
        assert_eq!(
            journal
                .entries()
                .filter(|entry| matches!(&entry.event, Event::User { text } if text == TEXT))
                .count(),
            1
        );
    }
}

#[test]
fn queue_first_message_on_an_empty_journal_is_committed_and_acknowledged_once() {
    for follow in [false, true] {
        let directory = Directory::new();
        let mut journal = directory.journal(false);
        let before = directory.bytes();
        let queue = queue(follow);
        let mut model = FixtureModel::default();
        run(&mut journal, &mut model, queue.clone()).unwrap();
        let queue = queue.lock().unwrap();
        assert!(queue.steering.is_empty() && queue.follow.is_empty());
        assert_eq!(model.requests, 1);
        assert_eq!(
            journal
                .entries()
                .filter(|entry| matches!(&entry.event, Event::User { text } if text == TEXT))
                .count(),
            1
        );
        assert!(directory.bytes().starts_with(&before));
    }
}

#[test]
fn queue_success_keeps_steering_before_follow_up_with_one_commit_each() {
    let directory = Directory::new();
    let mut journal = directory.journal(true);
    let queue = Arc::new(Mutex::new(Queue::default()));
    for (text, follow) in [
        ("follow1", true),
        ("steer1", false),
        ("follow2", true),
        ("steer2", false),
    ] {
        queue.lock().unwrap().push(text.into(), follow).unwrap();
    }
    let mut model = FixtureModel::default();
    run(&mut journal, &mut model, queue.clone()).unwrap();
    let queue = queue.lock().unwrap();
    assert!(queue.steering.is_empty() && queue.follow.is_empty());
    let users: Vec<_> = journal
        .entries()
        .filter_map(|entry| match &entry.event {
            Event::User { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        users,
        ["previous", "steer1", "steer2", "follow1", "follow2"]
    );
    assert_eq!(model.requests, 4);
}

#[test]
fn cancellation_before_ui_updates_interrupts_an_active_request() {
    use std::{
        io::Read,
        net::TcpListener,
        time::{Duration, Instant},
    };

    // The server withholds its response until cleanup, so completion before
    // release proves cancellation rather than a successful response or timeout.
    struct StalledServer {
        release: Option<mpsc::Sender<()>>,
        handle: Option<JoinHandle<()>>,
    }
    impl Drop for StalledServer {
        fn drop(&mut self) {
            if let Some(release) = self.release.take() {
                let _ = release.send(());
            }
            if let Some(handle) = self.handle.take() {
                handle.join().unwrap();
            }
        }
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let (started, active) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    let server = StalledServer {
        release: Some(release),
        handle: Some(thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        if Instant::now() >= deadline {
                            return;
                        }
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(error) => panic!("Fixture accept failed: {error}"),
                }
            };
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            stream.read_exact(&mut [0]).unwrap();
            let _ = started.send(());
            let _ = wait.recv_timeout(Duration::from_secs(10));
        })),
    };
    let directory = Directory::new();
    let config = Config {
        base_url: format!("http://{address}/v1"),
        model: "terminal-cancellation-fixture".into(),
        api_key_env: "TERMINAL_CANCELLATION_FIXTURE_UNUSED_KEY".into(),
        allow_remote: false,
        timeout: 10.0,
        retries: 0,
        max_tokens: 256,
        request_limit: 4,
        context_window: 8192,
        pricing: Default::default(),
    };
    let binding = Binding {
        application: "terminal-cancellation-fixture".into(),
        identity: Client::new(&config).unwrap().identity(),
        system_prompt: "Return fixture data".into(),
        summary_prompt: "Summarize fixture history".into(),
        tools: vec![],
    };
    let path = directory.0.join("session.log");
    drop(FileJournal::create(&path, &binding).unwrap());
    let before = directory.bytes();
    let work = start(
        path.clone(),
        binding.clone(),
        config,
        Task::Agent(Some(TEXT.into())),
        Arc::new(Mutex::new(Queue::default())),
    );
    active.recv_timeout(Duration::from_secs(5)).unwrap();
    // No Ui::updates call has run since the worker started.
    work.cancel();
    let deadline = Instant::now() + Duration::from_secs(2);
    let result = loop {
        match work
            .receiver
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        {
            Ok(Update::Done(result)) => break Some(result),
            Ok(_) => {}
            Err(_) => break None,
        }
    };
    drop(server);
    drop(work);
    assert!(
        result
            .expect("Cancellation must finish before the stalled server is released")
            .unwrap_err()
            .contains("cancelled")
    );
    assert!(directory.bytes().starts_with(&before));
    let journal = FileJournal::open(&path, &binding).unwrap();
    assert_eq!(
        journal
            .entries()
            .filter(|entry| matches!(&entry.event, Event::User { text } if text == TEXT))
            .count(),
        1
    );
    assert!(!journal.entries().any(|entry| matches!(
        entry.event,
        Event::Assistant { .. } | Event::ToolStarted { .. } | Event::ToolResult { .. }
    )));
}
