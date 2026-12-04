<img width="1198" height="798" alt="small_manifest_logo" src="https://github.com/user-attachments/assets/fefa6b97-3857-4e10-b9f2-1e416b3dc0c2" />

<p align="right">
  <a href="./README.md">English</a> | <strong>Русский</strong>
</p>

<p align="center">
  <a href="https://github.com/RAprogramm/RustManifest/actions/workflows/ci.yml"><img src="https://github.com/RAprogramm/RustManifest/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/RAprogramm/RustManifest/blob/main/Cargo.toml"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2FRAprogramm%2FRustManifest%2Fmain%2FCargo.toml&query=workspace.package.version&label=version&logo=rust&color=blue" alt="Версия"></a>
  <a href="https://github.com/RAprogramm/RustManifest/blob/main/Cargo.toml"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2FRAprogramm%2FRustManifest%2Fmain%2FCargo.toml&query=workspace.package.rust-version&label=MSRV&logo=rust&color=blue" alt="MSRV"></a>
  <a href="https://github.com/RAprogramm/RustManifest/blob/main/Cargo.toml"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2FRAprogramm%2FRustManifest%2Fmain%2FCargo.toml&query=workspace.package.license&label=license&color=blue" alt="Лицензия"></a>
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

## Качество

Жёсткий CI: MSRV-гейт, clippy на `deny` (all/pedantic/nursery/cargo),
`cargo-audit`/`cargo-deny`, miri, санитайзеры, `cargo-careful`, фаззинг,
`cargo-geiger`, плюс самоанализ этого репозитория самим движком.
Лицензия MIT, соответствие REUSE 3.x.
