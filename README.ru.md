<img width="1198" height="798" alt="small_manifest_logo" src="https://github.com/user-attachments/assets/fefa6b97-3857-4e10-b9f2-1e416b3dc0c2" />

<p align="right">
  <a href="./README.md">English</a> | <strong>Русский</strong>
</p>

<p align="center">
  <a href="https://github.com/RAprogramm/RustManifest/actions/workflows/ci.yml"><img src="https://github.com/RAprogramm/RustManifest/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/rustmanifest-cli"><img src="https://img.shields.io/crates/v/rustmanifest-cli.svg?logo=rust&color=blue" alt="Версия"></a>
  <a href="https://crates.io/crates/rustmanifest-cli"><img src="https://img.shields.io/crates/msrv/rustmanifest-cli?logo=rust&label=MSRV&color=blue" alt="MSRV"></a>
  <a href="https://crates.io/crates/rustmanifest-cli"><img src="https://img.shields.io/crates/l/rustmanifest-cli?color=blue" alt="Лицензия"></a>
  <a href="https://raprogramm.github.io/RustManifest/"><img src="https://img.shields.io/badge/docs-GitHub_Pages-blue" alt="Документация"></a>
</p>

**Движок ревью Rust, в котором ни одно замечание не является делом вкуса.**

RustManifest записывает факты о коде — рёбра вызовов, чтения и записи,
выходы во внешний мир, происхождение значений — и выводит каждое замечание
из этих фактов. Каждый результат несёт id правила, серьёзность, точное
место и rationale-URI `rustmanifest://`, который разрешается в раздел
методологии, плюс трассировку рассуждений движка. Каждое утверждение можно
проверить — иначе оно не из этого движка.

## Чем он отличается

- **Факты, а не мнения.** Правила — исполняемые проверки над базой фактов
  (AST, граф модулей, граф типов, поведенческие и ценностные факты), а не
  регулярки по тексту исходника.
- **Не дублирует clippy.** Там, где clippy заведомо сильнее, движок
  делегирует (`check --delegate-clippy`) вместо повторной реализации.
- **Каждое замечание трассируемо.** `trace` показывает цепочку
  факт/причина; `explain RM-SEC-001` печатает серьёзность, уровень и
  выдержку из методологии.
- **Создан для агентов.** stdio MCP-сервер и скилл Claude Code отдают то же
  понимание проекта LLM-клиентам — замечания, факты, обзоры, интенты — с
  теми же rationale-URI.

## Быстрый старт

На crates.io ещё нет; установка из исходников:

```console
cargo install --git https://github.com/RAprogramm/RustManifest --bin rustmanifest --bin rustmanifest-mcp
rustmanifest check src/ --format tty
rustmanifest overview src/
rustmanifest explain RM-SEC-001
```

Коды выхода: `0` — чисто, `1` — есть замечания, `2` — операционная ошибка,
`3` — ответ отказан из-за недостаточности фактов; `check` готов для CI сразу
(`--format sarif` для code scanning).

## Что знает CLI

| Команда | Отвечает |
| --- | --- |
| `check` | прогон пака правил по пути (`--fix`, `--format json/sarif/tty`) |
| `explain` | полный вывод правила: серьёзность, уровень, rationale-URI, выдержка |
| `overview` | всё, что движок знает о пути, одним отчётом |
| `report` | всё, что движок знает о программе, за один проход |
| `meaning` | что программа делает для наблюдателя вне процесса |
| `ask` | пошаговый вывод эффектов: `ask main net`, `ask load fs` |
| `facts` | поведенческие факты каждой функции в JSON (чтения, записи, вызовы, эффекты) |
| `graph` | граф зависимостей модулей или типов |
| `prescribe` | каноническая форма правила и цена отклонения |
| `coverage` | сколько кода база фактов действительно разрешила |
| `learn` | конвенции, выученные из самого кодовой базы |
| `audit` | оркестрация внешних инструментов проверки (профили `pr` / `nightly`) |
| `versions` | проверка синхронизации версий в рабочем пространстве (`--fix` для выравнивания `ra_ap`) |
| `document` | генерация индекса документации компилятора для рабочего пространства |
| `resolve` | генерация overlay разрешения для анализа типов и вызовов |

