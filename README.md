**English** | [Русский](README.ru.md) | [中文](README.cn.md)

# mercurius-tinyasr

Local dictation for the desktop client of [Mercurius](https://github.com/opencck/mercurius): a small program that runs
next to the client and turns the microphone into text while the person speaks, on the computer itself, without
sending the sound anywhere. It is built on [tinyasr](https://github.com/dkaraush/tinyasr).

## How it works

The client starts the program with the folder of the model and talks to it by lines of JSON over stdin and stdout.
The program opens no network connection and reads no other file.

```
mercurius-tinyasr --models <folder with en-ru-uk.tzf.gz and silero_vad.onnx.gz>
```

| In | Out |
|----|-----|
| | `{"type":"ready","model":"tinyasr-en-ru-uk","langs":["en","ru","uk"]}` once the model is loaded |
| `{"type":"start","langs":["ru"]}` — a new dictation, its languages (empty: all of the model) | |
| `{"type":"audio","pcm":"<base64>"}` — 16 kHz mono 16-bit sound, up to two seconds | `{"type":"partial","text":"…"}` — the whole text heard so far, when it changed |
| `{"type":"end"}` | `{"type":"final","text":"…"}` |
| `{"type":"cancel"}` | |
| a line that is not a message, too long, more than five minutes of sound | `{"type":"error","message":"…"}` |

The model files are checked by their pinned SHA-256 before loading: a file that differs is not loaded.

## Model

Russian, English and Ukrainian: `en-ru-uk.tzf.gz` with Silero VAD from tinyasr at commit `fcb04d3` — 35 MB together.
On a server processor with four threads a dictation is recognised at 0.3–0.5 of real time, and the final text comes
0.15–0.35 s after the end of the speech; the measurements are in [BRIEF.md](BRIEF.md).

## Build and check

```
cargo build --release
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

A tag `v*` builds the program for Windows, Linux and macOS (x64 and arm64), writes SHA256SUMS and attests the
provenance of the build; the desktop client takes these files by the pinned version and hashes.

## License

GPL-3.0-or-later, see [LICENSE](LICENSE): tinyasr and its models are under this licence, and so is this program. The
desktop client stays under MIT; it runs this program as a separate process. The source of every release is the tag
of this repository.
