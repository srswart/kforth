use kforth::repl::Session;
use std::io::{self, BufRead, IsTerminal, Write};

pub(super) fn run(
    mut session: Session,
    reload: Option<&dyn Fn() -> Result<Session, String>>,
    _config_dir: &std::path::Path,
) -> io::Result<()> {
    let input = io::stdin();
    let interactive = input.is_terminal();
    let mut lines = input.lock().lines();
    let mut output = io::stdout().lock();
    if interactive {
        writeln!(
            output,
            "kforth {}   Type help for commands or exit to leave.",
            env!("CARGO_PKG_VERSION")
        )?;
    }
    loop {
        if interactive {
            write!(
                output,
                "{}",
                if session.continuing() { "... " } else { "> " }
            )?;
            output.flush()?;
        }
        let Some(line) = lines.next().transpose()? else {
            if session.continuing() {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "incomplete input at end of file",
                ));
            }
            return Ok(());
        };
        if !session.continuing()
            && matches!(line.trim().to_ascii_lowercase().as_str(), "exit" | "quit")
        {
            return Ok(());
        }
        if line.trim().is_empty() {
            continue;
        }
        if let Some(load) = reload
            && !session.continuing()
            && line.trim().eq_ignore_ascii_case(".reload")
        {
            match load() {
                Ok(next) => {
                    session = next;
                    writeln!(output, "Project reloaded")?;
                }
                Err(error) => eprintln!("Reload failed: {error}"),
            }
            continue;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !session.continuing() {
            let mut words = line.split_whitespace();
            if words.next().is_some_and(|s| s.eq_ignore_ascii_case(".ai")) {
                let (Some(name), profile, None) = (words.next(), words.next(), words.next()) else {
                    writeln!(output, "{}", super::help::AI)?;
                    continue;
                };
                let started = std::time::Instant::now();
                let result = super::provider::Client::interactive(_config_dir, started, profile)
                    .and_then(|mut client| {
                        session.generate_goal(&name.to_ascii_lowercase(), &mut client, || {
                            started.elapsed() > super::provider::INTERACTIVE_DEADLINE
                        })
                    });
                match result {
                    Ok(text) => writeln!(output, "{text}")?,
                    Err(error) => eprintln!("Generation failed: {error}"),
                }
                continue;
            }
            if line.trim().eq_ignore_ascii_case("help") {
                writeln!(output, "{}", super::help::AI)?;
            }
        }
        match session.feed(&line) {
            Ok(Some(text)) => {
                let program = session.take_output();
                if program.is_empty() {
                    writeln!(output, "{text}")?;
                } else {
                    output.write_all(program.as_bytes())?;
                    output.flush()?;
                }
            }
            Ok(None) => (),
            Err(message) => eprintln!("{message}"),
        }
    }
}