## MCP-сервер

`rustmanifest-mcp` говорит JSON-RPC по stdio и читает пути внутри своего
корня рабочего пространства. Подключение в любой MCP-клиент:

```json
{
  "mcpServers": {
    "rustmanifest": { "command": "rustmanifest-mcp" }
  }
}
```

Тринадцать инструментов: `review_file`, `review_path`, `check_rule`,
`lint_structure`, `explain_rule`, `project_overview`, `function_facts`,
`suppressions`, `deduce_trait`, `derived_intents`, `whence_value`,
`why_kept`, `learn_conventions`.

## Скилл Claude Code

Скилл ревью из репозитория ставится через маркетплейс плагинов:

```console
/plugin marketplace add RAprogramm/RustManifest
/plugin install rustmanifest-review@rustmanifest
```

Скилл ведёт движок за ревью, трассировку эффектов, анализ зоны изменений,
гейты границ, бэклог интентов, аудит состояния, туры онбординга и поиск по
фактам структуры — каждый ответ цитирует вывод движка, который можно
перезапустить.

## Редакторы

LSP-сервер (`rust-manifest`) доступен в `crates/rustmanifest-lsp`; интеграции
для VS Code и RustRover — в `editors/`. Сейчас crate LSP — каркас, поэтому
поддержка редакторов ещё развивается.

## Документация

