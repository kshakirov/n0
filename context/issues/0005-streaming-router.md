# #5 — Потоковый маршрутизатор / Streaming router

Источник: https://github.com/kshakirov/n0/issues/5
Status: OPEN. ADR: [ADR-002](../decisions/README.md). Branch: dev-optimized.

Продолжаю эксперимент ADR-002: компилирую байтовые маршруты с резервом 128 байтов и суффиксом имён параметров. Декодер перезаписывает рабочие копии, отбрасывает несовместимые альтернативы и на слэше удаляет лишний резерв с пересчётом смещения. Проверил параметр посередине и две альтернативы — буквальную и параметризованную.

Дальше сохраню исходный RouteID, доведу полное совпадение и конечный параметр. План конфликтов: u128, младшие 64 бита для статики, старшие для параметров; статика приоритетна. Для параметров пересекаю попадания с масками по числу параметров и предпочитаю меньшее число. Равенство пока оставляю конфликтом. Кодирование и правила ещё не реализованы; ADR-002 остаётся Proposed.

EN: I am prototyping byte-vector route matching. Middle-parameter trimming and simultaneous literal/parameter alternatives are checked. Next: stable RouteIDs, full acceptance and final parameters, then u128 hit masks with static precedence and parameter-count masks. Ties remain unresolved; this plan is not implemented or benchmarked.
