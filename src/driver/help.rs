//! Command help is resolved before opening files, sessions or providers.
use std::ffi::OsString;

pub(super) const AI: &str = ".ai WORD [PROFILE]   Generate an open goal with a trusted model. Example:\n  goal: bump ( i32 -- i32 ) \"add seven\" using: + T{ 4 bump -> 11 }T ;\n  .ai bump local\n  4 bump";

pub(super) fn show(path: &[OsString]) -> Result<(), String> {
    let command: Vec<_> = path.iter().map(|s| s.to_str().unwrap_or("")).collect();
    let page = match command.as_slice() {
        [] | ["help"] => super::HELP,
        ["project"] => {
            "Manage a local project.\n  kforth project init [DIR [CALLER]]\n  kforth project add DIR [--dependency] MANIFEST...\n  kforth project lock|update|inspect DIR\n  kforth project bundle DIR NEW.kfb\nTry kforth project init --help to get started."
        }
        ["init"] | ["project", "init"] => {
            "kforth init [DIR [CALLER]] (also kforth project init)\nCreate a starter in DIR (default: current directory) with main.kf, kforth.project and kforth.lock. Both forms install llm-guide.md in the project root. Existing main.kf and guides are preserved. Native init seeds hosted profiles when a standard provider key is set and no model config exists. Use kforth model setup for LM Studio or additional models.\nWith an explicit CALLER, register that existing relative path and leave locking to the caller.\nExample: kforth project init hello\nNext: kforth test --project hello"
        }
        ["project", "add"] => {
            "kforth project add DIR [--dependency] MANIFEST...\nAdd local manifests by path relative to DIR. --dependency adds an indirect candidate. Run project update to refresh an existing lock."
        }
        ["project", "lock"] => {
            "kforth project lock DIR\nCreate the first dependency lock. Use project update when a lock already exists."
        }
        ["project", "update"] => {
            "kforth project update DIR\nResolve the configured packages and replace the existing lock."
        }
        ["project", "inspect"] => {
            "kforth project inspect DIR\nkforth project inspect --bundle FILE.kfb --lock TRUSTED\nVerify and print the package lock."
        }
        ["project", "bundle"] => {
            "kforth project bundle DIR NEW.kfb\nPack a locked project into a new portable bundle."
        }
        ["model"] => {
            "kforth model setup [--project DIR]\nDiscover local models, check provider key variables, and save profiles.\nkforth model inspect PROFILE [--check-access]"
        }
        ["model", "setup"] => {
            "kforth model setup [--project DIR] [--port PORT] [--defaults | --list openai|anthropic]\nThe wizard detects LM Studio (default port 1234) and checks API key variable presence. Choose a suggested model or enter an exact ID and a project profile name. Type cancel to exit. --defaults saves detected local models and hosted presets with a key, preserving existing profiles. --list reads an official hosted catalog using the corresponding key."
        }
        ["model", "inspect"] => {
            "kforth model inspect PROFILE [--check-access]\nShow a named profile from kforth.solve.toml in the current directory. --check-access probes its separately trusted model-list endpoint."
        }
        ["cockpit"] => {
            "kforth cockpit [--project DIR]\nOpen a locked local project in the terminal (default current directory). Press F2 for model setup, n to plan a word, g to review its AI request and : for a persistent project REPL. Click or F6 to focus a panel. Use the wheel or PgUp/PgDn to scroll, and drag a divider or use Alt+Left/Right to resize. Tab filters words, e compares examples and p previews a replacement body. Press ? for all keys, q to quit."
        }
        ["repl"] => {
            println!(
                "kforth repl [--lib FILE | --stdlib NAME]...\nkforth repl --project DIR\nkforth repl --bundle FILE --lock TRUSTED\nEnter expressions or define words. Type help in the session, or exit to leave.\n{AI}\nDefine PROFILE in kforth.solve.toml in the project root (otherwise the current directory). Set KFORTH_MODEL_TRUST in the shell, one approved model per line. Each line contains the provider, endpoint, model ID and key variable separated by spaces. Set the named key variable. With KFORTH_MODEL set, .ai WORD uses that profile."
            );
            return Ok(());
        }
        ["solve"] => {
            "kforth solve FILE [--lib FILE | --stdlib NAME]... | --project DIR\nOptions: --goal NAME, --offline, --model [PROFILE], --replay FILE\nSearch offline by default. --model permits fallback to a trusted profile.\nExample: kforth solve --project . --goal bump --model local"
        }
        ["check"] => {
            "kforth check FILE [--lib FILE | --stdlib NAME]...\nkforth check --project DIR | --bundle FILE --lock TRUSTED\nType-check the selected program. Example: kforth check --project ."
        }
        ["build"] => {
            "kforth build FILE [--lib FILE | --stdlib NAME]... | --project DIR | --bundle FILE --lock TRUSTED\nOptions: --target native|wasm|wasi|wasm-direct|arm64-macos-direct|arm64-linux-direct|x86_64-linux-direct, --contracts=off|trap, --steps=N|unlimited (command targets only), --opt=0|1 (direct targets only, default 0)\nBuild the program and print its path. On Apple Silicon, arm64-macos-direct links portable kforth commands with the local Apple SDK. Inspect its embedded archive with kforth build --runtime-info arm64-macos-direct. Example: kforth build --project ."
        }
        ["test"] => {
            "kforth test FILE [--opt=0|1] [--lib FILE | --stdlib NAME]... | --project DIR | --bundle FILE --lock TRUSTED\nOptions: --seed U64, --target native|wasm|wasi|wasm-direct|arm64-macos-direct|arm64-linux-direct|x86_64-linux-direct\nRun assertions and laws. Example: kforth test --project ."
        }
        ["lsp"] => {
            "kforth lsp [--stdio]\nStart the language server over standard input and output for an editor."
        }
        ["dap"] => {
            "kforth dap [--stdio]\nStart the debug adapter over standard input and output for an editor."
        }
        _ => {
            return Err("Unknown help topic. Run kforth --help to list commands.".into());
        }
    };
    println!("{page}");
    Ok(())
}
