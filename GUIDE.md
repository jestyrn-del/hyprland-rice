# Arch Rice · руководство пользователя

Для двумерного холста выберите «01 Hyprland Canvas». В этом профиле Rice запускает Hyprland с плагином rice-canvas и оболочкой Monolith или Waybar. В отдельном режиме niri доступны прокручиваемые колонки и обзор окон. Как настроить уже установленный пункт SDDM, описано ниже.

На VirtualBox начните с Hyprland. Настройки по умолчанию рассчитаны на 1920×1080 при 60 Гц, масштаб 1 и программный рендеринг Mesa. Генератор проверен с Hyprland 0.56.2-4 и niri 26.04.

## Обновление установленного «01 Hyprland Canvas»

Используйте обычную учётную запись в Arch. Для сборки нужны Cargo, rustc, g++, make, pkgconf и заголовки установленного Hyprland. Для загрузки Monolith нужны curl и sha256sum. Выполняйте следующие команды по порядку, продолжайте только после успешного завершения каждой.

```sh
cd ~/hyprland-rice
git pull --ff-only
cargo build --release --locked
make -C plugins/canvas test
make -B -C plugins/canvas
./target/release/rice check canvas
./target/release/rice canvas setup
./target/release/rice canvas status
```

Команда `setup` выбирает Monolith. Если программа monolith-bar уже доступна, Rice использует её. Иначе на Linux x86_64 Rice скачает только monolith-bar 8.0.12 в `~/.local/bin` и проверит SHA-256 до установки. Полная установка Monolith описана в разделе 2.

Сохраните работу, выйдите через **Super+Shift+Escape** и снова выберите **01 Hyprland Canvas (VirtualBox, software)**. Перезагрузка конфига через hyprctl не заменяет процесс оболочки и загруженную библиотеку. Откройте **Super+Enter** и выполните `rice canvas status`. Ожидаются оболочка `monolith` и раскладка `rice-canvas`. Проверьте панель управления через **Super+D**, настройки через **Super+S**, обзор холста через **Super+O**. Чтобы применить тёмную тему Rice к существующим настройкам Monolith, выполните `rice style`.

| Команда для следующего входа через тот же пункт | Результат |
| --- | --- |
| `rice canvas use monolith` | Hyprland с холстом и Monolith |
| `rice canvas use waybar` | Hyprland с холстом, Waybar и SwayNC |
| `rice canvas use auto` | Monolith при наличии monolith-bar, иначе Waybar. Это исходная настройка |
| `rice canvas use niri` | Полная сессия niri с Monolith. Требуются niri и monolith-bar. Плагин Hyprland здесь не используется |

Выбор хранится в `~/.config/rice/canvas-session` или в каталоге XDG_CONFIG_HOME. При ошибке входа откройте TTY через Ctrl+Alt+F3, войдите под своим пользователем и выполните `~/hyprland-rice/target/release/rice canvas use waybar`. Если подозреваете проблему с плагином, для проверки из свободной TTY выполните `env LIBGL_ALWAYS_SOFTWARE=1 RICE_DISABLE_PLUGIN=1 ~/hyprland-rice/scripts/start-canvas`. Доступна также отдельная классическая сессия Hyprland.

## 1. Сборка

Команды подходят для Fish и Bash. Если репозиторий уже есть, перейдите в него и выполните `git pull --ff-only`. Для новой копии выполните `git clone https://github.com/jestyrn-del/hyprland-rice.git ~/hyprland-rice`.

Для сборки нужны Cargo, Rust от 1.85 и системный линковщик. На Arch их можно установить командой `sudo pacman -Syu --needed rust base-devel`. Ключ `-Syu` обновляет всю систему, включая Hyprland. Если важна точная версия в виртуальной машине, сделайте снимок перед обновлением.

```sh
cd ~/hyprland-rice
cargo build --release --locked
./target/release/rice packages
```

Последняя команда выводит план установки пакетов из профиля. Посмотрите его перед запуском `./target/release/rice packages --apply`. Эта команда запускает полное обновление Arch и установку через pacman с обычным подтверждением. Уже установленные зависимости можно проверить через `./target/release/rice doctor`.

## 2. Выбор оболочки

**Hyprland + Waybar** подходит для первого запуска с пакетами Arch. После установки из раздела 1 выполните `./target/release/rice doctor --waybar` и переходите к разделу 3. Для управления сетью и Bluetooth через меню нужны работающие службы NetworkManager и bluetooth. На машине с другим сетевым менеджером выберите подходящую службу до подключения.

