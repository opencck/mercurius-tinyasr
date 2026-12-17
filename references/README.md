# references/ — референсы спутника tinyasr

Репозитории-первоисточники спутника, подключённые сабмодулями. Правила — как у
[индекса основного репозитория](https://github.com/opencck/mercurius/blob/master/references/README.md): версия —
коммит сабмодуля, конспект привязан к версии, обновление — запись в журнал. Конспект лежит в основном репозитории
(`docs/notes/tinyasr.md`); ссылки из кода — от корня основного репозитория:
`ref: clients/tinyasr/references/<репо>/<файл>@<коммит>:L<от>-L<до>`.

## Зафиксированные версии

| Репозиторий | Путь | Ветка | Коммит | Дата коммита | Проверено | Конспект |
|---|---|---|---|---|---|---|
| [dkaraush/tinyasr](https://github.com/dkaraush/tinyasr) | [tinyasr/](tinyasr/) | `main` | `fcb04d3` | 2026-12-17 | 2026-12-17 | `docs/notes/tinyasr.md` |
| [Rebel028/tinyasr-server](https://github.com/Rebel028/tinyasr-server) | [tinyasr-server/](tinyasr-server/) | `master` | `e497f7a` | 2026-11-24 | 2026-12-17 | `docs/notes/tinyasr.md` |

## Журнал изменений

Новые записи — сверху.

### 2026-12-17 — tinyasr, tinyasr-server: добавлены

- **tinyasr** (GPL-3.0-or-later, Rust, без зависимостей): библиотека и модели Zipformer INT4, 30–38 МБ на группу
  языков (русский с английским и украинским — одна модель, китайский — своя), поток и второй проход, Silero VAD,
  конец реплики, определитель языка `tinylid`, C API, сборка WebAssembly. Модели лежат в самом репозитории
  (`models/`, 1,3 ГБ) — из закреплённого коммита спутник берёт модель и её контрольную сумму.
- **tinyasr-server** (GPL-3.0, Rust): сервер потока поверх tinyasr — образец обвязки сессии и протокола.
