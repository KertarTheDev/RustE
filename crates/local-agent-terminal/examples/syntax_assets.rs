//! Development inventory of the exact embedded syntax set and its notices.
use std::process::ExitCode;

fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    match arguments.as_slice() {
        [mode] if mode == "licenses" || mode == "theme-licenses" => {
            let credits = two_face::acknowledgement::listing();
            let licenses = if mode == "licenses" {
                println!(
                    "# Embedded syntax grammar notices\n\nGenerated offline from two-face 0.5.2+bat-0.26.1's embedded acknowledgements.\nOnly syntax definitions are selected; embedded themes are unused.\n"
                );
                credits.for_syntaxes()
            } else {
                println!(
                    "# Bundled theme notices\n\nGenerated offline from two-face 0.5.2+bat-0.26.1's embedded acknowledgements.\nThe source archive retains these themes. The terminal uses its own palette.\n"
                );
                credits.for_themes()
            };
            for license in licenses {
                println!("## {}\n\n{}\n", license.rel_path.display(), license.text);
            }
        }
        [mode] if mode == "languages" => {
            let syntaxes = two_face::syntax::extra_newlines();
            for syntax in syntaxes.syntaxes() {
                println!(
                    "{}\t{}\t{}",
                    syntax.name,
                    syntax.scope,
                    syntax.file_extensions.join(",")
                );
            }
        }
        [mode] if mode == "benchmark" => {
            use local_agent_terminal::transcript::{Role, Transcript};
            use std::{hint::black_box, time::Instant};
            for (name, code) in [
                ("small", "fn main() { let n = 42; // done\n}".to_owned()),
                ("long-line", format!("// {}", "x".repeat(2_000))),
                (
                    "large-block",
                    format!("// {}\n", "x".repeat(2_000)).repeat(15),
                ),
            ] {
                let mut view = Transcript::default();
                view.push(Role::Assistant, &format!("```rust\n{code}\n```"));
                let start = Instant::now();
                let rows = black_box(view.render_markdown(120, true));
                let cold = start.elapsed().as_secs_f64();
                let mut cached = Vec::new();
                for _ in 0..5 {
                    let start = Instant::now();
                    black_box(view.render_markdown(120, true));
                    cached.push(start.elapsed().as_secs_f64());
                }
                cached.sort_by(f64::total_cmp);
                assert_eq!(rows.len(), view.render_markdown(120, false).len());
                println!(
                    "{name}\t{}\t{}\t{cold:.6}\t{:.6}",
                    code.len(),
                    rows.len(),
                    cached[2]
                );
            }
        }
        [mode] if mode == "live-benchmark" => {
            use local_agent_terminal::transcript::{Role, Transcript};
            use std::{
                hint::black_box,
                time::{Duration, Instant},
            };
            for (name, code) in [
                ("small", "fn main() { let n = 42; // done\n}".to_owned()),
                ("long-line", format!("// {}", "x".repeat(2_000))),
                (
                    "large-block",
                    format!("// {}\n", "x".repeat(2_000)).repeat(15),
                ),
            ] {
                let mut view = Transcript::default();
                view.push(Role::Assistant, &format!("```rust\n{code}\n```"));
                let start = Instant::now();
                let first = black_box(view.render_markdown_live(120, true));
                let first_seconds = start.elapsed().as_secs_f64();
                while !view.render_updates() {
                    assert!(start.elapsed() < Duration::from_secs(30));
                    thread_sleep();
                }
                let ready_seconds = start.elapsed().as_secs_f64();
                let colored = view.render_markdown_live(120, true);
                assert_eq!(colored, view.render_markdown(120, true));
                assert_eq!(first.len(), colored.len());
                let mut cached = Vec::new();
                for _ in 0..5 {
                    let start = Instant::now();
                    black_box(view.render_markdown_live(120, true));
                    cached.push(start.elapsed().as_secs_f64());
                }
                cached.sort_by(f64::total_cmp);
                println!(
                    "{name}\t{}\t{}\t{first_seconds:.6}\t{ready_seconds:.6}\t{:.6}",
                    code.len(),
                    colored.len(),
                    cached[2]
                );
            }
            let mut view = Transcript::default();
            view.push(
                Role::Assistant,
                &format!(
                    "```rust\n{}\n```",
                    format!("// {}\n", "x".repeat(2_000)).repeat(15)
                ),
            );
            view.render_markdown_live(120, true);
            std::thread::sleep(Duration::from_millis(100));
            let already_ready = view.render_updates();
            let start = Instant::now();
            drop(view);
            println!(
                "drop-after-100ms\t{already_ready}\t{:.6}",
                start.elapsed().as_secs_f64()
            );
        }
        _ => {
            eprintln!(
                "Usage: syntax_assets licenses|theme-licenses|languages|benchmark|live-benchmark"
            );
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

fn thread_sleep() {
    std::thread::sleep(std::time::Duration::from_millis(1));
}