**Hyprland + Monolith** и **niri + Monolith** используют панель, док и уведомления Monolith. Для них выполните установку ниже.

Если у вас уже есть полная установка Monolith с программой `monolith-bar`, перейдите к проверке. Rice ищет её в PATH и в `~/.local/bin`.

Для полноценной установки со вспомогательными программами, ресурсами и PAM для блокировки экрана используйте [инструкцию Monolith](https://github.com/apolloKapa/monolith#install). Сначала сохраните пользовательские конфиги. В установщике выберите niri, сохранение своих настроек и сторонних оболочек (Keep), отключите замену экрана входа. На этапе просмотра плана проверьте список файлов и пакетов. Установщик Monolith может самостоятельно запустить оболочку и историю буфера. В VirtualBox для первого теста удобнее следующий вариант.

### Быстрый тест панели на x86_64

Для проверки интерфейса в чистой учётной записи можно установить только файл из [выпуска 8.0.12](https://github.com/apolloKapa/monolith/releases/tag/v8.0.12). Команды ниже записывают бинарник в `~/.local/bin`, если его там ещё нет. Сверка SHA-256 идёт до установки.

```sh
cd ~/hyprland-rice
curl -fL https://github.com/apolloKapa/monolith/releases/download/v8.0.12/monolith-bar-x86_64-linux -o target/monolith-bar
echo 'e513e6f7ce02be4e56e07cb3a4c11efe89fdc41a4063034e2bc6d2f6e025c59c  target/monolith-bar' | sha256sum -c - && test ! -e ~/.local/bin/monolith-bar && install -Dm755 target/monolith-bar ~/.local/bin/monolith-bar
```

Часть виджетов и интеграций требует файлов полной установки. В Hyprland Canvas комбинации Super+R и Super+Shift+R запускают Rofi, Super+L запускает Hyprlock. В других профилях с Monolith для блокировки экрана через Super+L сначала настройте PAM через полный установщик Monolith и проверьте разблокировку в тестовой сессии.

### Просмотр niri без выхода из Canvas

После установки niri и Monolith в графической сессии с Waybar выполните:

```sh
cd ~/hyprland-rice
./target/release/rice preview niri
```

Откроется отдельное окно с настоящей сессией niri и панелью Monolith. При первом запуске закройте справку клавишей Esc и пройдите или пропустите знакомство с Monolith. Щёлкните внутри окна. Во вложенном режиме niri использует **Alt** вместо Super. Попробуйте Alt+Enter, Alt+Shift+Enter, Alt+D для управления, Alt+O для обзора и Alt+C для закрытия активного приложения. Alt+Shift+Escape завершает вложенную сессию. Основная сессия остаётся открытой.

Просмотр не запускает повторно VBoxClient и запись истории буфера. Настройки Monolith и системные действия общие с основной учётной записью. Для входа в niri как основной рабочий стол используйте раздел 4.

## 3. Проверка и первый вход

```sh
cd ~/hyprland-rice
./target/release/rice doctor --waybar
./target/release/rice check hyprland
./target/release/rice check niri
```

Проверяйте `doctor` для Monolith или `doctor --waybar` для Waybar. Отсутствие серверов разработки допускается. Команды check передают временные файлы штатным валидаторам. Код возврата 0 означает успех. В Fish его показывает `echo $status`.

Сохраните работу и завершите графическую сессию. Перейдите в TTY через Ctrl+Alt+F3 и войдите обычным пользователем. Для первого запуска выполните одну команду.

```sh
~/hyprland-rice/target/release/rice start hyprland --waybar --software
```

Нажмите Super+Shift+Enter дважды. Две колонки должны появиться рядом. Переведите фокус стрелкой с Super. Проверьте Super+R, Super+D и Super+S. Откройте руководство через Super+F1, закройте его клавишей q. Выйдите через Super+Shift+Escape. Для Hyprland с Monolith уберите `--waybar`. Профиль niri запускается из TTY командой `~/hyprland-rice/target/release/rice start niri --software`. На физической машине с работающим драйвером используйте `--gpu`.

## 4. Вход через SDDM

**Если вы уже используете «01 Hyprland Canvas»**, достаточно выполнить шаги обновления в начале руководства. Скрипт входа запускает локальную сборку `target/release/rice`. Она создаёт конфиг композитора и приложений в XDG_RUNTIME_DIR, проверяет его и добавляет каталог сборки в PATH. Если сборка отсутствует или устарела, остаётся резервный запуск старого Lua из репозитория. Для обоев и снимков нужны пакеты `rofi awww grim slurp libnotify`.

### Профили «Rice · Hyprland» и «Rice · niri»

После успешной проверки из TTY установите бинарник и выберите файлы сессий. Для render нужен новый каталог. При повторном экспорте используйте другое имя. Выполняйте следующие команды по очереди после успешного завершения предыдущей.

```sh
cd ~/hyprland-rice
./target/release/rice render target/sddm
sudo install -Dm755 target/release/rice /usr/local/bin/rice
sudo install -Dm644 -t /usr/share/wayland-sessions target/sddm/rice-waybar.desktop
```

Выберите «Rice · Hyprland + Waybar» в SDDM. Если установили Monolith, добавьте его профили командой `sudo install -Dm644 -t /usr/share/wayland-sessions target/sddm/rice-hyprland.desktop target/sddm/rice-niri.desktop`. Все пункты запускают /usr/local/bin/rice. После изменения профиля пересоберите и повторите установку бинарника. Экспортированные Lua и KDL нужны для просмотра. При входе Rice сам создаёт актуальный файл в XDG_RUNTIME_DIR, проверяет его и передаёт композитору по абсолютному пути.

## 5. Повседневные действия

Super — клавиша с логотипом Windows.

| Клавиши | Действие |
| --- | --- |
| Super+R / Super+Shift+R | Поиск приложений / выбор открытого окна |
| Super+D / Super+S | Быстрые действия / настройки оболочки или панель SwayNC |
| Super+Enter | Kitty с Fish на холсте с плагином или плавающее окно в обычном профиле |
| Super+Shift+Enter | Терминал в колонке |
| Super+N / Super+B / Super+E | Neovim / Zen или Firefox / Yazi |
| Super+Space | Переход между US и RU |
| Super+V | История буфера |
| Super+Shift+N | Уведомления и боковая панель |
| Super+W / Super+Shift+W | Выбрать обои по миниатюре / поставить следующие |
| Super+Print / Super+Shift+Print | Снимок экрана / выбор области |
| Super+C | Закрыть активное окно |
| Super+стрелка | Сменить фокус |
| Super+Shift+стрелка | Переместить окно или колонку |
| Super+Ctrl+стрелка | Изменить размер с шагом 30 пикселей |
| Super+Shift+V | Перевести окно между лентой и плавающим режимом |
| Super+L | Блокировка через Hyprlock в Hyprland Canvas и Waybar или через Monolith с настроенным PAM |
| Super+F1 | Открыть это руководство. Поиск через /, выход через q |
| Super+Shift+Escape | Завершить сессию |

В Waybar нажмите «Меню», чтобы найти приложение. Правая кнопка открывает список окон. Колесо над громкостью регулирует звук, левая кнопка выключает динамики, правая открывает микшер. Щелчок по языку меняет раскладку. Часы переключают формат по клику, календарь открывается при наведении. Кнопка «Уведомления» открывает SwayNC, правая кнопка переключает «Не беспокоить». Кнопка «Управление» запускает меню `rice controls`. В нём можно отключить микрофон, настроить сеть или заблокировать экран.

В Hyprland нажмите Super+M для разворота с видимой панелью, Super+F для полного экрана и Super+K для возврата в ленту. Зажмите Super и тяните окно левой кнопкой мыши, правой меняйте размер.

В niri Super+O открывает обзор. Super+K центрирует колонку. Super+M переключает разворот колонки, Super+F переключает полный экран. Чтобы вернуться, нажмите ту же комбинацию повторно. Стрелки вверх и вниз работают внутри колонки. В профилях Rice используется горизонтальная прокрутка. Двумерный холст с масштабированием доступен отдельно в экспериментальном профиле Canvas с плагином.

### Холст в «01 Hyprland Canvas»

После обновления выполните `make -C plugins/canvas test` и `make -B -C plugins/canvas` из каталога проекта и заново войдите в Canvas. Проверьте `hyprctl plugin list` (rice-canvas 0.3) и `hyprctl getoption general:layout` (rice-canvas). Команда `rice check canvas` проверяет синтаксис конфига. Окончательно подтвердить загрузку плагина можно только внутри сессии. Пока Hyprland не зарегистрировал rice-canvas, работает запасная горизонтальная лента scrolling без масштабирования.

Выйдите из разворота через Super+K. Нажмите Super+O для обзора всего холста. Удерживайте Super и перетащите окно левой кнопкой. Правая кнопка меняет размер. Колесо с Super приближает или отдаляет область под курсором, клавиши минус и равно с Super меняют масштаб вокруг центра. Super+0 возвращает 100%. Super+Alt+стрелки сдвигают камеру. На 50% видна вся область и камера упирается в её границы. Если окно не двигается вместе с остальными, проверьте `hyprctl activewindow`. При `floating: 1` верните его на холст через Super+Shift+V.

### Обои и снимки экрана

Откройте галерею через Super+W. Выберите миниатюру мышью или стрелками и нажмите Enter. Поиск работает по названию. Esc закрывает галерею. На Waybar левая кнопка мыши по кнопке «Обои» открывает выбор, правая ставит следующие обои. Галерея доступна и через Super+D в профиле Waybar.

Шесть фонов KDE и уменьшенные копии встроены в Rice и работают без сети. Свои JPEG, PNG и WebP положите в `~/Pictures/Wallpapers` или укажите каталог через `RICE_WALLPAPERS` перед входом. Галерея читает файлы верхнего уровня при открытии. Для одного файла можно сразу выполнить команду:

```sh
rice wallpaper list
rice wallpaper set "$HOME/Pictures/Wallpapers/Северное море.jpg"
rice wallpaper next
```

Оставьте выбранный файл на месте. В Waybar фон показывает awww. Ссылка `$XDG_DATA_HOME/rice/wallpapers/current` (обычно `~/.local/share/rice/wallpapers/current`) сохраняет выбор. Если при входе файла уже нет, Rice покажет «Горный вечер». Monolith хранит собственный выбор в wallpaper.path. Его индивидуальные настройки для отдельных мониторов имеют приоритет. Авторство и лицензии указаны в [каталоге обоев](assets/wallpapers/README.md).

В Hyprland снимки через `rice screenshot` и `rice screenshot area` сохраняются в `~/Pictures/Screenshots`. Для другой папки задайте абсолютный путь в `GRIM_DEFAULT_DIR`. Esc отменяет выделение. В niri открывается штатный интерфейс снимков или сохраняется активный экран. Niri также копирует снимок в буфер.

В режиме `--software` смена обоев awww мгновенная, анимации композитора отключены, Fish показывает ветку Git без проверки изменений файлов. Часы Waybar обновляются раз в минуту.

## 6. Настройка

В Monolith откройте Super+S для изменения панели, дока и обоев. Команда `rice style` записывает настройки через `monolith-bar set`. Она задаёт тёмный режим, Noto Sans, радиус углов, отступ панели, 24-часовые часы с днём недели и уведомления справа вверху. Размытие выключено. До установки в /usr/local/bin используйте путь `./target/release/rice` из корня проекта.

Общие настройки хранятся в `src/profile.rs`. Файл компилируется вместе с Rice.

- MONITOR, SCALE и NIRI_OUTPUT задают видеорежим, масштаб и выход niri. Узнать имя выхода можно через `niri msg outputs` или `hyprctl monitors` в соответствующей сессии.
- GAP, RADIUS, BORDER, ACCENT и INACTIVE задают геометрию и цвета. Цвета BACKGROUND, SURFACE и TEXT управляют фоном и текстом приложений. Укажите шесть цифр RGB без знака #.
- KEYMAP задаёт раскладки. SOFTWARE_RENDERING выбирает программный рендеринг по умолчанию, в том числе для SDDM.
- LAUNCH связывает клавиши с программами. Например, для Chromium замените строку браузера на `("B", &["chromium"]),` и обновите PACKAGES. Каждый аргумент пишется отдельно.
- BAR_POSITION задаёт сторону панели в Monolith. BAR_HEIGHT задаёт высоту Waybar. На программном рендеринге отключены анимации, тени и размытие Hyprland.

После правок выполните сборку, обе проверки из раздела 3 и установку обновлённого бинарника из раздела 4. Войдите в сессию заново. Управляйте раскладками, монитором и клавишами композитора через профиль Rust. Графический редактор Monolith может записывать эти параметры в свои стандартные пути.

### Терминал и файлы

Rice распаковывает шаблоны из бинарника в каталог `$RICE_CONFIG` на время сессии. Kitty использует JetBrainsMono Nerd Font, Fish показывает путь, ветку Git и код ошибки. Команда `n файл` запускает Neovim. В Yazi клавиша Enter открывает файл, точка переключает скрытые файлы, q закрывает менеджер. Для запуска с собственными конфигами Kitty, Fish, Neovim и Yazi используйте `env RICE_USER_APPS=1 rice start hyprland --waybar`.

### Neovim и разработка

Для встроенного LSP нужен Neovim 0.11+. Чтобы увидеть список зависимостей, выполните `rice packages dev`. Для установки выполните команды ниже. Первая обновит Arch через pacman. Вторая установит C#-сервер для текущего пользователя. Если он уже установлен, используйте `dotnet tool update --global csharp-ls`.

```sh
rice packages dev --apply
dotnet tool install --global csharp-ls
rice doctor --waybar
```

- **React**. Откройте .jsx или .tsx в проекте с package.json, jsconfig.json или tsconfig.json. Для типизации нужны зависимости самого проекта. Сервер typescript-language-server обслуживает JS и TS, отступ равен двум пробелам.
- **C#**. Откройте .cs внутри проекта .csproj или решения .sln/.slnx. Для csharp-ls 0.30 нужен .NET 11. Neovim также ищет сервер в ~/.dotnet/tools.
- **Rust**. Откройте .rs в каталоге с Cargo.toml. Используются rust-analyzer и установленный Rust toolchain.
- Выполните `:checkhealth vim.lsp` для проверки клиента. `gd` открывает определение, `gr` показывает использования, `K` открывает справку. В режиме ввода Ctrl+Space вызывает дополнение, Ctrl+Y принимает выбор. В обычном режиме пробел, затем r переименовывает символ, a открывает действия, d показывает диагностику, f форматирует при поддержке сервером, w сохраняет и e открывает файлы.

### Zen Browser

Super+B ищет zen-browser, zen и Flatpak app.zen_browser.zen, затем запускает Firefox. Для установки Zen через Flatpak на Arch выполните следующие команды.

```sh
sudo pacman -Syu --needed flatpak
flatpak install --user https://flathub.org/repo/appstream/app.zen_browser.zen.flatpakref
rice browser
```

Откройте `about:support` в Zen и найдите каталог текущего профиля. В `about:config` выставьте `toolkit.legacyUserProfileCustomizations.stylesheets` в true. Закройте браузер и выполните `rice zen "/полный/путь/к/профилю"`, подставив каталог с prefs.js. После запуска проверьте цвет боковой панели, активной вкладки и адресной строки. Команда создаёт chrome/userChrome.css только при отсутствии файла. Если у вас есть свои стили, объедините их вручную с `apps/zen/userChrome.css` из экспорта `rice render`. Чтобы откатить оформление, переименуйте созданный файл и перезапустите Zen.

## 7. Если что-то пошло не так

**Снова появляется SDDM.** Выберите ранее работавший профиль или войдите через TTY. Выполните `rice doctor`, затем `rice check hyprland` и `rice start hyprland --software > ~/rice.log 2>&1`. Для профиля Waybar добавьте флаг `--waybar` перед перенаправлением вывода. При возврате в консоль откройте `tail -60 ~/rice.log`. Для niri замените имя профиля в обеих командах.

**XDG_RUNTIME_DIR отсутствует.** Войдите прямо в TTY под своей учётной записью, проверьте `echo $XDG_RUNTIME_DIR`. Ожидается каталог вида /run/user/1000. Запуск через sudo меняет окружение пользователя.

**Панель Waybar отсутствует.** Проверьте `echo $RICE_SHELL`, `pgrep -a -x waybar`, `pgrep -a -x swaync`. Если панель завершилась, её можно запустить командой `waybar -c "$RICE_CONFIG/waybar/canvas.jsonc" -s "$RICE_CONFIG/waybar/style.css"`.

**Панель Monolith отсутствует.** Откройте Kitty через Super+Enter и выполните `pgrep -a -x monolith-bar`. Если процесс завершился, запустите `monolith-bar` для просмотра ошибки. В профилях Rice оболочка запускается напрямую, поэтому дополнительные программы из автозапуска установщика Monolith могут требовать отдельной настройки.

**Буфер VirtualBox.** Включите двунаправленный обмен на стороне виртуальной машины. Проверьте `ls -l /dev/vboxuser` и `pgrep -a -x VBoxClient`. Rice запускает VBoxClient при доступе пользователя на чтение и запись. В VM автоматическая запись истории отключена, поэтому Super+V может показывать пустой список. Обычная вставка в Kitty выполняется через Ctrl+Shift+V. При зависаниях проверьте `pgrep -a -x wl-paste` и автозапуск других менеджеров буфера. На физической машине для запуска без истории используйте `env RICE_CLIPBOARD_HISTORY=0 rice start hyprland --gpu`.

**Возврат к прежнему рабочему столу.** Выйдите и выберите прежнюю сессию в SDDM. Для удаления добавленных пунктов удалите соответствующие файлы rice-waybar.desktop, rice-hyprland.desktop и rice-niri.desktop из /usr/share/wayland-sessions. Установленный бинарник Rice находится в /usr/local/bin/rice.
