# Snowball Lab — рабочий аудит и план редизайна (временный файл)

Дата: 2026-12-14. Ветка: main. Базовый кандидат: 2.2.1-dev.18, [775dc9d](https://github.com/01M/snowball-lab/commit/775dc9df5722e4a166b76e842f15e8958bd9b013), [CI #157](https://github.com/01M/snowball-lab/actions/runs/49196225712), 264 native tests, 12 manifest tests, оба бенчмарка и WASM успешно. Артефакт 16710706040. Хост по Diagnostics: 2026.12.13.2208-6e2a14fcb-pre.1797199733. Точная версия Phoenix на этих скриншотах неизвестна.

Это временный рабочий документ, не release gate и не новый архитектурный контракт. Источник визуальных замечаний — 12 скриншотов владельца проекта, в порядке отправки. Скриншоты содержат личную статистику и не коммитятся. После редизайна перенести актуальные выводы и результаты приёмки в существующие ROADMAP / SUNBIRD_INTEGRATION / RELEASE_VALIDATION, затем удалить этот файл. Не считать пункт закрытым по одному CI.

## 0. Цель и правила

Сделать единый нативный интерфейс аналитического плагина: понятный при первом открытии, быстрый в повседневных задачах, компактный без потери точности и полезных данных. Приоритет — реальная работа в Phoenix, а не количество внедрённых типов контролов. Сохранить read-only observer, отсутствие новых grants, данные, форматы хранения, границы сегментов, расчёты, seed/profile/work limits, точные пресеты и EN/RU. Не переносить automation из отдельной ветки. Не подменять настройки реальными игровыми действиями.

Обозначения:
- **Наблюдение** — видно на конкретном скриншоте.
- **Код** — подтверждено чтением указанной ревизии.
- **Решение** — предлагаемый вариант реализации; не принято как проверенный до теста.
- **Host** — необходима поддержка/исправление Sunbird либо приемлемый fallback.
- P0 — дефект взаимодействия/наложение/неверное восприятие данных; P1 — заметная проблема UX; P2 — полировка.

## 1. Исследование доступных средств (до изменения кода)

Проверены SDK pin [d4ea59d](https://github.com/sunbird-tools/sunbird/tree/d4ea59d6f6f4faaaaa09c49eb0a82a68ba77b913), ревизия хоста [6e2a14fcb](https://github.com/sunbird-tools/sunbird/tree/6e2a14fcb) и head upstream main на момент чтения [1bdb51f](https://github.com/sunbird-tools/sunbird/tree/1bdb51fca03045775a9509744d8b0505ead288ba). Проверены относящиеся к задаче участки, не весь upstream diff. Ревизия из строки версии не гарантирует идентичность всех особенностей бинарника.

### 1.1 Что действительно можно сделать через WIT

[UI WIT на фактической ревизии](https://github.com/sunbird-tools/sunbird/blob/6e2a14fcb/wit/ui.wit):
- Row/Column: gap (none/xs/sm/md/lg/xl), align (start/center/end/stretch), wrap. Text: body/muted/heading/label/code и опциональный RGB. Scroll: max-height и columns. Native controls: select/segmented/slider/progress/radio/checkbox/badge. Возможны локальные update-* и обновление text.
- Нет публичного API для произвольных padding/margin, ширины или веса столбца, flex-grow, justify-content, размера шрифта, собственного фона карточки, viewport measurement, canvas/chart, произвольных стилей. Нельзя обещать CSS-подобную сетку, настоящую боковую панель, sticky header внутри scroll или responsive breakpoints по ширине.
- В [modal.rs](https://github.com/sunbird-tools/sunbird/blob/6e2a14fcb/crates/runtime-desktop/src/modal.rs) Tree::build использует W_FULL для колонок и scroll. Scroll с columns разбивает детей на группы и создаёт горизонтальные ряды с gap 8; это не таблица с настраиваемыми колонками. Не применять вложенные wrapping rows бесконтрольно: ранее на Phoenix H04 уже наблюдалось наложение.
- Tree::button фактически выбирает Critical/Primary/Secondary и Small. Ghost, pill, icon не дают гарантированно отдельного визуального стиля на этой реализации. Disabled блокирует callback, но не передаётся как disabled в конструктор кнопки. Это объясняет скриншот Performance. Не рассчитывать на смену enum ButtonStyle как на полноценную дизайн-систему.
- open-page и open-dialog доступны. У dialog есть три размера, subtitle и свой footer. Это не произвольное окно: host владеет внешними отступами и заголовком. Не мигрировать главный экран на dialog только ради внешнего вида. Отдельный диалог настроек сценария — запасной вариант при невозможности компактного inline-редактора; сначала проверить сохранение handles, закрытие, Enter и порядок событий. Не открывать вложенные модалки без проверки.
- В Snowball Lab lib.rs: show создаёт root + постоянные tabs + secondary_navigation + Scroll(max_height=520). update перестраивает secondary/body и сохраняет верхние nav handles. 520 ограничивает полезное пространство даже при высоком окне, но механическое увеличение может сломать короткие окна. Начать с уменьшения высоты контента, проверить вариант одного scroll и/или иной высоты отдельно; оставить предсказуемую навигацию при прокрутке.
- Никакой SDK bump не нужен для первых исправлений. Stable Sunbird 0.8.0 не имеет необходимых импортов; локальный fallback не спасает от невозможности инстанцировать WASM. Фактический minimum остаётся отдельной release-задачей.

### 1.2 Проверка конкретных нативных дефектов

| ID | Факт / причина | Что делать | Где |
|---|---|---|---|
| C01 P0 | Segmented: длинные варианты переносятся, фон заходит на соседнюю строку; Tree::segmented оборачивает компонент в h_row(0,false), ширина не управляется гостем. Точная причина неправильной высоты не доказана. | Убрать segmented из рабочих сценариев в первом исправлении: проверенные кнопки для двух вариантов и трёх целей. Нативный select допустим для плотной формы, если он реально экономит место. Не делать глобальный переход навигации на segmented. Возвращать только после отдельного теста EN/RU и исправления layout. | Plugin; Host repro отдельно |
| C02 P1 | Slider: клиппинг половины thumb на min/max подтверждён dev.14 и dev.18; Tree::slider W_FULL, горизонтального inset нет даже в проверенных участках current main. Там есть только padding сверху для bubble без подписанных marks. | Не менять диапазоны и не добавлять фальшивые marks. Возможный upstream fix — inset на размер радиуса thumb с обеих сторон плюс проверка, что внутренний native track не клиппит сам себя. Это гипотеза, не готовый патч. До исправления проверить двухколоночное размещение; если клиппинг внутренний — оно не поможет. При необходимости вернуть stepper/точный select, не блокировать редизайн хостом. | Host + Plugin fallback |
| C03 P1 | Badge: color=None на данном хосте красный; host передаёт custom RGB как RGBA (rgb << 8 | 0xFF). | Положительный badge с явно выбранным тёмно-зелёным fill #166534 (кандидат); белый текст имеет расчётный контраст 7.13:1. Не использовать светлый GREEN #86EFAC как фон (белый ~1.40:1). Проверить реальный цвет/текст в светлой и тёмной темах. Длинное «All upgrades maxed.» заменить коротким MAX/обычным текстом; не дублировать. | Plugin |
| C04 P2 | Radio: показаны legacy English/Русский buttons. Код fallback только при NotFoundInThisBuild/NotOnThisPlatform; runtime desktop поддержка зависит от hosted::has_radio и общих возможностей modal/push_any. | Не чинить locator вслепую. Проверить host log (наличие resolved RadioGroup builders / no RadioGroup / locator error) и точный Phoenix build. Пока оставить buttons; выбор из двух полностью понятен. | Host, не блокирует |
| C05 P1 | Disabled кнопки Performance выглядят обычными. Tree::button блокирует Press, но native disabled styling отсутствует в проверенном коде. | При выключенных замерах показать короткое объяснение и не выводить недоступные probe-кнопки (показать их после включения). Reset можно оставить, если есть что сбрасывать. Не использовать Danger/цвет вместо disabled. Аналогично для недоступных Calculate/copy inventory там, где действие можно заменить причиной. | Plugin / Host styling |
| C06 P1 | Select раскрывается, selected виден, есть scroll. Не подтверждено, что выбор шестого пункта и Input/Apply работают. | Сохранить select для 6 горизонтов, сократить подписи и убрать дубликат значения. При dirty показать только Applied/ожидающее применение, поскольку выбранное уже внутри dropdown. Проверить все шесть вариантов, scroll, keyboard, fallback. | Plugin |
| C07 P2 | Checkbox нативно рисуется в обоих состояниях; переключение не подтверждено. | Оставить checkbox для булевых настроек; регистрация shortcut — отдельное действие. Проверить Toggled(true/false), повтор событий, retry, persistence и guard. | Plugin |
| C08 P2 | Progress исправен визуально. | Сохранять когда есть реальный диапазон/сравнение. Не рисовать четыре бессодержательные 100% полосы у MAX, если уровень/эффект/статус уже видны. Не удалять полосу рейтинга или метрики с переменной величиной. | Plugin |

Источники host: [modal.rs](https://github.com/sunbird-tools/sunbird/blob/6e2a14fcb/crates/runtime-desktop/src/modal.rs), [gpui.rs](https://github.com/sunbird-tools/sunbird/blob/6e2a14fcb/crates/runtime-desktop/src/gpui.rs), [gpui/hosted.rs](https://github.com/sunbird-tools/sunbird/blob/6e2a14fcb/crates/runtime-desktop/src/gpui/hosted.rs), [runtime-desktop/src/lib.rs](https://github.com/sunbird-tools/sunbird/blob/6e2a14fcb/crates/runtime-desktop/src/lib.rs). Upstream main сравнен по Tree::slider/segmented, WIT и Tree::button; релевантных новых средств ширины или исправления горизонтального clipping не найдено.

### 1.3 Графики: не повторять старое исследование без новых оснований

[CHART_RENDERING.md](CHART_RENDERING.md) уже фиксирует: проба локального PNG data URI была пустой несмотря на принятие узла; Text mode работает, но квантован и более высокий; Wide SVG ранее пропадал и восстановился после рестарта. На фактической ревизии [icons.rs](https://github.com/sunbird-tools/sunbird/blob/6e2a14fcb/crates/runtime-desktop/src/icons.rs) по-прежнему MAX_SVG=64 KiB, MAX_ICONS=1024, глобальный content-hashed registry без eviction. Icon Svg фиксирован по размеру хостом; в плагине Wide — 18×2 тайла, 180 SVG nodes на пять графиков, Compact — 60. Это число узлов, не измеренный расход памяти. Нет готового нативного chart API в проверенном WIT. Не увеличивать число тайлов, не добавлять remote image grant, не запускать повторный PNG probe без изменения host image path. Пока улучшать композицию/подписи/легенду и сохранять независимый Text fallback. Цвет линии/оси и новый renderer — отдельная проверка API, не обещание.

### 1.4 Общие UX ориентиры

[W3C WCAG 2.2](https://www.w3.org/TR/WCAG22/) 1.4.1/1.4.3/1.4.11: не кодировать состояние одним цветом, проверять контраст текста (ориентир 4.5:1 для обычного текста) и значимых границ контролов (3:1). Это ориентир для desktop UI, не заявление о сертификации. [GOV.UK Radios](https://design-system.service.gov.uk/components/radios/) / [Select](https://design-system.service.gov.uk/components/select/): выбор одной опции и действие — разные задачи; предпочитать обозримые варианты для малого набора, dropdown при оправданной компактности. Не копировать веб-дизайн в Discord. Для нашей среды решающим остаётся фактический host screenshot.

## 2. Аудит по 12 скриншотам (не смешивать с гипотезами)

### S01 Overview — P1
- Наблюдение: заголовок модалки и tabs далеко; Account statistics / Upgrades / Current segment равного визуального веса; баланс и попадания теряются; две колонки чрезмерно широки; inventory 35/35 и 100.0% filled дублируются; misses 6028 без разделителя; четыре одинаковые полные полосы; пустой Current segment отдельным блоком.
- Код: ui/overview.rs overview_metrics / overview_view; components.rs upgrade / grid_node; внешний заголовок и Close принадлежат host.
- Решение: первый ряд KPI (баланс, hits, inventory, accuracy) попробовать в компактной группировке, без четырёхколоночной сетки с длинными RU-подписями на узком окне. Inventory сохраняет точное значение и progress; убрать дублирующий процент либо оставить только когда полезен. Форматировать misses; вторичные collected/pelted сохранить. Единый upgrade summary с Shop (иконка, имя, уровень, эффект, progress только при незавершённости, MAX при завершённости). Пустой сегмент одной строкой. Не менять stale/historical banner и не выводить ложный известный shovel yield при отсутствии совпадающего shop.
- Приёмка: MAX, partial upgrade, no stats, stale, historical, no shop, zero throws и активный сегмент; EN/RU, нормальная и короткая модалка; все данные достижимы.

### S02 Leaderboard / Scores — P0/P1
- Наблюдение: три ряда навигации; категория и представление выглядят одинаково; Show methodology похож на период; номер места занимает слишком широкую колонку; CHANGE неоднозначно; bar упирается в change; личный score 52426 vs 52,426; #8 vs #08.
- Особенно важно: выбран 1h, actual 32h 1m, baseline старше окна; исторический rank не подтверждён для таблицы, хотя числа совпадают. Сейчас существенное ограничение серым текстом.
- Код: lib.rs secondary_navigation; ui/leaderboard.rs personal_rank_view / board_view. board::window_rows и расчёт delta не менять в визуальной задаче.
- Решение: представления Scores/Trends/History отдельно от metric и window; window — компактный select или одна группа коротких кнопок, выбрать по host тесту. Методология в content/details. Явное предупреждение о фактическом диапазоне/старой базе возле changes; назвать change «Δ score»/локализованный аналог. Сгруппировать score, унифицировать rank (предлагается #1…#10). Не выделять неподтверждённое место в таблице как текущего пользователя. Табличную ширину проверить: WIT не умеет веса. Если 4 колонки с native progress нормально работают, сохранить; не строить строку из пробелов или псевдо-CSS. Нативные полосы оставить.
- Приёмка: 10 строк, rank current/historical/missing, положительные/отрицательные/нулевые delta, отсутствующий baseline (— не 0), partial/older window, все metrics, history не показывает бессмысленный window filter.

### S03 Leaderboard / Trends — P1
- Наблюдение: четыре ряда управления, пять мини-графиков (последняя ячейка пустая), серые линии без осей, scale +2518 vs +2,518, предупреждение SVG постоянно. Всего 3 точки за 32h, +5 визуально почти плоско на общей шкале +2518.
- Решение: сохранить shared scale и обозначение scope; унифицировать формат, обозначить начальную/конечную временную отметку текстом, не выдавать её за пиксельно привязанную ось; использовать свободную последнюю ячейку под краткую легенду/контекст при подходящей компоновке (не добавлять декоративный график). Чёткие числовые delta рядом с линиями, предупреждение SVG компактно рядом с переключателем, доступный Text. Не скрывать отличие между позицией рейтинга и личной траекторией. Изучить native chart только при появлении API.
- Приёмка: одинаковые данные в Wide/Compact/Text, общая шкала, sparse/flat/negative, реальное количество точек, смена metrics/window, отсутствие выдуманной интерполяции, тест после длительного сеанса.

### S04 Session / Current segment — P1
- Наблюдение: название таба не охватывает архив; пустой текущий сегмент занимает 4 строки; фильтр, счётчик, сортировка, пагинация и gross caveat раздельными строками; 5 одинаковых колонок; UTC повторяется; throws/hits/earned без grouping; 7 из 10 строк помещаются.
- Код: ui/session.rs archive_view / session_review; ui_state::HistoryPage. Нулевые броски не означают нулевую активность, архив не равен journal.
- Решение: компактный текущий summary, точные время/баланс/empty-state, архив как самостоятельная часть с фильтром и page summary. Заголовок Saved (UTC) и дата без повторного UTC только для UI, экспорт не трогать. Группировка чисел; компактные ячейки (metric_column/текст без лишнего внутреннего gap), проверить влияние на длинные RU labels. Сохранить All/With throws, newest/older/oldest/newer, текущий сегмент если сохранён, gross ≠ net. Название таба можно сделать «Segments»/«Сегменты» после проверки всех входов. Не уменьшать pagination size для косметики.
- Приёмка: zero/nonzero activity, current saved, пустой архив, >10 записей, фильтр и 4 направления пагинации, exact UTC/date, Saved analytics и Event journal отдельно проверить (не были показаны).

### S05 Economy / Shop — P1
- Наблюдение: красные бейджи MAX; 30/30 + полный bar + длинный красный badge; четыре карточки повторяют Overview с другим оформлением; balance 533811; MAX после bar; affordability caveat при отсутствии offers; 3 ряда навигации.
- Код: ui/economy/mod.rs remaining_view/shop; components.rs status_badge / upgrade.
- Решение: C03; единый upgrade header/summary с Overview, явный MAX в heading/рядом с уровнем, эффекты сохранить. Road to MAX: завершённость компактно, partial progress + оценка стоимости/дефицита и provenance; без лишней полосы при полной прокачке. Группировать balance, cost, missing coins; показывать affordability caveat когда есть offers, не превращать его в обещание цены. Для не-MAX оставить next effect и точную стоимость. Не выводить MAX для неподтверждённой или несовпадающей shop snapshot.
- Приёмка: четыре MAX, частично прокачанный/новый аккаунт (изолированная fixture или доступные исторические данные, не подменять реальную статистику), affordable/unaffordable, exact zero/missing, stale/mismatch, EN/RU.

### S06 Economy / Planner — P0
- Наблюдение: segmented перекрывает предыдущий ряд, labels wrap, чёрный блок, высокий control, последующее пояснение почти вплотную. Horizon duplicated; full-width slider/select; Apply до Collect policy; reset оторван; Calculate ниже fold.
- Код: ui/economy/sliders.rs ScenarioDraft хранит только interval/horizon/balls и node labels, finish рисует всегда активный Apply. input обновляет label и selected. planner_press / endgame_press обновляют applied state и вызывают update, который заменяет draft. require_applied блокирует расчёт с dirty, но другие действия отбрасывают draft. Это подтверждённая проблема workflow, не предположение о callback.
- Решение: C01 и единый draft сценария (раздел 3), mode → form → actions → result. Цель и policy должны настраиваться вместе с интервалом/горизонтом. Убрать повторяющуюся подпись dropdown. Предпочтение коротким явным controls, а не full-width segmented. Calculate размещать сразу после всех полей, видимым при стандартном окне; методология после результата или по запросу. Сохранять информацию о frozen results, work bound, unavailable reference и conditional forecast/payback, не показывать устаревший результат как актуальный.
- Приёмка: любой порядок редактирования не теряет остальные изменения; Apply точен; Calculate не запускает скрытый расчёт и не использует случайно старые значения; reset осознанный; strategy/forecast/payback, frozen snapshot, context changes, all objectives/eligible upgrades, budgets, EN/RU.

### S07 Economy / Endgame — верх — P0/P1
- Наблюдение: 4 MAX reference metrics в двух широких строках; дублирующий horizon; 2 полноширинных slider и select; thumb max clipped; inventory actions частично ниже fold; прогноз не виден.
- Решение: компактный reference summary (capacity/yield/chance/cooldown, дата reference) над projected totals, затем scenario editor (или в компактной верхней части, проверить два варианта). Свести inventory presets и starting balls в одну группу; Empty/Full/Copy verified MAX должны менять draft, не сбрасывая interval/horizon. Reset всей формы отдельно. Не обещать двухколоночную форму до host теста. C02.
- Приёмка: reference projection без stats; starting balls 0/35/внутреннее значение; verified copy допустим только при MAX compatible account; invalid copy не трогает draft; full set params, projected totals на видимой части либо короткий scroll.

### S08 Economy / Endgame — низ — P1
- Наблюдение: Projected totals и Observed MAX activity хорошо разделены; 4 KPI далеко друг от друга; 6696.0/720.0/648.0 inconsistent; Per hour повторяет totals при 1h; много пояснений; Journal storage Queued · unconfirmed.
- Решение: прогноз — центральный результат с обозначением применённого сценария. Форматировать дробные числа без потери заданной точности; per-hour сохранить для горизонтов отличных от 1h, при 1h можно обозначить, что totals = hourly. Сохранить both cooldowns ready, no delay, expected not guaranteed. Отдельный observed блок и честная причина отсутствия выборки; storage предупреждение компактно, но Queued != saved. Детальные technical notes под methodology. 
- Приёмка: независимый projection, verified MAX observation, insufficient sample/gap/mismatch, 1h vs non-1h, actual/reference не смешиваются.

### S09 Economy / раскрытый Select — P1
- Наблюдение: dropdown native, focus border, check выбранного, scroll; видно пять пунктов, шестой не подтверждён и не считается отсутствующим. 15m 0s / 1h 0m избыточны.
- Решение: отдельный formatter horizon presets (15m, 30m, 1h, 3h, 6h, 12h; RU 15 мин / 1 ч). Не менять общий duration с секундами для observation/forecast и точные option IDs в секундах. Сократить дубли; проверить размещение в grid, если host всё равно растягивает — оставить full width.
- Приёмка: все 6 вариантов обоих экранов, keyboard/scroll если поддерживается, no-op/repeat/malformed event, fallback.

### S10 Diagnostics / Status — P1/P2
- Наблюдение: длинная host version первая, нет компактной сводки, receipt и stats совпадают только в конкретном snapshot, разделители непоследовательны, нули голубые, UI errors/storage внизу; показано 0 UI errors и 0/8 storage statuses to inspect.
- Решение: наверху сводка snapshot/parser/UI/storage, ниже detail blocks и host metadata. Не маркировать зелёным всё подряд: нейтральные счётчики обычным цветом, акценты только для состояния/проблем. Last accepted и last verified оставить различимыми. 0 UI errors не означает отсутствие visual defects, 0/8 не подтверждает сохранение на диск. Copy diagnostics сохранить redacted.
- Приёмка: account waiting/stale/live, errors>0, parser rejection, storage warning, all-zero, no raw IDs/paths in exports, явный host/version.

### S11 Diagnostics / Settings — P1
- Наблюдение: radio fallback buttons; checkbox выглядит хорошо; heading/label повторяются; shortcut занимает много места; registration status теряется; Preferences not returned (absent or read error) неопределённо.
- Решение: C04/C07; компактные группы Language / Composer / Keyboard shortcut / Preferences. Одно понятное название + bool control + реальный status; Retry только при requested on but not registered. Shortcut preset сохраняется, активная регистрация отдельно; не менять preset пока shortcut зарегистрирован. Ошибку чтения не называть отсутствием записи: upstream API не дал различить, сохранить честную формулировку. Reset preferences отделить от игровых данных.
- Приёмка: English/Russian включая навигацию/Composer после смены; repeated checkbox, off/on, retry, disabled shortcut/preset guard, reopen/restart, preferences reset не трогает history.

### S12 Diagnostics / Performance — P1
- Наблюдение: много методологии до действий, Reset отдельной строкой, disabled probes визуально доступны, empty state теряется внизу.
- Решение: управление + результаты + probes, порядок проверить на пустом и заполненном отчёте. При off явная причина недоступности и не рисовать интерактивные probe-buttons. Включение, reset, probes остаются явно инициируемыми; методология (clock resolution, rollback, unavailable compare, guest-only) в Show details, но короткая маркировка guest-only рядом с результатами остаётся. Не заявлять, что измеряется paint или host latency. 
- Приёмка: off/on/repeat, no samples, failed/zero/clock-reversed, reset, four probes only on explicit press, redacted copy, account change/reload.

## 3. Сценарий: предлагаемый контракт до реализации

Самая важная функциональная проблема. Не решать через сохранение всех параметров на каждый drag или запуск модели при каждом input.

1. Applied settings и draft — разные сущности. Draft охватывает interval/horizon/starting balls (Endgame), collect policy и strategy objective (Planner); mode — навигация, не модель. Начальные значения = applied.
2. Изменение любого поля или inventory preset обновляет только draft и соответствующие labels/control selection. Не rebuild страницы из-за каждого шага. В fallback buttons те же действия изменяют draft, а не отдельный applied field. Не создавать отдельные конфликтующие пути.
3. Apply применяет все допустимые параметры разом (целевые типы Settings и objective), один redraw. Planner heavy calculation — только явным Calculate. Endgame — существующий projection после Apply; допустимый кэш использовать только при точном соответствии входов. Если Calculate при dirty, либо явное Apply & Calculate одним действием, либо блокировка с объяснением; предпочитается одно явное действие Apply & Calculate на Strategy, но проверить frozen/MAX forecast/payback prerequisites и work limit. Не запускать одновременно два расчёта.
4. Dirty состояние видимо без цвета: выбранное ≠ применённое. Select уже показывает выбранное; рядом только Applied при dirty. Кнопки Apply/Calculate отражают доступность (C05); clean Apply не выполняет модель. Reset возвращает defaults всей выбранной формы (с явным изменением), не частично; copy MAX только при существующем verified context.
5. Если навигация внутри Planner или Refresh пересоздаёт дерево, переносить dirty values в новый draft при том же account epoch/section, либо предложить явный discard. Предпочтительно сохранить draft в пределах открытого сценария и явно сбросить при закрытии/смене аккаунта/Reset; не хранить в persistent preferences. При переходе между Planner и Endgame не смешивать параметры. Scope решения уточнить в реализации по существующему Page lifecycle, без новых сложных кэшей.
6. Результаты всегда привязаны к applied snapshot; dirty inputs не переписывают результат. Frozen snapshots и context invalidation сохраняют существующие правила. Защита body_valid, account epoch, section/pane и validation raw ID/slider integer остаётся; не выдавать guard за защиту от всех queued events одного и того же тега — проверить реальную доставку событий.
7. Native tests для чистой логики draft: порядок редактирования, dirty/clean/revert, invalid/no-op, apply all, reset, inventory presets, account/section reset; существующие модели/bench fixtures неизменны. Live test: drag не вызывает тяжёлый task, repeated event не переключает boolean обратно, Apply корректно обновляет snapshot и Endgame, explicit Calculate работает на видимых параметрах.

## 4. Общая дизайн-система: минимальный объём, достижимый в текущем SDK

- **Иерархия:** main tabs → один уровень поднавигации → заголовок/состояние → полезные данные/форма → вторичные пояснения. Действия не должны выглядеть как вкладки. Не все фильтры требуют собственной строки. Не убирать доступ к разделам ради компактности.
- **Navigation proposal:** сохранить пять главных вкладок и Refresh, поскольку top-level handles/guards уже надёжны. Economy: Shop/Planner/Endgame + отдельный «Tools» select (Catalog/Comparison/Simulation/Timing) либо одна компактная строка всех семи если реальный RU/width тест позволяет. При выборе tool текущий раздел должен быть очевиден; возврат к основным разделам доступен одним нажатием. Сравнить два варианта, не делать лишнюю вложенную страницу. Leaderboard: вид и metric явно различать; период скрыть в History. Session/Diagnostics: оставить 3/4 вкладки, вынести action/methodology в body. Проверить language change и failed-body recovery.
- **Spacing:** section gap Sm/Md, intra-group Xs, metric label/value None. Общие helpers лишь для реально повторяемых конструкций (section, metric, status, upgrade summary, compact table). Не создавать виртуальный DOM, универсальный UI framework или таблицу ширин, которую host не поддерживает. Не вкладывать wrapping rows в wrapping rows без живой проверки.
- **Typography:** Heading для заголовков и KPI values, Body для обычного текста, Label для компактных подписей, Muted для вторичных пояснений. Нет гарантии произвольного font size; выделение строится порядком, spacing и осмысленным контрастом. Не превращать всё в цветные headings.
- **Color:** белый/обычный текст — нейтральные данные; ICE — выделение, GREEN — положительный результат/успех, GOLD — требующее внимания/монеты (с текстовой семантикой), VIOLET — accuracy/отдельная метрика по существующей схеме. MAX badge зелёный тёмный, проверка фактического contrast. Красный не использовать для успеха. Не менять цвета Discord theme глобально. Светлая тема — проверка, не гарантия.
- **Formatting:** уже имеются locale::grouped, signed_integer, decimal. Расширить точечно на display-only числа; отдельный helper для группировки целой части фиксированного десятичного представления с сохранением precision, sign, EN comma / RU narrow NBSP и decimal comma. Не обрабатывать ID, версии, UTC, exports, persisted fields. Отдельный compact formatter для horizon; observation durations остаются точными в исходном объёме. Ранги единообразно; — не заменять 0. Тесты EN/RU: 0, 999, 1000, signed min, decimals/rounding boundary, large values, durations preset, date unchanged.
- **Warnings:** существенные caveats остаются рядом с результатом (older baseline, historical, stale, insufficient data, applied vs selected, model not guarantee, guest-only, queued not saved); подробности под methodology/details. Не скрывать проблемы только ради скриншота.
- **Tables:** равные колонки SDK — ограничение. Сначала compact cell, короткие headings, grouping. Не обещать правое выравнивание чисел и weight без host API. При нечитабельном narrow layout использовать более простую структуру, проверить по скриншотам.
- **Scroll:** считать число реально видимых строк и достижимость последнего контрола; не утверждать, что всё помещается, по 520 в коде. Внешний title/Close остаются host-owned; проверить короткую высоту и фокус/scroll dropdown.

## 5. Исполнительный план (обновляемая очередь)

Первоначальный R1–R9 уточнён по исследованию. Дефекты взаимодействия исправить до масштабного косметического прохода; не зависеть от upstream release. Один осмысленный набор изменений на кандидат, затем CI + целевые скриншоты. Не множить версии для каждого отступа.

| Порядок | Задача | Выход и критерий |
|---|---|---|
| R0 [x] | Audit & research | этот файл, источники и ограничения; no code changes |
| R1 [~] | Shared visual foundation + безопасные дефекты (dev.19, CI/host pending) | компактные общие helpers/форматирование; theme contrast badge, segmented fallback, disabled-state explanation. Не менять модели. Проверить Shop/Planner/Performance сразу. |
| R2 [ ] | Общая навигация / структура | разделить actions/filters/views, сократить Economy chrome, проверить 520 и narrow/short; каждый прежний раздел достижим, top-level recovery и EN/RU. |
| R3 [ ] | Economy scenario UX (раньше косметики остальных экранов) | контракт раздела 3, clean/dirty, точные пресеты, no lost edits, explicit Planner calculations, Endgame projection. Визуально form/results. |
| R4 [ ] | Overview + Shop | единое представление улучшений, KPI, MAX/partial/empty/stale. Catalog/Comparison/Simulation/Timing — проверить весь набор, не только Shop. |
| R5 [ ] | Leaderboard | Scores/Trends/History, видимая coverage, grouping, layout и графики без нового renderer. |
| R6 [ ] | Session | segments + saved analytics + journal, archive table/filters/paging, distinction gross/net. |
| R7 [ ] | Diagnostics/Settings | summary/status/storage, language/checkbox/shortcut, performance results/availability, details. |
| R8 [ ] | Host acceptance и полировка | весь набор экранов, EN/RU, narrow/short, keyboard/dropdown, stale/missing/MAX/partial; записать остаточные upstream ограничения. |
| R9 [ ] | Performance comparison | одинаковые Phoenix, host version, machine, history fixture, viewport, channel; baseline dev.18 (и dev.12 при отдельном сравнении нативной миграции), candidate; no inflated claims. |

Host track (параллельная зависимость, не обещание фоновой работы): воспроизвести C01/C02/C04/C05 на минимальном примере и собрать точную версию Phoenix + host logs, затем при необходимости предложить issue/patch upstream. Не писать в чужой репозиторий без согласования. До host fix принимать визуально приемлемые plugin fallbacks. Не заявлять, что slider padding точно исправит дефект, пока нет реальной проверки.

## 6. Приёмка и evidence checklist

- [x] CI #157 dev.18; native 264/264, manifest 12/12, both benches, WASM.
- [x] Host screenshots всех 12 видов, version string зафиксирован; progress, slider/selected endpoint (dev.14), select open, segmented render defect, radio fallback, checked/unchecked checkbox appearance, badge appearance. 0 UI errors в момент Status screenshot.
- [ ] Функциональные Input/Toggled тесты: 6 горизонтов обоих screens, Apply и Calculate, цели/policy, radio fallback, language/Composer/Perf checkboxes, повторные events. Статические screenshots этого не доказывают.
- [ ] Screens not supplied: leaderboard personal history, session saved analytics/journal, Economy Catalog/Comparison/Simulation/Timing, Planner MAX forecast/payback/results, Diagnostics Storage. Запланировать smoke и review каждого.
- [ ] Состояния: no account / no fresh stats / stale / valid / MAX / non-MAX / empty & populated history / insufficient sample / mismatched shop / queued or error. Не подменять реальные данные фиктивными; fixture — отдельно.
- [ ] EN/RU; обычное окно и уменьшенное окно, измерить размеры/scale, keyboard focus, dropdown scroll, no overlaps or clipped actionable elements; светлая тема при возможности. Сравнение визуальных размеров без равного масштаба ненадёжно.
- [ ] Каждая операция достижима, нет изменения модели/хранилища/grants; version bump и native/manifest tests, WASM checks; не публиковать stable.
- [ ] Производительность по [PERFORMANCE.md](PERFORMANCE.md): paired runs на одном хосте, exact build/hash, warm/cold, same stored data or explicitly note differences; render node counts, WASM size отдельно от ZIP, guest means отдельно от host frame/open latency, CPU/private memory после повторных открытий и idle. CI runner timings не являются доказательством улучшения host. Не заявлять leak-free без измерения.
- [ ] Перед завершением перенести verified findings в постоянные документы и удалить этот временный файл.

## 7. Журнал решений

- 2026-12-14: dev.18 принят только как CI baseline и визуальный референс; функциональная приёмка неполна. Семь типов реализованы, не семь принятых. Native radio не отображается, segmented требует замены/исправления, badge default red, slider clipping открыт.
- Предложение: сначала общая основа и безопасные исправления, затем навигация и единая форма Economy; порядок отличается от первоначального, потому что исправление потери draft важнее независимой косметики Overview. Это рабочий план, не уже реализованный функционал.
- Ограничения: не проверены runtime logs, keyboard interactions, RU layout, non-MAX screenshots, exact SDK minimum, фактическое измерение производительности и upstream geometry patch. В рамках R0 не запускались новые сборки, не изменены исходники и версия. Все последующие выводы ссылаются на конкретный commit/build и evidence.

### 2026-12-14 — R1 / dev.19 (implementation, not acceptance)

- C01: removed native segmented construction and Input dispatch; compact shared choice_buttons renders the original actions in a single wrapping row. Existing scope guards retained. C03: success_badge uses explicit #166534 and original green foreground fallback; completed Road to MAX uses MAX + 30/30, no full bar. C05: probes hidden when off, localized reason, guard unchanged. C06: compact exact horizon labels, one select title with Applied only if dirty, one slider title/value label; selected/applied semantics unchanged. Formatting: grouped_fixed with sign/precision tests, grouped visible Shop prices/balance, Overview misses, personal rank score/rank notation, archive counts and Endgame decimals. Offer-only caveat hidden with no offers.
- R1 scope intentionally does not alter model, persistence, SDK, nav hierarchy, max_height=520 or draft loss semantics; R2/R3 remain separate. Slider clipping and radio locator availability open. Other table styling/metric colors and screen-level compactness remain R4–R7. No upstream writes.
- Acceptance pending: CI, Shop green badges / MAX summary, Planner/Endgame choice row without overlap and compact labels with selected/applied behavior, Performance off/on, EN/RU and narrow window. Non-MAX offers still require fixture/live evidence. Keep R1 in progress until evidence. No stable release.
