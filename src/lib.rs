//! mercurius-tinyasr: the companion of dictation of the Mercurius desktop client. It recognises speech on the computer
//! itself with tinyasr and talks to the client by lines of JSON over stdin and stdout; the sound never leaves the
//! computer, the companion opens no network connection.
//!
//! Lines in: `{"type":"start","langs":["ru","en"]}`, `{"type":"audio","pcm":"<base64 of 16 kHz mono s16le>"}`,
//! `{"type":"end"}`, `{"type":"cancel"}`. Lines out: `{"type":"ready","model","langs"}` once the model is loaded,
//! `{"type":"partial","text"}` with the whole text heard so far, `{"type":"final","text"}`, `{"type":"error","message"}`
//! — the same shape as the speech services of a Mercurius host, so the input grows its text alike.
// spec: brief/client-app.md#локальная-диктовка
// ref: clients/tinyasr/references/tinyasr/src/session.rs@fcb04d3:L92-L170 (Session::new, push, finish) — one session
//      per dictation; events Commit, Partial{open, tail}, Replace build the text
// ref: clients/tinyasr/references/tinyasr-server/src/main.rs@e497f7a:L70-L95 — the models read from files, the .gz
//      unpacked by the host

use serde::Deserialize;
use serde_json::{Value, json};

pub mod model;

/// The most sound in one message: two seconds of 16 kHz 16-bit mono.
pub const MAX_PIECE_BYTES: usize = 2 * 16_000 * 2;
/// The longest line taken: a message of sound in base64 with room to spare.
pub const MAX_LINE: usize = 128 * 1024;
/// The longest dictation, in samples: five minutes.
pub const MAX_SAMPLES: usize = 300 * 16_000;

/// A word as the recogniser gives it: its text and whether it joins the one before without a space.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub text: String,
    pub join: bool,
}

/// What a recogniser of one dictation reports.
#[derive(Clone, Debug, PartialEq)]
pub enum Heard {
    /// final words, after the earlier ones
    Commit(Vec<Piece>),
    /// replaces all final words
    Replace(Vec<Piece>),
    /// the words not final yet, in place of the previous ones
    Partial(Vec<Piece>),
}

/// One dictation of a recogniser: sound in, what it heard out.
pub trait Dictation {
    fn push(&mut self, samples: &[f32]) -> Vec<Heard>;
    fn finish(&mut self) -> Vec<Heard>;
}

/// The text of a dictation: the final words and the ones not final yet.
#[derive(Default)]
pub struct Text {
    committed: Vec<Piece>,
    open: Vec<Piece>,
}

impl Text {
    pub fn apply(&mut self, heard: Vec<Heard>) {
        for h in heard {
            match h {
                Heard::Commit(words) => {
                    self.committed.extend(words);
                    self.open.clear();
                }
                Heard::Replace(words) => self.committed = words,
                Heard::Partial(words) => self.open = words,
            }
        }
    }

    pub fn text(&self) -> String {
        let mut out = String::new();
        for w in self.committed.iter().chain(&self.open) {
            let t = w.text.trim();
            if t.is_empty() {
                continue;
            }
            if !out.is_empty() && !w.join {
                out.push(' ');
            }
            out.push_str(t);
        }
        out
    }
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Line {
    Start {
        #[serde(default)]
        langs: Vec<String>,
    },
    Audio {
        pcm: String,
    },
    End,
    Cancel,
}

/// The state between lines: the dictation under way, its text and how much it heard.
pub struct Companion<D, F: Fn(&[String]) -> D> {
    open: F,
    dictation: Option<(D, Text, usize, String)>,
}

impl<D: Dictation, F: Fn(&[String]) -> D> Companion<D, F> {
    pub fn new(open: F) -> Self {
        Companion {
            open,
            dictation: None,
        }
    }

