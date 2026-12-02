# Documentation audit / Аудит документации

Date / Дата: 2026-12-02. Branch / Ветка: dev-optimized.

## Ownership / Основное место хранения

| Material | Purpose / Назначение | Action / Действие |
|---|---|---|
| README.md, README-RU.md | Project passport / Паспорт | Rewritten against current code / Обновлены по коду |
| context/wiki | Current architecture / Текущая архитектура | Paired EN/RU topic pages; components and execution grouped without empty stubs / Тематические пары, без пустых страниц |
| context/decisions | Decision rationale / Обоснование решений | Numbers/statuses retained; measurements linked to benchmark record / Номера и статусы сохранены, замеры вынесены в стенд |
| context/issues/0001…0004 | Historical task snapshots / Снимки задач | Retained as records, not current architecture / Сохранены как история задач |
| bench/post-chunked | Measurement methodology and observations / Методика и наблюдения | Paired EN/RU record; missing metadata disclosed / Две версии, пробелы метаданных отмечены |
| nuxmv/*.smv | Executable bounded model / Исполняемая ограниченная модель | Linked, unchanged / Ссылки, без изменений |
| context/wiki/Node-API-first-contact.md | Original Russian learning journal / Русский учебный журнал | Retained; not a current architecture source / Сохранён, не источник текущего устройства |
| N0_NEXT_STEP.md | Local obsolete milestone note / Локальный устаревший план | Untracked, unchanged / Не отслеживается, не изменён |
| Local manifesto and communication rules | Owner's private instructions / Личные инструкции | Excluded from publication and edits / Не публикуются и не меняются |

## Deletion proposals — approval required / Предложения удаления — только после согласования

- N0_NEXT_STEP.md: obsolete TCP milestone; HTTP is now implemented. Propose retiring this local note, never deleting automatically. / Устаревший TCP-этап; предлагаю убрать локальную записку, автоматически не удалять.
- Node-API-first-contact.md: historical journal; propose removing it from the current Wiki after agreeing on archival treatment. It remains intact today. / Исторический журнал; предлагаю после согласования убрать из актуальной Wiki с определением архива. Пока файл сохранён.

No ADR, issue record or executable experiment is proposed for deletion. / ADR, тикеты и исполняемые эксперименты к удалению не предлагаются.

## Remaining gaps / Оставшиеся пробелы

GitHub Wiki publication is a separate operation: repository-relative code links must become main-repository URLs there. No remote Wiki edits or issue changes were made. / Публикация Wiki отдельна: ссылки на исходники переводятся в URL основного репозитория. Удалённая Wiki и тикеты не менялись.

Benchmark source provenance is incomplete where dirty files were copied into an older remote checkout; missing checksums, CPU and tool details are explicitly unknown. / При копировании грязных файлов в старый checkout происхождение сборок зафиксировано не полностью; checksum, CPU и версии не выдумывались.

Router documentation distinguishes the compiler/decoder sketch from the desired invariant and integrated routing. The decoder is not a complete route-selection API. / Компилятор и набросок декодера отделены от целевого инварианта и интеграции. Декодер пока не готовый интерфейс выбора маршрута.

## Completion policy / Правило завершения задачи

Check architecture changes, ADR needs, affected Wiki, measurements, new invariants, duplicates and EN/RU parity. Keep accepted decision history; superseding designs need a new linked ADR. Issue format: Goal, Context, Tasks, Acceptance Criteria, Related ADR, Results. / Проверять архитектуру, ADR, Wiki, замеры, инварианты, дубли и согласованность EN/RU. Принятые решения сохранять; замену оформлять новым связанным ADR. Формат тикета: Goal, Context, Tasks, Acceptance Criteria, Related ADR, Results.
