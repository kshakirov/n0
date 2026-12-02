# N0

[English](README.md) · [Wiki](context/wiki/Home-RU.md) · [GitHub Wiki](https://github.com/kshakirov/n0/wiki)

Экспериментальный байтовый сервер: TCP-сеть Node.js и HTTP-ядро Rust через N-API. Fixed и chunked обрабатываются потоково с блочным копированием. URI Router — отдельный прототип, пока не часть HTTP-пути.

## Паспорт Computer Science

| Компонент | Модель |
|---|---|
| HTTP Request Parser | Конечное управление с регистрами |
| HTTP Body Parser | Потоковый автомат с блочной обработкой данных |
| URI Router | Остаточные языки, переписывание векторов, фильтрация альтернатив — эксперимент |
| Network Runtime | Событийное исполнение |

## Стек и архитектура

Node.js (`node:net`), Rust (edition 2024), napi-rs, Cargo workspace; ограниченная модель тела nuXmv.

```text
TCP → Node Buffer/состояние/арена → N-API → автоматы заголовков/тела Rust
                             ← порции тела и новое состояние ←
Прототип Router → отдельный Rust runner (не подключён к HTTP)
```

## Быстрый старт

Нужны Rust/Cargo, Node.js и make; текущий Makefile рассчитан на Linux shared library. Из корня:

```sh
cargo check --workspace
cargo run -p runner
make build
node src/node/main.js
# В другом терминале:
node src/node/client.js
```

Демо слушает 9092 и возвращает порции тела, это не production HTTP-сервер ответов. Полная поддержка HTTP и обработка произвольного ошибочного ввода не заявляются.

[Архитектура](context/wiki/Architecture-RU.md) · [Память](context/wiki/Memory-Model-RU.md) · [Решения](context/decisions/README.md) · [Замеры](bench/post-chunked/README.md)