    /// One line in: the lines to write out.
    pub fn line(&mut self, line: &str) -> Vec<Value> {
        if line.len() > MAX_LINE {
            return vec![error("a line is too long")];
        }
        let Ok(parsed) = serde_json::from_str::<Line>(line) else {
            return vec![error("a line is not a message of the companion")];
        };
        match parsed {
            Line::Start { langs } => {
                let langs: Vec<String> = langs
                    .into_iter()
                    .filter(|l| {
                        (2..=3).contains(&l.len()) && l.chars().all(|c| c.is_ascii_lowercase())
                    })
                    .take(8)
                    .collect();
                self.dictation = Some(((self.open)(&langs), Text::default(), 0, String::new()));
                Vec::new()
            }
            Line::Audio { pcm } => {
                use base64::Engine;
                let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(pcm.as_bytes())
                else {
                    return vec![error("the sound is not base64")];
                };
                if bytes.len() > MAX_PIECE_BYTES {
                    return vec![error("a message holds more than two seconds")];
                }
                // sound with no dictation (never started, or past its limit) waits for the next start
                if self.dictation.is_none() {
                    return vec![error("no dictation: start first")];
                }
                let Some((d, text, heard, last)) = self.dictation.as_mut() else {
                    return Vec::new();
                };
                let samples: Vec<f32> = bytes
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|b| i16::from_le_bytes(*b) as f32 / 32768.0)
                    .collect();
                *heard += samples.len();
                if *heard > MAX_SAMPLES {
                    self.dictation = None;
                    return vec![error("the dictation is longer than five minutes")];
                }
                text.apply(d.push(&samples));
                let now = text.text();
                if now == *last {
                    return Vec::new();
                }
                *last = now.clone();
                vec![json!({"type": "partial", "text": now})]
            }
            Line::End => match self.dictation.take() {
                Some((mut d, mut text, _, _)) => {
                    text.apply(d.finish());
                    vec![json!({"type": "final", "text": text.text()})]
                }
                None => vec![json!({"type": "final", "text": ""})],
            },
            Line::Cancel => {
                self.dictation = None;
                Vec::new()
            }
        }
    }
}

fn error(message: &str) -> Value {
    json!({"type": "error", "message": message})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(text: &str) -> Piece {
        Piece {
            text: text.into(),
            join: false,
        }
    }

    #[test]
    fn text_grows_and_is_replaced() {
        let mut t = Text::default();
        t.apply(vec![Heard::Partial(vec![w("при")])]);
        assert_eq!(t.text(), "при");
        t.apply(vec![
            Heard::Commit(vec![w("Привет,")]),
            Heard::Partial(vec![w("мир")]),
        ]);
        assert_eq!(t.text(), "Привет, мир");
        t.apply(vec![Heard::Replace(vec![w("Привет,"), w("мир.")])]);
        t.apply(vec![Heard::Partial(vec![])]);
        assert_eq!(t.text(), "Привет, мир.");
        t.apply(vec![Heard::Commit(vec![Piece {
            text: "!".into(),
            join: true,
        }])]);
        assert_eq!(t.text(), "Привет, мир.!");
    }

    /// A recogniser for the tests: a word per message of sound, named by its number; the languages asked for first.
    struct Counting {
        n: usize,
        langs: String,
    }

    impl Dictation for Counting {
        fn push(&mut self, _: &[f32]) -> Vec<Heard> {
            self.n += 1;
            vec![Heard::Partial(vec![w(&format!(
                "{}{}",
                self.langs, self.n
            ))])]
        }
        fn finish(&mut self) -> Vec<Heard> {
            vec![Heard::Commit(vec![w("end")])]
        }
    }

    fn companion() -> Companion<Counting, impl Fn(&[String]) -> Counting> {
        Companion::new(|langs: &[String]| Counting {
            n: 0,
            langs: langs.join("+"),
        })
    }

    #[test]
    fn a_dictation_from_start_to_end() {
        let mut c = companion();
        assert!(
            c.line(r#"{"type":"start","langs":["ru","en","../x"]}"#)
                .is_empty()
        );
        let out = c.line(r#"{"type":"audio","pcm":"AAAAAA=="}"#);
        assert_eq!(out, vec![json!({"type": "partial", "text": "ru+en1"})]);
        let out = c.line(r#"{"type":"end"}"#);
        assert_eq!(out, vec![json!({"type": "final", "text": "end"})]);
        assert_eq!(
            c.line(r#"{"type":"end"}"#),
            vec![json!({"type": "final", "text": ""})]
        );
    }

    #[test]
    fn bad_lines_and_limits() {
        let mut c = companion();
        assert_eq!(c.line("hello")[0]["type"], "error");
        assert_eq!(
            c.line(r#"{"type":"audio","pcm":"***"}"#)[0]["type"],
            "error"
        );
        use base64::Engine;
        let big = base64::engine::general_purpose::STANDARD.encode(vec![0u8; MAX_PIECE_BYTES + 2]);
        let out = c.line(&format!(r#"{{"type":"audio","pcm":"{big}"}}"#));
        assert_eq!(out[0]["message"], "a message holds more than two seconds");
        let piece = base64::engine::general_purpose::STANDARD.encode(vec![0u8; MAX_PIECE_BYTES]);
        let line = format!(r#"{{"type":"audio","pcm":"{piece}"}}"#);
        assert_eq!(c.line(&line)[0]["message"], "no dictation: start first");
        c.line(r#"{"type":"start"}"#);
        let mut last = Vec::new();
        for _ in 0..151 {
            last = c.line(&line);
        }
        assert_eq!(
            last[0]["message"],
            "the dictation is longer than five minutes"
        );
        // past the limit the sound does not open a new dictation by itself
        assert_eq!(c.line(&line)[0]["message"], "no dictation: start first");
        assert!(c.line(r#"{"type":"cancel"}"#).is_empty());
    }
}
