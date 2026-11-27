# Arbi

Arbi (arbi-terminal) — локальный терминал для самостоятельной торговли спредами через Finam Trade API
с использованием данных Spread Insight. Написан на Rust; интерфейс построен
на GPUI Kit, локальные данные хранятся в SQLite.

[Сайт проекта](https://arbi-terminal.ru) ·
[Руководство пользователя и быстрый старт](https://arbi-terminal.ru/docs)

Терминал позволяет просматривать спреды, графики и синтетический стакан,
создавать торговые циклы с условиями входа, Take Profit и Stop Loss,
отслеживать заявки, сделки и результаты торговли.

**Программа может автоматически отправлять реальные торговые заявки.**
Перед использованием ознакомьтесь с [уведомлением о рисках](DISCLAIMER.ru.md).

## Установка и первый запуск

Готовые сборки и инструкции для доступных платформ размещаются в разделе
[**Releases**](https://github.com/arbi-terminal/arbi-terminal/releases) этого репозитория. Распакуйте сборку для своей ОС; на macOS
перенесите приложение `.app` в папку «Программы».

Подробная инструкция: [быстрый старт](https://arbi-terminal.ru/docs).

Для работы нужны доступ к Spread Insight и его API-ключ, а также счёт Финам
с доступом к Finam Trade API и соответствующий API-ключ. Условия доступа
к этим сервисам определяются их поставщиками.

1. Откройте **Настройки → Настройки API**.
2. Сохраните ключ **Finam Trade API** и выберите торговый счёт.
3. Сохраните ключ **Spread Insight**.
4. Выберите спред, проверьте состав и размеры синтетического лота,
   направление и параметры заявок перед запуском торговли.

API-ключи сохраняются в системном хранилище учётных данных.
ОС может запросить разрешение на доступ к нему. При работе с Finam Trade API
и Spread Insight передаются данные, необходимые для авторизации, получения
информации и выполнения торговых операций в рамках соответствующих API.
Условия использования этих сервисов и обработки ими данных определяются
документами соответствующих поставщиков.

## Сборка из исходников

Установите актуальную стабильную версию Rust через [rustup](https://rustup.rs/).
Cargo установится вместе с Rust и загрузит зависимости, зафиксированные в `Cargo.lock`.
Для сборки нужна полная копия репозитория и системные инструменты для вашей ОС.

- **macOS 15 и новее.** Установите Xcode Command Line Tools (`xcode-select --install`).
- **Windows 10 и новее.** Используйте Rust с MSVC и Visual Studio Build Tools
  с компонентами C++ и Windows SDK, в который входит `fxc.exe`. Для сборки на
  ARM64 также нужен `clang-cl`.
- **Linux.** Установите компилятор C с компоновщиком, `pkg-config` и пакеты
  разработки для OpenSSL, Fontconfig, XCB и xkbcommon с поддержкой X11.
  Например, в Ubuntu 24.04 подойдут `build-essential`, `pkg-config`,
  `libssl-dev`, `libfontconfig-dev` и `libxkbcommon-x11-dev`.

Для запуска на Linux нужна графическая сессия Wayland или X11 и рабочий драйвер
с поддержкой Vulkan или OpenGL. Для хранения API-ключей используется Secret Service.

Из корня репозитория:

```sh
cargo build --release --locked
cargo run --release --locked
```

Исполняемый файл находится по пути `target/release/trading-terminal` на macOS и Linux
или `target/release/trading-terminal.exe` на Windows. Упаковка `.app`
и установочных архивов выполняется отдельно.

Для проверки бэкенда: `cargo test --locked -p backend`.

## Настройки и логи

Терминал автоматически создаёт каталоги базы данных и логов. Файл
`config.toml` нужен только для изменения настроек логирования. Пути по умолчанию зависят от ОС.

| ОС | Файл настроек | Файл базы данных | Каталог логов |
| --- | --- | --- | --- |
| Linux | `~/.config/trading-terminal/config.toml` | `~/.local/share/trading-terminal/db/trading-terminal.sqlite` | `~/.local/state/trading-terminal/logs/` |
| macOS | `~/Library/Application Support/trading-terminal/config.toml` | `~/Library/Application Support/trading-terminal/db/trading-terminal.sqlite` | `~/Library/Logs/trading-terminal/` |
| Windows | `%APPDATA%\trading-terminal\config\config.toml` | `%LOCALAPPDATA%\trading-terminal\data\db\trading-terminal.sqlite` | `%LOCALAPPDATA%\trading-terminal\logs\` |

Если приложение завершается до открытия окна, проверьте самый свежий файл
`trading-terminal.YYYY-MM-DD.log` в каталоге логов.
Ошибки чтения `config.toml` и инициализации логирования выводятся в стандартный
поток ошибок (`stderr`).

## Структура репозитория

| Каталог | Содержимое |
| --- | --- |
| `crates/app` | Запуск приложения, конфигурация и логирование |
| `crates/backend` | Торговая логика, интеграции, хранение данных и миграции |
| `crates/frontend` | Основной интерфейс |

## Обратная связь

Ошибки и предложения оставляйте в [**Issues**](https://github.com/arbi-terminal/arbi-terminal/issues).
Указывайте версию программы, ОС и шаги воспроизведения.
Не публикуйте API-ключи, токены и конфиденциальные сведения о счетах и торговле.

Официальный контакт: [arbi.terminal@gmail.com](mailto:arbi.terminal@gmail.com).

## Лицензия

Собственный код проекта распространяется по [Apache License 2.0](LICENSE).
Доступен [справочный русский перевод](LICENSE.ru.md); юридически определяющим
является английский текст. Лицензии сторонних компонентов сохраняют силу;
сведения о них и найденные тексты собраны в [сторонних уведомлениях](NOTICE.md).

Риски использования описаны в [русском уведомлении](DISCLAIMER.ru.md).
