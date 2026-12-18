use kforth::repl::Session;
use std::io::{self, BufRead, IsTerminal, Write};

pub(super) fn run() -> io::Result<()> {
    let input = io::stdin();
    let interactive = input.is_terminal();
    let mut lines = input.lock().lines();
    let mut output = io::stdout().lock();
    let mut session = Session::default();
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
