//! The model of the companion: the tinyasr recogniser and the Silero voice detector from the folder the client gives,
//! each file checked by its pinned SHA-256 and unpacked from .gz in memory.
// spec: brief/client-app.md#локальная-диктовка

use std::io::Read;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::{Dictation, Heard, Piece};

/// A file of a model: its name in the folder and the SHA-256 of the .gz.
pub struct ModelFile {
    pub name: &'static str,
    pub sha256: &'static str,
}

/// Russian, English and Ukrainian, from tinyasr at the pinned revision.
pub const ASR: ModelFile = ModelFile {
    name: "en-ru-uk.tzf.gz",
    sha256: "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53",
};
pub const VAD: ModelFile = ModelFile {
    name: "silero_vad.onnx.gz",
    sha256: "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
};
/// The name of the model for the client.
pub const NAME: &str = "tinyasr-en-ru-uk";
/// The largest unpacked file taken.
const MAX_UNPACKED: u64 = 256 * 1024 * 1024;

fn read(dir: &Path, file: &ModelFile) -> Result<Vec<u8>, String> {
    let packed =
        std::fs::read(dir.join(file.name)).map_err(|_| format!("{} is missing", file.name))?;
    let digest = format!("{:x}", Sha256::digest(&packed));
    if digest != file.sha256 {
        return Err(format!("{} differs from the pinned one", file.name));
    }
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(&packed[..])
        .take(MAX_UNPACKED)
        .read_to_end(&mut out)
        .map_err(|_| format!("{} does not unpack", file.name))?;
    Ok(out)
}

/// The loaded models.
pub fn load(dir: &Path, threads: usize) -> Result<tinyasr::Models, String> {
    let asr = read(dir, &ASR)?;
    let vad = read(dir, &VAD)?;
    let mut models = tinyasr::Models::load(tinyasr::Files {
        asr: &asr,
        vad: &vad,
    })
    .map_err(|e| format!("the model does not load: {e}"))?;
    models.set_threads(threads.max(1));
    Ok(models)
}

fn pieces(words: Vec<tinyasr::Word>) -> Vec<Piece> {
    words
        .into_iter()
        .map(|w| Piece {
            text: w.text,
            join: w.join,
        })
        .collect()
}

fn heard(events: Vec<tinyasr::Event>) -> Vec<Heard> {
    events
        .into_iter()
        .filter_map(|e| match e {
            tinyasr::Event::Commit(w) => Some(Heard::Commit(pieces(w))),
            tinyasr::Event::Replace(w) => Some(Heard::Replace(pieces(w))),
            tinyasr::Event::Partial { open, tail } => {
                let mut all = pieces(open);
                all.extend(pieces(tail));
                Some(Heard::Partial(all))
            }
            _ => None,
        })
        .collect()
}

/// One dictation of the tinyasr session.
pub struct Live<'m>(pub tinyasr::Session<'m>);

impl<'m> Live<'m> {
    pub fn open(models: &'m tinyasr::Models, langs: &[String]) -> Live<'m> {
        let langs: Vec<&str> = langs.iter().map(String::as_str).collect();
        let options = tinyasr::Options {
            start_lang: langs.first().copied().unwrap_or("").to_string(),
            ..Default::default()
        };
        Live(tinyasr::Session::new(models, &langs, options))
    }
}

impl Dictation for Live<'_> {
    fn push(&mut self, samples: &[f32]) -> Vec<Heard> {
        heard(self.0.push(samples))
    }

    fn finish(&mut self) -> Vec<Heard> {
        heard(self.0.finish())
    }
}
