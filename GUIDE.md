# Arch Rice · руководство пользователя

Рабочий стол использует Hyprland, Waybar, Rofi и SwayNC. Для двумерного холста выберите «01 Hyprland Canvas».

На VirtualBox начните с Hyprland. Настройки по умолчанию рассчитаны на 1920×1080 при 60 Гц, масштаб 1 и программный рендеринг Mesa. Генератор проверен с Hyprland 0.56.2-4.

## Обновление установленного «01 Hyprland Canvas»

Используйте обычную учётную запись в Arch. Для сборки нужны Cargo, rustc, g++, make, pkgconf и заголовки установленного Hyprland.

```sh
cd ~/hyprland-rice
git pull --ff-only
cargo build --release --locked
make -C plugins/canvas test
make -B -C plugins/canvas
./target/release/rice check canvas
sudo ./scripts/install-sddm-profiles
./target/release/rice canvas status
```

Сохраните работу, выйдите через **Super+Shift+Escape** и выберите **01 Hyprland Canvas (VirtualBox, software)**. Проверьте `rice canvas status` и `hyprctl plugin list`. Старые настройки выбора оболочки игнорируются. Для запуска без плагина из свободной TTY выполните `env LIBGL_ALWAYS_SOFTWARE=1 RICE_DISABLE_PLUGIN=1 ~/hyprland-rice/scripts/start-canvas`.

## Экран входа и блокировка

После `sudo ./scripts/install-sddm-profiles` оба пункта **Hyprland (VirtualBox, software)** и **01 Hyprland Canvas** открывают один холст с Waybar, SwayNC и восстановлением обоев. Для возврата к dwindle есть **Hyprland Classic (rescue, software)**. Стандартную сессию из пакета Hyprland установщик не меняет.

![Rice Summit в тестовом SDDM](assets/sddm-preview.png)

Пример из тестовой среды. Список сессий на вашем компьютере формирует SDDM. Для просмотра темы Qt 6 выполните `./scripts/sddm-theme preview` из корня проекта без sudo. Закройте тестовое окно через Super+C, не вводя пароль. Для установки выполните `sudo ./scripts/sddm-theme install`. Тема применяется при следующем запуске SDDM. Сохраните работу перед перезагрузкой. При наличии Current в /etc/sddm.conf проверьте его значение, этот файл имеет приоритет.

Для отката из TTY (Ctrl+Alt+F3) войдите в систему и выполните `sudo ~/hyprland-rice/scripts/sddm-theme disable`. После перезагрузки вернётся прежняя тема. Скрипт управляет только собственным файлом /etc/sddm.conf.d/90-rice-summit.conf. Внутри Hyprland нажмите **Super+L** для блокировки через Hyprlock.

## 1. Сборка

Команды подходят для Fish и Bash. Если репозиторий уже есть, перейдите в него и выполните `git pull --ff-only`. Для новой копии выполните `git clone https://github.com/jestyrn-del/hyprland-rice.git ~/hyprland-rice`.

Для сборки нужны Cargo, Rust от 1.85 и системный линковщик. На Arch их можно установить командой `sudo pacman -Syu --needed rust base-devel`. Ключ `-Syu` обновляет всю систему, включая Hyprland. Если важна точная версия в виртуальной машине, сделайте снимок перед обновлением.

```sh
cd ~/hyprland-rice
cargo build --release --locked
./target/release/rice packages
```

Последняя команда выводит план установки пакетов из профиля. Посмотрите его перед запуском `./target/release/rice packages --apply`. Эта команда запускает полное обновление Arch и установку через pacman с обычным подтверждением. Уже установленные зависимости можно проверить через `./target/release/rice doctor`.

## 2. Панель Waybar

**Hyprland + Waybar** подходит для первого запуска с пакетами Arch. После установки из раздела 1 выполните `./target/release/rice doctor --waybar` и переходите к разделу 3. Для управления сетью и Bluetooth через меню нужны работающие службы NetworkManager и bluetooth. На машине с другим сетевым менеджером выберите подходящую службу до подключения.

## 3. Проверка и первый вход

```sh
cd ~/hyprland-rice
./target/release/rice doctor --waybar
./target/release/rice check hyprland
./target/release/rice check canvas
```

Отсутствие серверов разработки допускается. Команды check передают временные файлы штатным валидаторам. Код возврата 0 означает успех. В Fish его показывает `echo $status`.

Сохраните работу и завершите графическую сессию. Перейдите в TTY через Ctrl+Alt+F3 и войдите обычным пользователем. Для первого запуска выполните одну команду.

```sh
~/hyprland-rice/target/release/rice start hyprland --waybar --software
```

Нажмите Super+Shift+Enter дважды. Две колонки должны появиться рядом. Переведите фокус стрелкой с Super. Проверьте Super+R, Super+D и Super+S. Откройте руководство через Super+F1, закройте его клавишей q. Выйдите через Super+Shift+Escape.

## 4. Вход через SDDM

**Если вы уже используете «01 Hyprland Canvas»**, достаточно выполнить шаги обновления в начале руководства. Скрипт входа запускает локальную сборку `target/release/rice`. Она создаёт конфиг композитора и приложений в XDG_RUNTIME_DIR, проверяет его и добавляет каталог сборки в PATH. Если сборка отсутствует или устарела, остаётся резервный запуск старого Lua из репозитория. Для обоев и снимков нужны пакеты `rofi awww grim slurp libnotify`.

### Профиль «Rice · Hyprland + Waybar»

