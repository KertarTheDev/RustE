use local_agent_core::{
    Result, fail,
    file_journal::{Binding, FileJournal},
    harness::{Event, Journal},
};
use local_agent_openai::{Client, Config};
use local_agent_terminal::editor::Editor;
use serde_json::json;
use std::{ffi::OsString, path::Path};

fn main() -> Result<()> {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let [mode, journal_path] = args.as_slice() else {
        return fail("Use harness-consumer create|inspect JOURNAL");
    };
    let client = Client::new(&Config {
        base_url: "http://127.0.0.1:9/v1".into(),
        model: "offline-consumer-example".into(),
        api_key_env: "HARNESS_CONSUMER_API_KEY".into(),
        allow_remote: false,
        timeout: 5.0,
        retries: 0,
        max_tokens: 128,
        request_limit: 1,
        context_window: 4096,
        pricing: Default::default(),
    })?;
    let binding = Binding {
        application: "harness-consumer:journal-v1".into(),
        identity: client.identity(),
        system_prompt: "This example stores a draft locally.".into(),
        summary_prompt: "Summarize stored messages.".into(),
        tools: Vec::new(),
    };
    let path = Path::new(journal_path);
    let journal = match mode.to_str() {
        Some("create") => {
            let mut editor = Editor::default();
            editor.insert("Saved ");
            editor.insert("draft café");
            let mut journal = FileJournal::create(path, &binding)?;
            journal.append(Event::User {
                text: editor.submit(),
            })?;
            journal
        }
        Some("inspect") => FileJournal::open(path, &binding)?,
        _ => return fail("Use harness-consumer create|inspect JOURNAL"),
    };
    let context = journal.context()?;
    let [draft] = context.as_slice() else {
        return fail("Expected one recorded draft");
    };
    println!(
        "{}",
        json!({
            "session_id":journal.session_id(),
            "entries":journal.entries().count(),
            "draft":draft.wire["content"],
            "requests":client.requests(),
        })
    );
    Ok(())
}
