//! Start: the folder of the models from `--models` (the client names its own resources; nothing else is read), the
//! model loaded and checked, `ready`, then one line in — the lines it gives out — until stdin closes.
// spec: brief/client-app.md#локальная-диктовка

use std::io::{BufRead, Read, Write};
use std::path::PathBuf;

use mercurius_tinyasr::model::{self, Live};
use mercurius_tinyasr::{Companion, MAX_LINE};
use serde_json::json;

fn main() {
    let mut args = std::env::args().skip(1);
    let mut dir: Option<PathBuf> = None;
    while let Some(a) = args.next() {
        if a == "--models" {
            dir = args.next().map(PathBuf::from);
        }
    }
    let out = std::io::stdout();
    let say = |v: serde_json::Value| {
        let mut o = out.lock();
        let _ = writeln!(o, "{v}");
        let _ = o.flush();
    };
    let Some(dir) = dir else {
        say(json!({"type": "error", "message": "--models is required"}));
        std::process::exit(2);
    };
    let threads = std::thread::available_parallelism()
        .map(|n| n.get().min(4))
        .unwrap_or(1);
    let models = match model::load(&dir, threads) {
        Ok(m) => m,
        Err(e) => {
            say(json!({"type": "error", "message": e}));
            std::process::exit(1);
        }
    };
    say(json!({"type": "ready", "model": model::NAME, "langs": models.langs()}));
    let mut companion = Companion::new(|langs: &[String]| Live::open(&models, langs));
    let stdin = std::io::stdin();
    let mut reader = stdin.lock();
    let mut line = String::new();
    loop {
        line.clear();
        // a line is read whole up to the limit; a longer one is refused and the rest of it skipped
        let mut taken = (&mut reader).take(MAX_LINE as u64 + 2);
        match taken.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => break,
        }
        if !line.ends_with('\n') && line.len() > MAX_LINE {
            // the rest of the line is skipped piece by piece, never gathered
            while let Ok(buf) = reader.fill_buf() {
                if buf.is_empty() {
                    break;
                }
                if let Some(at) = buf.iter().position(|&b| b == b'\n') {
                    reader.consume(at + 1);
                    break;
                }
                let n = buf.len();
                reader.consume(n);
            }
            say(json!({"type": "error", "message": "a line is too long"}));
            continue;
        }
        for v in companion.line(line.trim_end()) {
            say(v);
        }
    }
}
