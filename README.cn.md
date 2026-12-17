[English](README.md) | [Русский](README.ru.md) | **中文**

# mercurius-tinyasr

[Mercurius](https://github.com/opencck/mercurius) 桌面客户端的本地听写：一个与客户端一起运行的小程序，在用户说话时直接在本机把麦克风语音转为文字，
不会把声音发送到任何地方。基于 [tinyasr](https://github.com/dkaraush/tinyasr) 构建。

## 工作方式

客户端以模型所在文件夹启动本程序，并通过 stdin 和 stdout 上的 JSON 行与之通信。程序不建立任何网络连接，也不读取其他文件。

```
mercurius-tinyasr --models <包含 en-ru-uk.tzf.gz 和 silero_vad.onnx.gz 的文件夹>
```

| 输入 | 输出 |
|------|------|
| | `{"type":"ready","model":"tinyasr-en-ru-uk","langs":["en","ru","uk"]}`：模型已加载 |
| `{"type":"start","langs":["ru"]}`：新的听写及其语言（为空则使用模型的全部语言） | |
| `{"type":"audio","pcm":"<base64>"}`：16 kHz 单声道 16 位音频，最长两秒 | `{"type":"partial","text":"…"}`：到目前为止听到的全部文字（有变化时） |
| `{"type":"end"}` | `{"type":"final","text":"…"}` |
| `{"type":"cancel"}` | |
| 不符合协议、过长或超过五分钟音频的行 | `{"type":"error","message":"…"}` |

加载前按固定的 SHA-256 校验模型文件：不一致的文件不会被加载。

## 模型

俄语、英语和乌克兰语：tinyasr 提交 `fcb04d3` 中的 `en-ru-uk.tzf.gz` 与 Silero VAD，合计 35 MB。在服务器处理器上使用四个线程时，
识别耗时为音频时长的 0.3–0.5 倍，语音结束后 0.15–0.35 秒给出最终文字；测量结果见 [BRIEF.md](BRIEF.md)。

## 构建与检查

```
cargo build --release
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

`v*` 标签会为 Windows、Linux 和 macOS（x64 与 arm64）构建程序，生成 SHA256SUMS 并证明构建来源；桌面客户端按固定的版本和校验和获取这些文件。

## 许可证

GPL-3.0-or-later，见 [LICENSE](LICENSE)：tinyasr 及其模型采用此许可证，本程序亦然。桌面客户端仍为 MIT 许可：它以独立进程运行本程序。
每个版本的源代码即本仓库对应的标签。