После успешной проверки из TTY установите бинарник и выберите файлы сессий. Для render нужен новый каталог. При повторном экспорте используйте другое имя. Выполняйте следующие команды по очереди после успешного завершения предыдущей.

```sh
cd ~/hyprland-rice
./target/release/rice render target/sddm
sudo install -Dm755 target/release/rice /usr/local/bin/rice
sudo install -Dm644 -t /usr/share/wayland-sessions target/sddm/rice-waybar.desktop
```

Выберите «Rice · Hyprland + Waybar» в SDDM. После пересборки обновите /usr/local/bin/rice для этого пункта.

## 5. Повседневные действия

Super — клавиша с логотипом Windows.

| Клавиши | Действие |
| --- | --- |
| Super+R / Super+Shift+R | Поиск приложений / выбор открытого окна |
| Super+D / Super+S | Быстрые действия / панель SwayNC |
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
| Super+L | Блокировка через Hyprlock |
| Super+F2 | Монитор ресурсов btop в Kitty |
| Super+F1 | Открыть это руководство. Поиск через /, выход через q |
| Super+Shift+Escape | Завершить сессию |

В Waybar нажмите «Меню», чтобы найти приложение. Правая кнопка открывает список окон. Колесо над громкостью регулирует звук, левая кнопка выключает динамики, правая открывает микшер. Щелчок по языку меняет раскладку. Часы переключают формат по клику, календарь открывается при наведении. Кнопка «Уведомления» открывает SwayNC, правая кнопка переключает «Не беспокоить». Кнопка «Управление» запускает меню `rice controls`. В нём можно отключить микрофон, настроить сеть или заблокировать экран.

В Hyprland нажмите Super+M для разворота с видимой панелью, Super+F для полного экрана и Super+K для возврата в ленту. Зажмите Super и тяните окно левой кнопкой мыши, правой меняйте размер.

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

Оставьте выбранный файл на месте. В Waybar фон показывает awww. Ссылка `$XDG_DATA_HOME/rice/wallpapers/current` (обычно `~/.local/share/rice/wallpapers/current`) сохраняет выбор. Если при входе файла уже нет, Rice покажет «Горный вечер». Авторство и лицензии указаны в [каталоге обоев](assets/wallpapers/README.md).

Снимки экрана через `rice screenshot` и `rice screenshot area` сохраняются в ~/Pictures/Screenshots или GRIM_DEFAULT_DIR.

В режиме `--software` смена обоев awww мгновенная, анимации композитора отключены, Fish показывает ветку Git без проверки изменений файлов. Часы Waybar обновляются раз в минуту.

## 6. Настройка

Общие настройки хранятся в `src/profile.rs`. Файл компилируется вместе с Rice.

- MONITOR и SCALE задают видеорежим и масштаб. Проверить можно через `hyprctl monitors`.
- GAP, RADIUS, BORDER, ACCENT и INACTIVE задают геометрию и цвета. Цвета BACKGROUND, SURFACE и TEXT управляют фоном и текстом приложений. Укажите шесть цифр RGB без знака #.
- KEYMAP задаёт раскладки. SOFTWARE_RENDERING выбирает программный рендеринг по умолчанию, в том числе для SDDM.
- LAUNCH связывает клавиши с программами. Например, для Chromium замените строку браузера на `("B", &["chromium"]),` и обновите PACKAGES. Каждый аргумент пишется отдельно.
- BAR_POSITION задаёт сторону панели Waybar. BAR_HEIGHT задаёт высоту Waybar. На программном рендеринге отключены анимации, тени и размытие Hyprland.

После правок выполните сборку, обе проверки из раздела 3 и установку обновлённого бинарника из раздела 4. Войдите в сессию заново. Управляйте раскладками, монитором и клавишами композитора через профиль Rust.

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

**Снова появляется SDDM.** Выберите ранее работавший профиль или войдите через TTY. Выполните `rice doctor`, затем `rice check hyprland` и `rice start hyprland --software > ~/rice.log 2>&1`. При возврате в консоль откройте `tail -60 ~/rice.log`.

**XDG_RUNTIME_DIR отсутствует.** Войдите прямо в TTY под своей учётной записью, проверьте `echo $XDG_RUNTIME_DIR`. Ожидается каталог вида /run/user/1000. Запуск через sudo меняет окружение пользователя.

**Панель Waybar отсутствует.** Проверьте `echo $RICE_SHELL`, `pgrep -a -x waybar`, `pgrep -a -x swaync`. Если панель завершилась, её можно запустить командой `waybar -c "$RICE_CONFIG/waybar/canvas.jsonc" -s "$RICE_CONFIG/waybar/style.css"`.

**Буфер VirtualBox.** Включите двунаправленный обмен на стороне виртуальной машины. Проверьте `ls -l /dev/vboxuser` и `pgrep -a -x VBoxClient`. Rice запускает VBoxClient при доступе пользователя на чтение и запись. В VM автоматическая запись истории отключена, поэтому Super+V может показывать пустой список. Обычная вставка в Kitty выполняется через Ctrl+Shift+V. При зависаниях проверьте `pgrep -a -x wl-paste` и автозапуск других менеджеров буфера. На физической машине для запуска без истории используйте `env RICE_CLIPBOARD_HISTORY=0 rice start hyprland --gpu`.

**Возврат к прежнему рабочему столу.** Выйдите и выберите прежнюю сессию в SDDM. Установленный системный бинарник находится в /usr/local/bin/rice.
