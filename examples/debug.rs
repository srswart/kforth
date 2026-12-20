//! Lesson 101. Trace an expression, or add --step to drive a live session.
use kforth::{
    debug::{Action, Snapshot, Stack},
    repl::Session,
};
use std::io::{self, Write};

fn stack(values: &Stack) -> String {
    let mut parts = Vec::new();
    if values.total > values.items.len() {
        parts.push(format!("… {} more", values.total - values.items.len()));
    }
    for item in &values.items {
        if item.ty.resource().is_some() {
            parts.push(format!("{} #{} {}", item.ty, item.slot, item.display));
        } else {
            parts.push(item.display.clone());
        }
    }
    format!("[{}]", parts.join(", "))
}

fn inspect(s: &Snapshot, step: bool) -> Action {
    let f = s.active();
    println!(
        "{:6}  {:<12} before {:<10} data {}  return {}",
        s.remaining,
        f.word,
        f.at.token,
        stack(&f.data),
        stack(&f.returns)
    );
    if !step {
        return Action::Into;
    }
    println!("  {:?} bytes {:?}", f.at.file, f.at.span);
    if let Some(g) = &f.generated {
        println!(
            "  made {} from {} with {}",
            g.invocation.token, g.definition.token, g.argument.token
        );
    }
    for caller in s.frames.iter().rev().skip(1) {
        println!(
            "  caller {} at {}  prefix {}  return {}",
            caller.word,
            caller.at.token,
            stack(&caller.data),
            stack(&caller.returns)
        );
    }
    for entry in &s.storage {
        let value = match (entry.value, entry.length) {
            (Some(n), _) => n.to_string(),
            (_, Some(n)) => format!("{n} bytes {:?}", entry.preview),
            _ => "empty".into(),
        };
        println!("  pending {} = {value}", entry.name);
    }
    if s.storage_total > s.storage.len() {
        println!(
            "  showing {} of {} storage entries",
            s.storage.len(),
            s.storage_total
        );
    }
    if !s.output.is_empty() {
        println!("  pending output {:?}", s.output);
    }
    loop {
        print!("Enter/into  over  out  continue  abort > ");
        let mut line = String::new();
        if io::stdout().flush().is_err() || !matches!(io::stdin().read_line(&mut line), Ok(1..)) {
            return Action::Abort;
        }
        match line.trim() {
            "" | "into" => return Action::Into,
            "over" => return Action::Over,
            "out" => return Action::Out,
            "continue" => return Action::Continue,
            "abort" => return Action::Abort,
            _ => println!("Use a command shown above."),
        }
    }
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1).peekable();
    let step = args.next_if(|arg| arg == "--step").is_some();
    let file = args.next_if(|arg| arg == "--file").is_some();
    let source = match (file, args.next(), args.next()) {
        (false, None, None) => "9 4 >r 2 + r> *".into(),
        (false, Some(code), None) => code,
        (true, Some(path), None) => {
            std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?
        }
        _ => return Err("Usage: debug [--step] [--file PATH | 'EXPRESSION']".into()),
    };
    let mut session = Session::default();
    let mut client = |s: &Snapshot| inspect(s, step);
    let result = if file {
        session.debug_run(&source, &mut client)?
    } else {
        session.debug(&source, &mut client)?
    };
    print!("{}", session.take_output());
    println!("Result  {result}");
    Ok(())
}
