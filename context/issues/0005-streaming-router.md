# #5 — Потоковый маршрутизатор / Streaming router

## 2026-12-10 — PBM integration

Связал компиляцию маршрутов, декодер и PBM. Добавил исходный RouteID четвёртым байтом и routes_to_active_word для построения u128; решатель по-прежнему принимает активное слово и отдельную ленту фактов. Проверка конфликта: ID 3 и 4 → A=24 → PBM=16, побеждает статика ID 4.

В ADR-002 добавил RU/EN-дополнение: вместо двух половин и числа параметров использую 128 индексов и позиционные веса PBM. RouteID будет индексом handlers в JS, без отдельного байта ссылки на функцию. JS-вызов пока не подключён. Полное принятие маршрута, конечные параметры и проверки ограничений ещё впереди.

EN: Connected compilation, candidate decoding and PBM with stable RouteIDs and a u128-word helper. The checked conflict resolves 24 to 16. Appended bilingual ADR-002 amendment; general acceptance and JS dispatch remain unfinished.

## 2026-12-15 — N-API Router

Добавил N-API-класс `Router`: он компилирует маршруты при создании, хранит таблицы в Rust, а `route(uri)` возвращает RouteID после PBM. Исправил проход по битам результата. Runner-проверки разложил по темам. Сборка проходит; остался прежний warning в PBM про неиспользуемую переменную `fact`.

Дальше подключить `Router` к Node-запросу и вызвать JS-обработчик по RouteID. Полное принятие URI и дополнительные проверки ещё впереди.

EN: Added an N-API `Router` class that compiles routes once, keeps the tables in Rust, and returns winning RouteIDs from `route(uri)` through PBM. Fixed winner-bit iteration and grouped runner checks by topic. Workspace check passes; PBM still has an existing unused-variable warning for `fact`.

Next: connect `Router` to Node requests and dispatch to the JS handler by RouteID. Full URI acceptance and further checks remain open.

## Пробный вызов из Node.js / Node.js smoke run

Прогнал цепочку Node.js → N-API → Rust `Router` с путём, заданным прямо в JS.

- [ ] Сохранить начало и длину URI при разборе строки запроса. Передать в `Router` срез накопленного буфера заголовков.
- [ ] Проверять полное совпадение перед PBM. Если вход закончился, а у кандидата остался обязательный суффикс, исключить кандидата.

EN: Ran the Node.js → N-API → Rust `Router` path with a hardcoded URI.

- [ ] Record the URI start and length while parsing the request line. Pass a slice of the accumulated header buffer to `Router`.
- [ ] Require a full match before PBM. Drop candidates that still have a required suffix when the input ends.

Источник: https://github.com/kshakirov/n0/issues/5
Status: OPEN. ADR: [ADR-002](../decisions/README.md). Branch: dev-optimized.

Продолжаю эксперимент ADR-002: компилирую байтовые маршруты с резервом 128 байтов и суффиксом имён параметров. Декодер перезаписывает рабочие копии, отбрасывает несовместимые альтернативы и на слэше удаляет лишний резерв с пересчётом смещения. Проверил параметр посередине и две альтернативы — буквальную и параметризованную.

Дальше сохраню исходный RouteID, доведу полное совпадение и конечный параметр. План конфликтов: u128, младшие 64 бита для статики, старшие для параметров; статика приоритетна. Для параметров пересекаю попадания с масками по числу параметров и предпочитаю меньшее число. Равенство пока оставляю конфликтом. Кодирование и правила ещё не реализованы; ADR-002 остаётся Proposed.

EN: I am prototyping byte-vector route matching. Middle-parameter trimming and simultaneous literal/parameter alternatives are checked. Next: stable RouteIDs, full acceptance and final parameters, then u128 hit masks with static precedence and parameter-count masks. Ties remain unresolved; this plan is not implemented or benchmarked.