- [Дорожная карта и статус](./docs/ROADMAP.md) — план фаз, что готово, что дальше
- [Методология ревью (EN)](./code-review-methodology/en/INDEX.md) · [методология (RU)](./code-review-methodology/ru/INDEX.md)
- [Правила для контрибьюторов](./docs/CODING-RULES.ru.md) · [Правила структуры](./STRUCTURE.md)
- [Сайт документации](https://raprogramm.github.io/RustManifest/)

## Crates рабочего пространства

<details>
<summary><code>rustmanifest-schema</code> — канонические JSON-схемы и Rust-типы</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-schema.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-schema)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-schema?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-schema)
[![License](https://img.shields.io/crates/l/rustmanifest-schema?color=blue)](https://crates.io/crates/rustmanifest-schema)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-schema)](https://docs.rs/rustmanifest-schema)

Rule, Finding, Config, MethodologyResource. Release-plz: включён.
</details>

<details>
<summary><code>rustmanifest-rules-core</code> — стандартный пак правил и фикстуры</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-rules-core.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-rules-core)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-rules-core?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-rules-core)
[![License](https://img.shields.io/crates/l/rustmanifest-rules-core?color=blue)](https://crates.io/crates/rustmanifest-rules-core)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-rules-core)](https://docs.rs/rustmanifest-rules-core)

Правила из методологии, собранные вместе с фикстурами. Release-plz: включён.
</details>

<details>
<summary><code>rustmanifest-engine</code> — многоуровневый движок анализа</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-engine.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-engine)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-engine?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-engine)
[![License](https://img.shields.io/crates/l/rustmanifest-engine?color=blue)](https://crates.io/crates/rustmanifest-engine)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-engine)](https://docs.rs/rustmanifest-engine)

Pattern, AST и semantic уровни анализа. Release-plz: включён.
</details>

<details>
<summary><code>rustmanifest-config</code> — загрузка и разбор rustmanifest.toml</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-config.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-config)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-config?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-config)
[![License](https://img.shields.io/crates/l/rustmanifest-config?color=blue)](https://crates.io/crates/rustmanifest-config)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-config)](https://docs.rs/rustmanifest-config)

Профили, переопределения и прагмы. Release-plz: включён.
</details>

<details>
<summary><code>rustmanifest-report</code> — рендереры отчётов</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-report.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-report)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-report?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-report)
[![License](https://img.shields.io/crates/l/rustmanifest-report?color=blue)](https://crates.io/crates/rustmanifest-report)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-report)](https://docs.rs/rustmanifest-report)

JSON, SARIF 2.1.0 и TTY. Release-plz: включён.
</details>

<details>
<summary><code>rustmanifest-mcp</code> — MCP-сервер</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-mcp.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-mcp)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-mcp?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-mcp)
[![License](https://img.shields.io/crates/l/rustmanifest-mcp?color=blue)](https://crates.io/crates/rustmanifest-mcp)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-mcp)](https://docs.rs/rustmanifest-mcp)

Предоставляет движок как MCP инструменты, ресурсы и промпты. Release-plz: включён.
</details>

<details>
<summary><code>rustmanifest-lsp</code> — LSP-сервер (каркас)</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-lsp.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-lsp)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-lsp?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-lsp)
[![License](https://img.shields.io/crates/l/rustmanifest-lsp?color=blue)](https://crates.io/crates/rustmanifest-lsp)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-lsp)](https://docs.rs/rustmanifest-lsp)

Интеграция с редакторами по LSP. Release-plz: включён.
</details>

<details>
<summary><code>rustmanifest-cli</code> — CLI-фронтенд</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-cli.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-cli)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-cli?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-cli)
[![License](https://img.shields.io/crates/l/rustmanifest-cli?color=blue)](https://crates.io/crates/rustmanifest-cli)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-cli)](https://docs.rs/rustmanifest-cli)

Бинарник `rustmanifest`. Release-plz: включён.
</details>

<details>
<summary><code>rustmanifest-ci</code> — генератор CI</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-ci.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-ci)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-ci?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-ci)
[![License](https://img.shields.io/crates/l/rustmanifest-ci?color=blue)](https://crates.io/crates/rustmanifest-ci)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-ci)](https://docs.rs/rustmanifest-ci)

Генерация CI-конфигурации для платформ. Сейчас не перечислен в `release-plz.toml`.
</details>

<details>
<summary><code>rustmanifest-eval</code> — evaluation harness (внутренний)</summary>

`publish = false`. Запуски корпуса, базовые линии и бюджеты производительности.
</details>

<details>
<summary><code>rustmanifest-learn</code> — интерпретируемый слой обучения</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-learn.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-learn)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-learn?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-learn)
[![License](https://img.shields.io/crates/l/rustmanifest-learn?color=blue)](https://crates.io/crates/rustmanifest-learn)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-learn)](https://docs.rs/rustmanifest-learn)

Tsetlin-клаузы поверх базы поведенческих фактов. Release-plz: включён.
</details>

<details>
<summary><code>rustmanifest-resolve</code> — overlay разрешения</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-resolve.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-resolve)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-resolve?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-resolve)
[![License](https://img.shields.io/crates/l/rustmanifest-resolve?color=blue)](https://crates.io/crates/rustmanifest-resolve)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-resolve)](https://docs.rs/rustmanifest-resolve)

Overlay разрешения имён и типов из загруженного cargo workspace. Сейчас не перечислен в `release-plz.toml`.
</details>

<details>
<summary><code>rustmanifest-workspace</code> — обнаружение workspace и порядок публикации</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-workspace.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-workspace)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-workspace?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-workspace)
[![License](https://img.shields.io/crates/l/rustmanifest-workspace?color=blue)](https://crates.io/crates/rustmanifest-workspace)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-workspace)](https://docs.rs/rustmanifest-workspace)

Обнаружение Cargo workspace, publishable-статус и детерминированный порядок публикации по зависимостям. Release-plz: включён.
</details>

<details>
<summary><code>rustmanifest-fixture</code> — поддержка тестовых фикстур (внутренний)</summary>

`publish = false`. Поддержка фикстур, разрешённых компилятором.
</details>

## Качество

Жёсткий CI: MSRV-гейт, clippy на `deny` (all/pedantic/nursery/cargo),
`cargo-audit`/`cargo-deny`, miri, санитайзеры, `cargo-careful`, фаззинг,
`cargo-geiger`, плюс самоанализ этого репозитория самим движком.
Лицензия MIT, соответствие REUSE 3.x.
