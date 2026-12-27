use regex::Regex;
use std::{
    io::{BufRead, BufReader},
    sync::OnceLock,
};

use subprocess::{Exec, Redirection};

/// Runs the passed command in a shell
#[must_use]
pub fn run_command_and_collect(command: &str) -> String {
    let stream = Exec::shell(command)
        .stdout(Redirection::Pipe)
        .stderr(Redirection::Merge)
        .stream_stdout()
        .expect("To get output from program");

    clearscreen::clear().unwrap_or_default();

    let reader = BufReader::new(stream);

    let mut output = String::new();
    let regex = REGEX.get_or_init(|| {
        Regex::new("\\x1B\\[(?:;?[0-9]{1,3})+[mGK]").expect("Unbale to create regex to strip color")
    });

    reader.lines().for_each(|line| {
        if let Ok(line) = line {
            let line = format!("{line}\n");
            print!("{line}");

            let repl = regex.replace_all(&line, "").into_owned();
            output.push_str(&repl);
        } else {
            println!("{line:?}");
        }
    });

    output
}

static REGEX: OnceLock<Regex> = OnceLock::new();

/// Remove shell colors
#[must_use]
pub fn strip_color(text: &str) -> String {
    let re = REGEX.get_or_init(|| {
        Regex::new("\\x1B\\[(?:;?[0-9]{1,3})+[mGK]").expect("Unbale to create regex to strip color")
    });
    re.replace_all(text, "").to_string()
}
