# Development

[English](Development.md) · [Главная](Home-RU.md)

Нужны Rust/Cargo с edition 2024, Node.js, make и Linux-сборка shared library для текущего Makefile. Из корня: cargo check --workspace; cargo run -p runner; make build. Затем node src/node/main.js и в другом терминале node src/node/client.js. Порт 9092. Клиент/сервер — демонстрации, не готовое HTTP-приложение.

Интеграционные проверки находятся в main runner; один cargo test их не запускает. Декодер router — WIP: успешная компиляция не заменяет проверку результата.

README — паспорт; Wiki — текущее знание; ADR — причины решений; issues — задачи; bench — измерения; Git — история. Завершая работу, проверяем изменения архитектуры, необходимость ADR, Wiki, замеры, инварианты и дублирование. Версии EN/RU обновляем вместе. Исходники меняем только по разрешению владельца.

Формат тикета: Goal, Context, Tasks, Acceptance Criteria, Related ADR, Results. После завершения переносим актуальное знание в документацию, тикет сохраняем как запись задачи.

context/wiki — локальное зеркало Wiki. Markdown-ссылки относительные; ссылки на код/ADR при публикации в отдельный GitHub Wiki-репозиторий надо преобразовать в URL основного репозитория. Эта задача автоматически ничего не публикует.

[Аудит документации](../documentation-audit.md)
