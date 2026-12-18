# iqpi in Ukrainian. The source of every text is en.ftl next to this file;
# a text that is missing here is shown in English.
#
# Keep the ids and the { $names } as they are. Shortcuts are written the macOS
# way (⌘⇧R); on Linux and Windows the app shows them as Ctrl+Shift+R.

# The name of this language, in the language itself.
language-name = Українська

## The menu bar

menu-about = Про асистента
menu-check-for-updates = Перевірити оновлення Pi…
menu-settings = Налаштування…
menu-services = Служби
menu-hide = Сховати асистента
menu-hide-others = Приховати інші
menu-show-all = Показати всі
menu-quit = Закрити асистента
menu-file = Файл
menu-new-session = Нова сесія
menu-close-session = Закрити сесію
menu-reload-sessions = Перезавантажити сесії проєкту
menu-reload-all-sessions = Перезавантажити всі сесії
menu-add-project = Додати проєкт…
menu-search-sessions = Пошук у сесіях…
menu-edit = Редагування
menu-undo = Скасувати
menu-redo = Повторити
menu-cut = Вирізати
menu-copy = Скопіювати
menu-copy-block = Скопіювати весь блок
menu-paste = Вставити
menu-select-all = Вибрати все
menu-view = Перегляд
menu-left-panel = Ліва панель
menu-right-panel = Права панель
menu-files = Файли
menu-changes = Зміни
menu-session-tree = Дерево сесії
menu-change-model = Змінити модель
menu-toggle-details = Розгорнути або згорнути деталі кроків
menu-enter-full-screen = Перейти в повноекранний режим
menu-window = Вікно
menu-minimize = Згорнути
menu-zoom = Змінити масштаб

## The title bar

titlebar-working = Працює
titlebar-ready = Готово
titlebar-stopped = Зупинено
titlebar-settings = Налаштування
titlebar-search = Пошук
titlebar-session-tree = Дерево сесії
titlebar-collapse-step-details = Згорнути деталі кроків
titlebar-expand-step-details = Розгорнути деталі кроків
titlebar-settings-and-more = Налаштування та інше
titlebar-left-panel = Ліва панель
titlebar-hide-left = Приховати ліву панель
titlebar-show-left = Показати ліву панель
titlebar-logo-hint = { $action } · Клацніть правою кнопкою для меню асистента
titlebar-right-panel = Права панель
titlebar-downloading = Завантаження { $version }
titlebar-restart-to-update = Перезапустити й оновити
titlebar-downloaded = Завантажено версію { $version }
titlebar-dismiss = Сховати
titlebar-minimize = Згорнути
titlebar-restore = Відновити
titlebar-maximize = Розгорнути
titlebar-close = Закрити

## The side panels

panel-projects = Проєкти
panel-resize = Перетягніть, щоб змінити ширину. Подвійне клацання відновить її.
panel-files = Файли
panel-changes = Зміни

## Tabs and the sidebar

hub-empty-no-projects = Додайте теку проєкту, щоб почати
hub-empty-no-session = Виберіть сесію ліворуч або почніть нову
hub-add-project = Додати проєкт
hub-new-session = Нова сесія
hub-close-question = Закрити «{ $title }»?
hub-close-about = pi ще працює в цій сесії. Якщо її закрити, робота зупиниться. Сама сесія збережеться.
hub-remove-drafts-question = Прибрати цей проєкт зі списку?
hub-quit-question = Вийти з iqpi?
hub-unsent-warning = Ненадісланий текст і вкладення буде втрачено.
hub-close-changed = Стан сесії змінився. Закриття скасовано.
hub-close = Закрити
hub-cancel = Скасувати
hub-projects-not-saved = Не вдалося зберегти список проєктів: { $error }
hub-settings = Налаштування
hub-close-settings = Закрити налаштування
hub-close-session = Закрити сесію
hub-search-sessions = Пошук у сесіях
# The menu of a side panel.
hub-move-to-the-left = Перемістити ліворуч
hub-move-to-the-right = Перемістити праворуч
hub-hide-panel = Сховати панель
hub-check-for-updates = Перевірити оновлення Pi
hub-about = Про асистента
hub-about-iqpi = Особистий асистент { $version } · На базі Pi CLI
hub-quit = Вийти
hub-reload-project = Перезавантажити сесії цього проєкту
hub-remove-while-running = Триває робота: спершу зупиніть її
hub-remove-project = Прибрати зі списку
hub-hide-hidden-sessions = Сховати приховані сесії
sidebar-switch = Перейти до діалогу
sidebar-switch-placeholder = Знайти діалог, проєкт або групу
sidebar-search-body = Пошук у повідомленнях
sidebar-no-match = Діалог не знайдено. Спробуйте пошук у повідомленнях.
sidebar-you = Ви
sidebar-extension = Розш.
sidebar-selected = Вибрано { $count }
sidebar-organize = Упорядкувати вибрані сеанси
sidebar-cancel-selection = Зняти виділення
sidebar-batch-changed = Вибір змінився. Сеанси залишились на місці.
sidebar-pinned = Закріплені
sidebar-working = У роботі
sidebar-active = Нещодавні
sidebar-snoozed = Відкладені
sidebar-settled = Завершені
sidebar-archived = Архів
sidebar-waiting = Потрібна відповідь
sidebar-terminal = У терміналі
sidebar-unread = Непрочитане
sidebar-minutes = За { $count } хв
sidebar-pin = Закріпити діалог
sidebar-unpin = Відкріпити
sidebar-mark-read = Позначити прочитаним
sidebar-mark-unread = Позначити непрочитаним
sidebar-group = Перемістити до групи…
sidebar-group-name = Назва нової групи
sidebar-create-group = Створити групу й перемістити
sidebar-ungroup = Вилучити з групи
sidebar-settle = Завершити
sidebar-reopen = Відновити
sidebar-archive = Архівувати
sidebar-restore = Відновити з архіву
sidebar-later = Відкласти…
sidebar-hour = За годину
sidebar-four-hours = За 4 години
sidebar-day = Завтра в цей час
sidebar-week = За тиждень
sidebar-wake = Повернути зараз
sidebar-organized = Готово
sidebar-undo = Скасувати
sidebar-back = Назад
sidebar-reveal = Показати в папці
sidebar-more = Ще діалоги
sidebar-row-changed = Сеанс змінився. Виберіть його знову.
sidebar-archive-empty = Pi ще не зберіг цей сеанс.
sidebar-restore-first = Спершу відновіть сеанс з архіву.
sidebar-archive-busy = Завершіть завдання й перевірте чернетки перед архівацією.
sidebar-attach-busy = Завершіть поточну дію в діалозі перед додаванням файлів.
hub-no-sessions-yet = Сесій поки немає
hub-loading-sessions = Завантаження сесій…
# The "…" button on a session of the sidebar.
hub-more = Ще
# The eye button on a session of the sidebar.
hub-show-hidden-toggle = Показати
hub-hide-toggle = Приховати
hub-move-to-trash = Перемістити в Кошик
hub-rename = Перейменувати
hub-show-session = Показати сесію
hub-hide-session = Приховати сесію
hub-delete-menu = Видалити…
hub-session-name = Назва сесії
hub-pi-not-ready = pi ще не готовий, спробуйте за кілька секунд.
# { $holder } is the name of another program, or the text of hub-another-app.
hub-rename-open-elsewhere = Цю сесію відкрито в { $holder }. Перейменуйте її там або спершу закрийте.
hub-could-not-rename = Не вдалося перейменувати сесію: { $error }
hub-close-all-about = Після закриття робота зупиниться. Самі сесії збережуться.
hub-delete-question = Видалити «{ $title }»?
hub-delete-about = Файл сесії переміститься в Кошик, звідти його можна відновити.
hub-delete-confirm = Видалити
hub-delete-changed = Сеанс змінено або він зайнятий. Видалення скасовано.
hub-delete-open-elsewhere = Цю сесію відкрито в { $holder }. Спершу закрийте її там.
hub-could-not-delete = Не вдалося видалити сесію: { $error }
hub-hidden-sessions = { $count ->
    [one] { $count } прихована сесія
    [few] { $count } приховані сесії
   *[many] { $count } прихованих сесій
}

## Notices and questions of the window

hub-up-to-date = iqpi { $version }: це остання версія.
hub-update-ready = Версія iqpi { $version } готова: натисніть «Перезапустити й оновити» в заголовку вікна.
hub-update-failed = Не вдалося оновити: { $error }
hub-updated = Застосунок оновлено до iqpi { $version } (з { $previous }).
hub-restart-question = pi ще працює. Усе одно перезапустити?
hub-restart-about = Робота зупиниться, самі сесії збережуться.
hub-restart = Перезапустити
hub-reload = Перезавантажити
hub-reload-skipped = Пропущено зайнятих сеансів під час перезавантаження — { $count }.
hub-plugin-needs-session = Спершу відкрийте сесію: плагіну нікуди вставити текст.
# A iqpi:// link that points to a folder that is gone.
hub-link-no-project = Не вдалося відкрити { $url }: такої теки проєкту немає.
# The button of the folder picker.
hub-add = Додати
hub-picker-failed = Не вдалося відкрити вибір теки: { $error }
hub-project-still-running = У «{ $project }» ще триває робота. Зупиніть її, перш ніж прибирати проєкт.
hub-add-a-project-first = Спершу додайте проєкт.
hub-another-app = іншому застосунку
hub-open-elsewhere = Цю сесію відкрито в { $holder }. Спершу закрийте її там: pi не захищає файл сесії від запису з двох місць.
hub-pi-being-checked = pi ще перевіряється, спробуйте за кілька секунд.
hub-pi-not-ready-steps = pi не готовий: кроки показано в основній області.
hub-reload-question = { $count ->
    [one] pi працює в { $count } сесії. Усе одно перезавантажити?
   *[other] pi працює в { $count } сесіях. Усе одно перезавантажити?
}
hub-reloaded = { $count ->
    [one] Перезавантажено { $count } сесію.
    [few] Перезавантажено { $count } сесії.
   *[many] Перезавантажено { $count } сесій.
}

## When pi is missing, too old or too new

setup-checking-pi = Перевірка pi…
# The chip at the bottom of the sidebar.
setup-chip-ready = pi { $version } (iqpi)
setup-chip-untested = pi { $version } (iqpi) · ще не перевірено
setup-chip-not-installed = pi не встановлено
setup-chip-did-not-start = pi не запустився
setup-chip-update-needed = pi { $version } · потрібне оновлення
setup-chip-not-supported = pi { $version } · поки не підтримується
setup-install-title = Встановіть pi, щоб почати
setup-install-about = iqpi використовує локальну інсталяцію Pi. У налаштуваннях можна вибрати модель і перевірити теку конфігурації.
setup-missing = Pi не знайдено
setup-one-pi = iqpi й термінал використовуватимуть спільні моделі, облікові записи й сеанси Pi.
setup-user-install = Установлення для поточного користувача додасть pi до його PATH.
setup-official = Офіційне джерело
setup-mirror = Дзеркало в Китаї
setup-download-source = Джерело
setup-mirror-tip = Завантаження з npmmirror з такою ж перевіркою цілісності.
setup-one-click = Установити Pi { $version }
setup-offline-kit = Установити з архіву
setup-kit-hint = Виберіть pi-{ $version }-windows-x64-offline.zip
setup-download-step = Завантаження Node.js… { $percent }%
setup-check-step = Перевірка архіву…
setup-install-step = Установлення Pi й залежностей…
setup-verify-step = Перевірка запуску Pi…
setup-system-tools = Немає системного засобу завантаження чи розпакування. Скористайтеся інструкцією зі встановлення Pi.
setup-install-io = Помилка запису. Перевірте права доступу й вільне місце на диску.
setup-unpack-failed = Помилка розпакування. Перевірте місце на диску й повторіть спробу.
setup-kit-invalid = Архів іншої версії або пошкоджений. Виберіть початковий файл.
setup-download-failed = Не вдалося завантажити. Змініть джерело або виберіть архів.
setup-node-invalid = Установлення зупинено через помилку перевірки Node.js.
setup-packages-failed = Помилка встановлення залежностей Pi. Перевірте місце на диску або змініть джерело.
setup-verify-failed = Установлення зупинено, бо Pi не запустився.
setup-install-conflict = Папка зайнята або недоступна. Перевірте наявність Pi ще раз.
setup-path-failed = Pi встановлено. Додайте { $path } до PATH користувача для запуску з термінала.
setup-update-title = Оновіть pi
setup-update-about = Встановлено pi { $version }. Застосунку потрібен pi { $needed } або новіший.
setup-newer-title = pi { $major }.{ $minor } новіший за цей застосунок
setup-newer-about = Ця версія iqpi підтримує pi { $major }.x. Новіша версія застосунку може підтримувати pi { $installed }.
setup-failed-title = Не вдалося запустити pi
setup-failed-about = pi знайдено, але `pi --version` не відповів.
setup-copy = Скопіювати
setup-check-again = Перевірити знову
setup-checks-on-return = Перевірка повториться й тоді, коли ви повернетеся в застосунок
# Above a command to copy.
setup-installer = Інсталятор
setup-npm = Встановлення через npm (Node.js 22.19+)
setup-pi-documentation = Інструкція зі встановлення
setup-unusual-place = pi встановлено в незвичному місці? Вкажіть шлях до нього в PI_EXECUTABLE і відкрийте застосунок знову.
setup-run-in-a-terminal = Виконайте в терміналі
setup-update-with-npm = Якщо команда недоступна, оновіть Pi тим самим способом, яким встановили його.
setup-found = Знайдено { $program }
setup-check-for-updates = Перевірити оновлення
setup-check-pi-again = Перевірити pi знову
setup-found-version = Знайдено pi { $version } у { $program }
setup-error = Помилка
setup-needs-node = pi потрібен Node.js 22.19 або новіший у тому самому PATH.

## Chat

chat-message-placeholder = Повідомлення для pi…
# The name of a pasted picture in the message field.
attachment-image = Зображення { $number }
attachment-image-label = Зображення
chat-link-checking = Перевірка { $session }
chat-link-open = Відкрити { $session }
chat-link-project-missing = проєкту { $project } немає в бічній панелі
chat-link-add-project = Ця сесія належить до { $folder }. Додайте цей проєкт у бічну панель, щоб відкрити її тут.
chat-link-current = Ви зараз у цій сесії
chat-new-session = Нова сесія
chat-could-not-start = Не вдалося запустити { $program }: { $error }
chat-pi-is-not-connected = pi не підключено
chat-unrecognized-line-from-pi = Незрозумілий рядок від pi: { $line }
chat-run-stopped = Роботу зупинено.
chat-retry = Повтор { $attempt }/{ $attempts }: { $error }
chat-retry-restored = Повторна спроба вдалася. З’єднання відновлено.
chat-retry-stopped = Повтор зупинено
chat-retries-did-not-help = Повтори не допомогли
chat-compaction-failed = Не вдалося стиснути контекст
chat-extension-error = Помилка розширення { $extension }: { $error }
chat-unknown-error = невідома помилка
chat-go-back-not-in-tree = Не вдалося перейти: цього повідомлення немає в дереві сесії pi.
# What /session prints. { $context } is one of the two lines after this one.
chat-info =
    Сесія: { $file }
    Повідомлення: { $from_you } від вас, відповідей: { $answers }, викликів інструментів: { $tool_calls }.
    Токени: { $input } на вхід, { $output } на вихід, { $cache_read } з кешу.
    Вартість: ${ $cost }.
    { $context }
chat-info-not-saved = ще не збережено
chat-info-context = Контекст: { $tokens } з { $window } ({ $percent }%).
chat-info-context-unknown = Контекст: стане відомий після наступної відповіді.
chat-process-open = Показати перебіг
chat-process-close = Сховати перебіг
chat-process-done = Виконано
chat-process-open-history = Історія процесу
chat-process-close-history = Сховати історію
chat-process-tools = Виклики інструментів · { $count }
chat-no-final = Немає підсумкової відповіді
chat-message-copied = Скопійовано
chat-edit-message = Змінити й надіслати знову
chat-edit-wait = Дочекайтеся завершення відповіді, щоб редагувати
chat-edit-note = Редагування · Початкову розмову буде збережено
chat-edit-on-branch = Редагування в новій гілці
chat-edit-send = Надіслати знову
chat-edit-images = Зберегти зображення · { $count }
chat-edit-command = Скасуйте редагування перед запуском команди.
chat-edit-changed = Вміст змінився. Перевірте повідомлення перед надсиланням.
chat-copied-the-last-answer = Останню відповідь скопійовано.
chat-nothing-to-copy = Поки немає відповіді, яку можна скопіювати.
chat-exported-to = Експортовано в { $path }
chat-wait-to-clone = Дочекайтеся, поки pi звільниться, і клонуйте.
chat-name-usage = Використання: /name <нова назва сесії>
chat-wait-to-compact = Дочекайтеся, поки pi закінчить, і стискайте.
chat-wait-to-move = Дочекайтеся, поки pi звільниться, і переходьте по дереву.
chat-move-needs-extension = Для переходу по дереву потрібне розширення pi від застосунку, а записати його в теку даних застосунку не вдалося.
chat-fork-not-a-point = Не вдалося зробити форк: pi не вважає це повідомлення точкою форку.
chat-fork-cancelled = Розширення скасувало форк.
chat-search-models = Пошук моделей…
chat-unknown-status = статус невідомий
chat-pi-exited = pi завершився ({ $status }).
chat-status-forking = Створюється форк…
chat-status-moving = Перехід по дереву сесії…
chat-status-compacting = Стиснення контексту…
chat-status-loading = Завантаження історії…
chat-status-sending = Надсилання…
chat-status-waiting = Очікування вашої відповіді…
chat-status-running = Виконується { $tool }…
chat-status-writing = Пише…
chat-status-thinking = Думає…
chat-status-working = Працює…
chat-model = Модель
chat-restart-pi = Перезапустити pi
chat-steering-message = Коригувальне повідомлення
chat-live-log = Лог у реальному часі
chat-full-log = Повний лог
chat-summary-branch = Підсумок гілки, з якої ви пішли
chat-summary-compacted = Контекст стиснено
chat-summary-stopped = Стиснення зупинено
chat-summary-failed = Не вдалося стиснути контекст: { $reason }
chat-summary-tokens = { $before } → { $after } токенів
chat-summary-from-tokens = було { $before } токенів
chat-notice-cache-warm = Кеш прогріто{ $note }{ $cost }
chat-notice-compaction-cost = Стиснення контексту · витрачено токенів · { $tokens }{ $cost }
chat-notice-branch-cost = Підсумок гілки · витрачено токенів · { $tokens }{ $cost }
chat-notice-cache-miss = Промах кешу · повторно оплачені токени · { $tokens }{ $cost }
chat-notice-cache-switch = Промах кешу після зміни моделі · повторно оплачені токени · { $tokens }{ $cost }
chat-notice-cache-idle = Промах кешу після { $minutes } хв простою · повторно оплачені токени · { $tokens }{ $cost }
chat-notice-dropped = { $provider } · пропущені фрагменти міркувань · { $count }{ $reason }
chat-fork-from-this-message = Форк від цього повідомлення
chat-fork-after-this-turn = Форк після цього ходу
chat-go-back-to-message = Повернутися й змінити це повідомлення
chat-go-back-to-this-answer = Повернутися до цієї відповіді
chat-loading-models = Завантаження моделей…
chat-refresh-from = Оновити моделі Pi з { $path }
chat-refresh-models = Перечитати налаштування моделей Pi
chat-models-queued = Моделі оновляться, коли сеанс звільниться
chat-models-protected = Щоб зберегти поточний сеанс, оновіть моделі в новому сеансі
home-model-none = Pi підключено · Немає доступних моделей
home-model-active = { $model } · Доступно моделей: { $count }
home-model-count = Pi · Доступно моделей: { $count }
pi-model-directory = Каталог налаштувань Pi: { $path }
home-pi-details = Рівнів міркування: { $levels } · Локальних команд: { $commands } · { $path }
chat-model-list-failed = Не вдалося завантажити моделі
chat-retry-models = Повторити
chat-no-available-models = Немає доступних моделей. Налаштуйте обліковий запис для цього профілю Pi.
chat-no-models-match = Відповідних моделей немає
chat-thinking-level = Рівень міркування
pi-level-off = Вимк.
pi-level-minimal = Мінімум
pi-level-low = Низький
pi-level-medium = Середній
pi-level-high = Високий
pi-level-xhigh = Дуже високий
pi-level-max = Максимум
pi-more-options = Розширені налаштування
wallpaper-more-options = Масштаб і зміна шпалер
wallpaper-library-options = Бібліотека
pi-defaults-open = Модель та інструменти
settings-more-options = Інші налаштування
chat-change-model = Змінити модель
chat-add-files = Додати файли або зображення
chat-attach-failed = Не вдалося додати файли. Виберіть їх знову.
chat-images-text-only = Ця модель приймає лише текст. Виберіть модель із підтримкою зображень. Чернетку збережено.
chat-images-too-large = Загальний розмір зображень перевищує 16 МіБ. Надішліть їх частинами.
chat-images-command = Ця команда не приймає зображення. Вилучіть їх або надішліть звичайне повідомлення.
chat-steer-the-run = Скоригувати роботу
chat-send = Надіслати
chat-not-sent = Не вдалося надіслати повідомлення. { $reason }
chat-no-receipt = Зв’язок розірвано. Доставку повідомлення підтвердити не вдалося.
chat-restore-draft = Повернути чернетку
chat-stop = Зупинити
chat-compact-context = Стиснути контекст
chat-loading-session-history = Завантаження історії сесії…
chat-ready = Готово
chat-choose-model-hint = Виберіть модель або підключіть постачальника в розділі «Моделі й облікові записи»
chat-empty-hint = Enter надсилає  ·  Shift + Enter додає рядок
assistant-greeting = Чим допомогти сьогодні?
chat-short-placeholder = Повідомлення…
chat-steer-placeholder = Уточнити…
dialog-select-placeholder = Введіть номер варіанта…
dialog-choose-above = Виберіть «Так» або «Ні» вище
assistant-voice-title = Стиль відповіді
assistant-voice-about = Для нових або перезавантажених чатів. Власні інструкції в параметрах запуску мають пріоритет.
assistant-voice-personal = Особистий помічник
assistant-voice-original = Як у Pi
chat-provider-error = Помилка провайдера
chat-response-interrupted = Відповідь перервано.
chat-response-limit = Відповідь досягла ліміту моделі. Напишіть «продовжуй», щоб продовжити.
chat-status-preparing = Підготовка { $tool }…
chat-hide-output = Сховати вивід
chat-show-output = Показати вивід
chat-hide-summary = Сховати підсумок
chat-show-summary = Показати підсумок
chat-hide-thought = Сховати міркування
chat-show-thought = Показати міркування
# Under the first lines of a tool's output.
chat-more-lines = { $count ->
    [one] … ще { $count } рядок
    [few] … ще { $count } рядки
   *[many] … ще { $count } рядків
}
# Above the last lines of a tool's output.
chat-earlier-lines = { $count ->
    [one] … { $count } рядок вище
    [few] … { $count } рядки вище
   *[many] … { $count } рядків вище
}
# How fast an answer was written: "48 tok/s", "1.2k tokens in 25.7 s".
chat-speed-rate = { $rate } ток/с
chat-speed-detail = { $tokens } токенів за { $seconds } с
chat-copy-code = Скопіювати код
# Inside "Retry 2/3: …" when pi gives no reason.
chat-provider-error-short = помилка провайдера

## Chat: the command menu, the session tree and the context ring

chat-select = Вибрати
chat-complete = Доповнити
chat-run = Виконати
chat-add-the-skill = Додати скіл
chat-close = Закрити
chat-loading-the-session-tree = Завантаження дерева сесії…
chat-tree-empty = Тут поки порожньо: спершу надішліть повідомлення.
chat-your-message = Ваше повідомлення
chat-answer = Відповідь
chat-compaction-summary = Підсумок стиснення
chat-branch-summary = Підсумок гілки
chat-session-tree = Дерево сесії
# Under the title: "12 entries, 2 branch points".
chat-tree-summary = { $entries ->
    [one] { $entries } запис
    [few] { $entries } записи
   *[many] { $entries } записів
}, { $branches ->
    [0] без розгалужень
    [one] { $branches } точка розгалуження
    [few] { $branches } точки розгалуження
   *[many] { $branches } точок розгалуження
}
chat-move = Переміщення
chat-branches = Гілки
chat-go-here = Перейти сюди
chat-go-here-summarize = Перейти сюди й підсумувати гілку, яку залишаєте
chat-fork-into-a-new-session = Форк у нову сесію
chat-context-compacted = Контекст стиснено
chat-branch-summary-of = Підсумок гілки: { $text }
# Who wrote an entry of the tree.
chat-tree-you = Ви
# A mark on the entry of the tree the session is at.
chat-tree-current = поточна
chat-context-used = Контекст зайнято на { $percent }%
chat-context-usage = Використання контексту
chat-context-used-of = Зайнято { $percent }% · { $tokens } / { $window } токенів
chat-context-known-later = Стане відомо після наступної відповіді · { $window } токенів
chat-unknown-for-this-model = Для цієї моделі невідомо
chat-compacts-automatically-at = Автостиснення на { $percent }%
chat-automatic-compaction-is-off = Автостиснення вимкнено
chat-context-window = Контекстне вікно
chat-last-turn = Останній хід
chat-cache-share = { $percent }% з кешу
chat-expires-in = Спливає через
# Instead of the time left, in "Expires in".
chat-cache-expired = сплив
chat-prompt-cache = Кеш промпту
chat-plan-limits = Ліміти тарифу
# { $time } is one of the "until" texts below: "3 hr 25 min".
chat-resets-in = до скидання: { $time }
# { $limit } is one of the "limit" texts below: "weekly limit".
chat-limit-used = { $percent }%, { $limit }
chat-last-answer = Остання відповідь
chat-speed = Швидкість
chat-written = Написано
chat-this-session = Ця сесія
chat-input-output = Вхід / вихід
chat-cache-read-write = Кеш: читання / запис
chat-cost = Вартість
chat-subscription = Підписка
chat-footer-context = Контекст { $percent }% ({ $tokens }/{ $window })
chat-footer-context-short = Конт { $percent }%
chat-footer-context-window = Контекст —/{ $window }
chat-footer-cache = Кеш { $percent }%
chat-footer-thinking = Думка: { $level }
chat-footer-tools = Інстр. { $count }
chat-footer-tool-running = Інстр. { $count } · { $name }

## Chat: the commands after "/"

# Where a command of the menu comes from, shown next to it.
slash-source-app = застосунок
slash-source-terminal = Термінал
slash-terminal-guide = Використати в терміналі Pi
slash-thinking = Переглянути або змінити рівень міркування
slash-level = [рівень]
slash-resume = Знайти та продовжити сеанс
cmd-scope = Моделі для перемикання
cmd-keys = Сполучення клавіш
cmd-assistant-menu = Меню асистента
cmd-no-files = Видаліть вкладення. Опишіть проблему текстом і виберіть дані розмови на наступному кроці.
cmd-import = Імпорт сеансу
cmd-import-path = [шлях до файлу JSONL]
cmd-share = Поділитися сеансом
cmd-trust = Довіра до проєкту
cmd-bug = Повідомити про проблему в Pi
cmd-bug-hint = Що пішло не так? (необов’язково)
cmd-review = Підтвердьте дію
cmd-no-matches = Сполучень не знайдено
cmd-wait = Дочекайтеся завершення поточного завдання.
cmd-processing = Виконується…
cmd-folder = Показати в папці
cmd-no-sdk = Потрібні Node.js і локальні модулі поточної версії Pi.
cmd-sdk-error = Pi не вдалося завершити дію. Перевірте інсталяцію й мережу.
cmd-empty = У цьому сеансі ще немає збережених повідомлень.
cmd-too-large = Сеанс понад 128 МіБ. Спершу експортуйте коротшу гілку.
cmd-offline = Pi в автономному режимі. Мережеві дії вимкнено.
cmd-no-summary = Pi не може створити підсумок із цією моделлю. Виберіть інше вкладення.
cmd-bad-keys = Не вдалося прочитати сполучення клавіш Pi.
keys-app = Застосунок
keys-terminal = Термінал Pi
keys-search = Пошук за дією чи клавішами…
keys-newline = Новий рядок
keys-model-list = Список моделей
keys-session-list = Список сеансів
keys-dialog-list = Меню вибору
keys-text-editor = Редактор
keys-fullscreen = Повноекранний чат
keys-conversation = Чат
keys-fullscreen-toggle = Перемкнути повноекранний режим
keys-open-tab = Перейти до сеансу 1–9
scope-add-shown = Вибрати знайдені
scope-clear-shown = Зняти вибір знайдених
scope-list-missing = Виберіть хоча б одну доступну модель.
trust-force = Параметр запуску { $flag } має пріоритет над збереженими рішеннями про довіру.
import-external = Інший проєкт відкриється зі своїм профілем Pi та налаштуваннями довіри.
keys-unbound = Не призначено
keys-pi-tui-editor-cursorup = Перемістити курсор угору
keys-pi-tui-editor-cursordown = Перемістити курсор униз
keys-pi-tui-editor-historyprevious = Попередній запит
keys-pi-tui-editor-historynext = Наступний запит
keys-pi-tui-editor-cursorleft = Перемістити курсор ліворуч
keys-pi-tui-editor-cursorright = Перемістити курсор праворуч
keys-pi-tui-editor-cursorwordleft = На слово ліворуч
keys-pi-tui-editor-cursorwordright = На слово праворуч
keys-pi-tui-editor-cursorlinestart = На початок рядка
keys-pi-tui-editor-cursorlineend = У кінець рядка
keys-pi-tui-editor-jumpforward = До наступного шуканого символу
keys-pi-tui-editor-jumpbackward = До попереднього шуканого символу
keys-pi-tui-editor-pageup = На сторінку вгору
keys-pi-tui-editor-pagedown = На сторінку вниз
keys-pi-tui-editor-deletecharbackward = Видалити попередній символ
keys-pi-tui-editor-deletecharforward = Видалити наступний символ
keys-pi-tui-editor-deletewordbackward = Видалити попереднє слово
keys-pi-tui-editor-deletewordforward = Видалити наступне слово
keys-pi-tui-editor-deletetolinestart = Видалити до початку рядка
keys-pi-tui-editor-deletetolineend = Видалити до кінця рядка
keys-pi-tui-editor-yank = Вставити вирізане
keys-pi-tui-editor-yankpop = Вставити раніше вирізане
keys-pi-tui-editor-undo = Скасувати
keys-pi-tui-input-newline = Новий рядок
keys-pi-tui-input-submit = Надіслати текст
keys-pi-tui-input-tab = Табуляція або автодоповнення
keys-pi-tui-input-copy = Копіювати виділене
keys-pi-tui-select-up = Вибрати попередній пункт
keys-pi-tui-select-down = Вибрати наступний пункт
keys-pi-tui-select-pageup = Попередня сторінка списку
keys-pi-tui-select-pagedown = Наступна сторінка списку
keys-pi-tui-select-confirm = Підтвердити вибір
keys-pi-tui-select-cancel = Скасувати вибір
keys-pi-tui-altscreen-pageup = Прокрутити на сторінку вгору
keys-pi-tui-altscreen-pagedown = Прокрутити на сторінку вниз
keys-pi-tui-altscreen-halfpageup = Прокрутити на пів сторінки вгору
keys-pi-tui-altscreen-halfpagedown = Прокрутити на пів сторінки вниз
keys-pi-tui-altscreen-lineup = Прокрутити на рядок угору
keys-pi-tui-altscreen-linedown = Прокрутити на рядок униз
keys-pi-tui-altscreen-previousprompt = До попереднього запитання
keys-pi-tui-altscreen-nextprompt = До наступного запитання
keys-pi-tui-altscreen-search = Пошук у розмові
keys-pi-tui-altscreen-searchnext = Наступний збіг
keys-pi-tui-altscreen-searchprevious = Попередній збіг
keys-pi-tui-altscreen-searchclose = Закрити пошук
keys-pi-tui-altscreen-top = Прокрутити на початок
keys-pi-tui-altscreen-bottom = Прокрутити в кінець
keys-pi-app-interrupt = Скасувати або зупинити завдання
keys-pi-app-clear = Очистити поле вводу
keys-pi-app-exit = Вийти, якщо поле порожнє
keys-pi-app-suspend = Призупинити й перевести у фон
keys-pi-app-thinking-cycle = Змінити рівень міркування
keys-pi-app-thinking-save = Зберегти рівень міркування
keys-pi-app-model-cycleforward = Наступна модель
keys-pi-app-model-cyclebackward = Попередня модель
keys-pi-app-model-select = Відкрити вибір моделі
keys-pi-app-tools-expand = Розгорнути або згорнути вивід інструментів
keys-pi-app-thinking-toggle = Показати або приховати міркування
keys-pi-app-session-togglenamedfilter = Увімкнути або вимкнути фільтр іменованих сеансів
keys-pi-app-editor-external = Відкрити в зовнішньому редакторі
keys-pi-app-message-copy = Копіювати виділене або останню відповідь
keys-pi-app-message-followup = Додати повідомлення до черги
keys-pi-app-message-dequeue = Повернути повідомлення з черги в поле вводу
keys-pi-app-clipboard-pasteimage = Вставити зображення, текст або файли в macOS
keys-pi-app-session-new = Новий сеанс
keys-pi-app-session-tree = Відкрити дерево сеансу
keys-pi-app-session-fork = Створити гілку поточного сеансу
keys-pi-app-session-resume = Відновити сеанс
keys-pi-app-tree-foldorup = Згорнути гілку або перейти вище
keys-pi-app-tree-unfoldordown = Розгорнути гілку або перейти нижче
keys-pi-app-tree-editlabel = Змінити мітку в дереві
keys-pi-app-tree-togglelabeltimestamp = Показати або приховати час міток
keys-pi-app-session-togglepath = Показати або приховати шлях сеансу
keys-pi-app-session-togglesort = Змінити сортування сеансів
keys-pi-app-session-rename = Перейменувати сеанс
keys-pi-app-session-delete = Видалити сеанс
keys-pi-app-session-deletenoninvasive = Видалити сеанс за порожнього пошуку
keys-pi-app-models-save = Зберегти вибір моделей
keys-pi-app-models-enableall = Увімкнути всі моделі
keys-pi-app-models-clearall = Зняти вибір усіх моделей
keys-pi-app-models-toggleprovider = Перемкнути всі моделі постачальника
keys-pi-app-models-reorderup = Перемістити модель вище
keys-pi-app-models-reorderdown = Перемістити модель нижче
keys-pi-app-tree-filter-default = Відновити типовий вигляд дерева
keys-pi-app-tree-filter-notools = Приховати результати інструментів у дереві
keys-pi-app-tree-filter-useronly = Показати в дереві лише мої повідомлення
keys-pi-app-tree-filter-labeledonly = Показати в дереві лише записи з мітками
keys-pi-app-tree-filter-all = Показати всі записи дерева
keys-pi-app-tree-filter-cycleforward = Наступний фільтр дерева
keys-pi-app-tree-filter-cyclebackward = Попередній фільтр дерева
scope-count = Вибрано · { $count }
scope-help = Порядок перемикання залежить від порядку вибору. Сеанс буде перезавантажено.
scope-once = Лише цей сеанс
scope-save = Зберегти як типові
scope-clear = Скасувати вибір
scope-offline = Недоступні елементи · { $count }. Очищення чи вибір усіх замінить список.
scope-override = У параметрах запуску задано моделі. В інших сеансах вони збережуть пріоритет.
scope-unavailable = Немає доступних моделей. Перевірте моделі й облікові записи.
trust-project = Папка проєкту
trust-default = Немає збереженого рішення. Діють налаштування Pi.
trust-allowed = Довірений · { $path }
trust-denied = Немає довіри · { $path }
trust-about = Довіра дозволить Pi завантажувати налаштування, встановлювати пакети й запускати розширення проєкту.
trust-saved = Збережено. Перезавантажте сеанс для застосування.
trust-allow = Довіряти проєкту
trust-parent = Довіряти батьківській папці
trust-deny = Не довіряти проєкту
trust-inherit = Видалити рішення для проєкту
trust-applies = Область дії
trust-parent-note = Довіра дозволить розширення в батьківській папці та підпапках без окремих рішень. Цей проєкт успадкує рішення.
trust-deny-note = Після перезавантаження Pi пропустить ресурси проєкту, що вимагають довіри.
trust-reset-note = Застосовуватиметься рішення батьківської папки чи політика Pi. Вона може дозволити розширення.
trust-invalid = Не вдалося визначити область довіри. Перевірте папку й рішення.
import-choose = Вибрати файл JSONL
import-destination = Папка збереження
import-file = Файл сеансу
import-help = Сеанс відкриється в новій вкладці. Перевірте джерело файлу та папку проєкту.
import-info = Повідомлень · { $count } · ID сеансу { $id }
import-invalid = Непідтримуваний формат сеансу Pi JSONL або неповні записи.
import-missing = Сеанс відкриється в поточному проєкті. Недоступна вихідна папка · { $path }
import-name-conflict = Забагато однакових назв. Перейменуйте файл перед імпортом.
import-open = Імпортувати й відкрити
import-read-error = Не вдалося прочитати сеанс. Перевірте шлях і права доступу.
import-size = Виберіть локальний файл JSONL до 128 МіБ.
share-session = Поточний сеанс
share-select = Виберіть сервіс
share-radius = Поточну гілку буде завантажено в Radius. Її бачитиме ваша організація.
share-gist = Увесь сеанс із гілками потрапить до секретного GitHub Gist. Усі, хто має посилання, зможуть його переглянути.
share-private = Запис містить ваші повідомлення, відповіді й результати інструментів. Можливі вміст файлів та особисті дані.
share-review = Перевірити перед надсиланням
share-now = Завантажити й поділитися
share-result = Посилання створено
share-failed = Не вдалося поділитися. Перевірте обліковий запис і мережу.
share-login-github = Для GitHub Gist потрібно ввійти в GitHub CLI.
share-login-radius = Увійдіть у Radius у розділі моделей та облікових записів.
bug-description = Опис
bug-long = Скоротіть опис і повторіть спробу.
bug-none = Без розмови
bug-none-note = Без тексту повідомлень, результатів інструментів і повного тексту помилок. Ваш опис збережеться без змін.
bug-privacy = Звіт містить версію Pi, систему, модель, окремі налаштування та статистику помилок поточної гілки.
bug-receiver = Розробники Pi · radius.pi.dev · приватно
bug-result = Звіт надіслано. Номер наведено нижче.
bug-save-now = Зберегти ZIP
bug-saved = Звіт збережено локально без надсилання розробникам
bug-send-now = Надіслати звіт
bug-session = Додати поточну гілку
bug-summary = Додати підсумок моделі
bug-summary-note = Для підсумку розмова надсилається постачальнику моделі. Можлива плата навіть під час збереження ZIP.
bug-target = Одержувач звіту
bug-upload = Надіслати в Pi…
bug-zip = Зберегти локально…
slash-reload = Перезавантажити сеанси Pi та ресурси проєкту
slash-clear-queue = Очистити чергу
slash-next-model = Наступна модель
slash-next-thinking = Наступний рівень міркування
slash-bash = Виконати команду в проєкті після підтвердження
slash-command = <команда>
slash-quit = Закрити сеанс
terminal-only = Для /{ $name } потрібен термінал Pi
terminal-guide = Введіть /{ $name } у терміналі цього сеансу. Вийдіть із Pi, щоб повернутися.
terminal-in-use = Сеанс відкрито в терміналі Pi. Вийдіть із Pi, щоб повернутися
pi-reconnecting = Відновлюємо зв’язок із Pi…
pi-stop-failed = Не вдалося підтвердити зупинку Pi. Перевірте процес перед перезавантаженням сеансу.
terminal-mcp = Перегляньте стан MCP або керуйте серверами в терміналі Pi
terminal-mcp-status = Показати підключення
terminal-unavailable = Потрібен збережений вільний сеанс без вибору сеансу й режиму виводу в параметрах.
terminal-open-failed = Помилка термінала Pi. Перевірте встановлення й теку проєкту.
thinking-unavailable = Модель не підтримує { $level }. Виберіть рівень зі списку.
chat-export-confirm = Зберегти сеанс у HTML із заміною наявного файлу
chat-bash-wait = Введіть повну команду у вільному сеансі
chat-bash-context = Виконати й додати результат до контексту моделі?
chat-bash-local = Виконати без додавання результату до контексту моделі?
chat-command-confirm = Виконати
chat-command-changed = Сеанс змінився. Дію скасовано
chat-bash-private = bash · Поза контекстом
chat-bash-running = Виконання команди
chat-wait-retry = Очікування повтору
chat-unknown-ui = Для взаємодії { $name } потрібен термінал Pi.
chat-follow-up = Наступний запит
chat-follow-placeholder = Надіслати після поточного завдання…
chat-queue-now = Доповнити
chat-queue-next = У чергу
chat-queue-tip = Змініть режим або додайте в чергу сполученням клавіш
queue-count = Доповнення { $steer } · У черзі { $follow }
queue-empty = Черга порожня
queue-removed = Вилучено з черги · { $count }
queue-unsent = Вилучено з черги
slash-source-extension = розширення
slash-source-prompt = промпт
slash-source-skill = скіл
# What a command takes after its name: square brackets when it also runs
# without it.
slash-arguments-instructions = [інструкції]
slash-arguments-provider = [провайдер]
slash-arguments-name = <назва>
slash-compact = Стиснути історію й звільнити контекст
slash-tree = Відкрити дерево сесії й перейти в іншу точку
slash-fork = Форк від вашого повідомлення (відкриється дерево)
slash-clone = Скопіювати цю сесію в нову
slash-model = Змінити модель
slash-login = Увійти в акаунт провайдера моделей
slash-logout = Вийти з акаунта провайдера моделей
slash-new = Почати нову сесію
slash-name = Перейменувати цю сесію
slash-session = Показати відомості про сесію, витрати й вартість
slash-copy = Скопіювати останню відповідь
slash-export = Експортувати сесію в HTML

## Chat: a question from pi or a plugin

# In the message field while a question waits for typed text.
dialog-answer-placeholder = Введіть відповідь. Enter надішле її, Esc скасує.
dialog-yes = Так
dialog-no = Ні
dialog-answer-below = Дайте відповідь у полі повідомлення нижче
dialog-empty-answer = (порожня відповідь)
dialog-cancelled = Скасовано
dialog-closed = Відповідь більше не очікується
# What the keys under a question do: "↑↓ choose", "Enter answer", "Esc cancel".
dialog-key-choose = вибрати
dialog-key-answer = відповісти
dialog-key-send = надіслати
dialog-key-cancel = скасувати
dialog-or-type = або введіть нижче номер чи свою відповідь
dialog-pi-is-asking = pi запитує
dialog-pi-asked = pi запитав

## Chat: the full output of a command

log-output = Вивід
log-arguments = Аргументи
log-extension = Стан розширень
log-extension-limit = Забагато записів або хибні ключі. Частину записів приховано.
log-details = Подробиці
log-exit = Код виходу { $code }
log-cancelled = Скасовано
log-done = Завершено
log-failed = Помилка
log-untrusted-path = Автоматично відкриваються лише локальні тимчасові журнали Pi.
log-skipped-bytes = Показано кінець виводу. Пропущено байтів на початку — { $count }.
log-lines = { $count ->
    [one] { $count } рядок
    [few] { $count } рядки
   *[many] { $count } рядків
}
log-loading = Завантаження повного логу…
log-file-gone = Повного логу більше немає ({ $error }); це те, що передав pi.
log-showing-the-end = Показано останні 16 МБ; ще { $megabytes } МБ є у файлі логу.
log-live = У реальному часі: найсвіжіший вивід (pi передає до 2000 рядків або 50 КБ). Повний лог відкриється тут, коли команда завершиться.
log-cut-and-gone = pi обрізав цей вивід, а файлу з повним логом більше немає.
log-no-output-yet = Виводу поки немає…
log-no-output = Виводу немає.
log-copy-the-log = Скопіювати лог
log-open-in-editor = Відкрити в редакторі
log-close = Закрити

## Chat: links to other sessions in a tool call

# A short reason next to a link that cannot be opened, then the long one for
# its tooltip.
link-file-not-found = файл не знайдено
link-file-not-found-long = { $file } не існує.
link-unreadable = не читається
link-unreadable-long = Не вдалося прочитати { $file }: { $error }.
link-not-a-session = не сесія pi
link-not-a-session-long = { $file } не є файлом сесії pi.

## Plugins

plugin-show = Показати
plugin-hide = Сховати
plugin-cancel = Скасувати
# What the keys under a plugin's question do: "Enter submit", "Esc cancel".
plugin-key-submit = надіслати
plugin-key-next = далі
plugin-key-cancel = скасувати
plugin-key-move = переміщення
plugin-key-toggle = перемкнути
plugin-key-pick = вибрати
# Under a field for a secret such as an API key.
plugin-secret-note = Потрапить у плагін, а не в модель і не в чат
plugin-next = Далі
plugin-back = Назад
# On a view a plugin draws in a tool call, such as a game.
plugin-playing-elsewhere = Запущено в новішому повідомленні
plugin-release-keyboard = Esc, щоб повернути клавіатуру
plugin-click-to-play = Натисніть, щоб запустити
plugin-starting = Запуск { $title }…
plugin-type-your-answer = Введіть відповідь
plugin-other = Інше
plugin-already-loaded = Плагін { $id } уже завантажено; копію в { $folder } пропущено.
plugin-not-loaded = Плагіни не завантажено: { $errors }
plugin-input = Введення
plugin-secret-placeholder = Вставте або введіть значення
plugin-submit = Надіслати
plugin-unavailable = Плагін «{ $name }» недоступний: { $error }
plugin-no-messages = Плагін «{ $name }» не приймає повідомлення: { $error }
plugin-could-not-start = Не вдалося запустити плагін «{ $name }»: { $error }
plugin-stopped = Плагін «{ $name }» зупинився з помилкою. { $details }

## Search in sessions

search-placeholder = Пошук у сесіях…
search-match-case = Враховувати регістр
search-match-whole-words = Слова повністю
search-use-regular-expression = Регулярний вираз
search-invalid-regular-expression = Неправильний регулярний вираз: { $error }
search-about = Шукає в тому, що написали ви й що відповів pi, у сесіях усіх проєктів з бічної панелі. У виводі інструментів пошук не ведеться.
search-no-matches = Збігів немає
# { $matches } and { $sessions } are numbers that pick the form; { $shown } is
# { $matches } written for reading: "1,204".
search-found = { $matches ->
    [one] { $shown } збіг
    [few] { $shown } збіги
   *[many] { $shown } збігів
} у { $sessions ->
    [one] { $sessions } сесії
   *[other] { $sessions } сесіях
}
# { $found } is the text above.
search-found-truncated = { $found }. Пошук зупинено на { $limit }: уточніть запит, щоб побачити решту
search-matches = { $matches ->
    [one] { $shown } збіг
    [few] { $shown } збіги
   *[many] { $shown } збігів
}
search-searching = Триває пошук
search-more-lines = У цій сесії збігаються й інші рядки; відкрийте її, щоб їх побачити.
# The title of the search.
search-title = Пошук у сесіях
search-close-search = Закрити пошук
search-regex-too-big = регулярний вираз завеликий
search-untitled-session = Сесія без назви

## The Changes panel

changes-modified = Змінено
changes-added = Додано
changes-deleted = Видалено
changes-renamed = Перейменовано
changes-untracked = Не відстежується
changes-renamed-from = Перейменовано з { $path }
# Above the list: "3 files  +12 −4".
changes-files = { $count ->
    [one] { $count } файл
    [few] { $count } файли
   *[many] { $count } файлів
}
changes-more-lines = { $count ->
    [one] ще { $count } рядок не показано
    [few] ще { $count } рядки не показано
   *[many] ще { $count } рядків не показано
}
changes-binary-file = Двійковий файл
changes-no-text-changes = Змін у тексті немає
changes-no-session = Відкрийте сесію, щоб побачити зміни в її проєкті.
changes-reading-git-diff = Читання git diff…
changes-not-a-repository = Цей проєкт не є репозиторієм git.
changes-git-diff-failed = git diff завершився з помилкою: { $error }
changes-none = Змін відносно HEAD немає.
changes-title = Робоче дерево відносно HEAD
changes-refresh = Оновити
changes-could-not-run-git = не вдалося запустити git: { $error }
changes-git-exited-with = git завершився: { $status }

## The Files panel

files-reveal-in-finder = Показати у Finder
files-show-in-file-manager = Показати у файловому менеджері
files-no-session = Відкрийте сесію, щоб побачити файли її проєкту.
files-could-not-read = Не вдалося прочитати теку: { $error }
files-empty = Ця тека порожня.
files-refresh = Оновити
files-open-in-editor = Відкрити в редакторі
files-add-to-message = Додати в повідомлення
files-copy-relative-path = Скопіювати відносний шлях

## Settings

settings-no-such-theme = У теці тем немає теми «{ $name }»; використовується системне оформлення.
settings-could-not-save = не вдалося зберегти: { $error }
settings-not-an-object = у файлі має бути один об'єкт JSON
settings-theme-file-empty = у "themes" немає тем
settings-theme-needs-background = потрібен колір "background" (або "style": {"{"}"editor.background"{"}"})
# A value typed into a setting of a plugin. { $setting } is its title.
settings-does-not-fit = «{ $text }» не підходить для налаштування «{ $setting }».
settings-theme-not-loaded = Тему не завантажено: { $error }
settings-width-standard = Звичайна
settings-width-wide = Широка
settings-width-full = На все вікно
settings-new-theme = Нова тема
settings-could-not-create-a-theme = Не вдалося створити тему: { $error }
settings-open-the-themes-folder = Відкрити теку тем
# The buttons around a text size.
settings-smaller = Менше
settings-larger = Більше
settings-title = Налаштування
settings-about = Зберігаються в { $file }. Головне джерело це файл: редагуйте його вручну або доручіть агенту, застосунок застосує зміни після збереження.
settings-open-settings-json = Відкрити settings.json
settings-file-unreadable = Не вдалося прочитати settings.json, діють попередні налаштування: { $error }
settings-model-providers = Провайдери моделей
settings-language = Мова
settings-language-about = Мова інтерфейсу. «Системна» наслідує мови вашого пристрою. Те, що пишуть pi і модель, не перекладається.
# The first choice of the language: follow the system.
settings-language-system = Системна
settings-your-languages = Свої мови
settings-your-languages-about = Файли Fluent у { $folder }. Файл з іменем нової мови, наприклад de.ftl, додає мову; файл з іменем мови зі списку вище змінює її тексти. Зміни застосовуються після збереження.
settings-new-language = Нова мова
settings-could-not-create-a-language = Не вдалося створити файл мови: { $error }
settings-open-the-languages-folder = Відкрити теку мов
settings-appearance = Оформлення
settings-theme-palette = Палітра теми
settings-theme-palette-about = Вбудовані кольори інтерфейсу й коду.
settings-theme-mode = Режим теми
settings-mode-system = Системний
settings-mode-light = Світлий
settings-mode-dark = Темний
settings-theme-mode-about = «Системний» наслідує світле або темне оформлення пристрою.
settings-your-themes = Свої теми
settings-your-themes-about = Файли JSON у { $folder }. Достатньо шести кольорів; теми Zed теж підходять. Зміни застосовуються після збереження.
settings-chat-width = Ширина чату
settings-chat-width-about = Повідомлення й поле введення не ширші за { $width } px. Іншу ширину можна задати в settings.json.
settings-chat-width-full-about = Повідомлення й поле введення займають усю ширину вікна.
settings-fonts = Шрифти
settings-interface-font = Шрифт інтерфейсу
settings-interface-font-about = Шрифт усього інтерфейсу. ".SystemUIFont" означає системний шрифт.
settings-message-size = Розмір повідомлень
settings-message-size-about = Розмір тексту ваших повідомлень і відповідей агента.
settings-code-font = Шрифт коду
settings-code-font-about = Шрифт блоків коду, виводу інструментів і коду в рядку.
settings-code-size = Розмір коду
settings-code-size-about = Розмір тексту в блоках коду й виводі інструментів.

## Settings: logging pi in to a model provider

login-filter-placeholder = Знайти провайдера…
login-pi-is-not-ready-yet = pi ще не готовий.
login-your-answer = Ваша відповідь
login-could-not-start-pi = Не вдалося запустити pi: { $error }
login-done = Тепер pi може використовувати { $provider }.
login-done-reloaded = Тепер pi може використовувати { $provider }. Відкриті сесії перезавантажено.
login-done-reload-later = Тепер pi може використовувати { $provider }. Перезавантажте сесії (⌘⇧R), коли робота закінчиться, щоб і вони його використовували.
login-could-not-answer-pi = Не вдалося відповісти pi: { $error }
login-logged-out = Ви вийшли з { $provider }. Відкриті сесії використовуватимуть його до перезавантаження (⌘⇧R).
login-about = Увійдіть в акаунт провайдера або вкажіть API-ключ, як через /login у терміналі pi. Вхід виконує сам pi і зберігає дані в { $file }; застосунок їх не читає.
login-asking-pi-about-providers = Запитуємо в pi список провайдерів
login-could-not-list-providers = Не вдалося отримати список провайдерів: { $error }
# How a provider that is ready got its credentials.
login-how-account = акаунт
login-how-api-key = API-ключ
login-how-stored = збережені дані
login-how-environment = змінні середовища або models.json
login-no-provider-yet = У pi ще не налаштовано жодного провайдера.
login-ready = Підключено
# Before the row of provider buttons.
login-log-in-to = Додати обліковий запис
login-more-providers = Показати ще { $count }
login-fewer-providers = Згорнути
login-confirm-logout = Вийти з { $provider }?
login-no-provider-matches = Такого провайдера немає. pi показує ті, у які вміє входити.
login-logging-in-to = Вхід у { $provider }
login-logged-in-to = Вхід у { $provider } виконано
login-cancelled = Вхід у { $provider } скасовано
login-did-not-finish = Вхід у { $provider } не завершено
login-open-in-the-browser = Відкрити в браузері
login-log-out = Вийти
login-send = Надіслати
login-use-an-api-key-instead = Використати API-ключ
login-cancel = Скасувати
login-close = Закрити
login-could-not-run-pi = не вдалося запустити pi: { $error }
login-no-provider-list = pi не повернув список провайдерів
login-refresh = Оновити
login-no-stored-account = Вхід не збережено. Перевірте змінні середовища або models.json.
login-models-unavailable = Статус деяких моделей недоступний. Оновіть список або увійдіть.
login-logout-failed = pi auth logout завершився з помилкою

## pi's version, and updates of pi and its extensions

piup-not-tested-chip = pi { $version } · ще не перевірено
piup-not-tested-tooltip = Застосунок перевірено з pi до { $major }.{ $minor }.x. Має працювати; перевірте оновлення застосунку.
piup-works = Можна оновити Pi без зміни розширень
piup-not-tested = Версія новіша за перевірений діапазон до { $major }.{ $minor }.x
piup-too-new = Застосунок підтримує pi { $major }.x. Спершу оновіть iqpi або дочекайтеся версії з підтримкою pi { $latest }.
piup-title = Оновлення Pi
piup-fallback = pi.dev недоступний. Версію перевірено за офіційним пакетом Pi в npm.
piup-show-new = Нові параметри відображення ({ $count })
piup-from-schema = З локальної версії Pi { $version }. Зміни діятимуть після перезавантаження.
pi-cfg-conflict = Формат { $field } змінився. Початкове значення збережено. Перевірте файл налаштувань.
piup-local-only = Відстежуємо локальну версію
piup-local-check = Перевірити локальну версію
piup-done-pending = { $label } оновлено. Зайняті сеанси перемкнуться після завершення роботи. Незбережені залишаться на старій версії.
chat-unknown-command = /{ $name } не завантажено. Спробуйте /reload або /terminal. Щоб надіслати як текст, додайте слова на початку.
piup-local-change = Версія { $name } змінилася з { $from } на { $to }
piup-ahead = Локальна версія новіша за стабільну { $version }
piup-offline-mode = Pi працює автономно. Перевірки призупинено
piup-details = Про версію
piup-fold = Згорнути подробиці
piup-manual = Перевірка вручну
piup-frequency = Перевірка під час запуску й кожні 6 годин. Ви обираєте час встановлення
piup-now = Щойно перевірено
piup-minutes = Перевірено { $minutes } хв тому
piup-retry-later = Перевіримо версію пізніше. Встановлення потребує підтвердження.
piup-remind-on = Сповіщення ввімкнені
piup-remind-off = Сповіщення вимкнені
piup-environment = У цій конфігурації Pi мережеві перевірки вимкнені
piup-pending = Сеансів на попередній версії · { $count }
piup-pending-help = Активні сеанси перемкнуться після завершення. Незбережені залишаться на попередній версії.
piup-compat-check = Інтерфейс Pi змінився
piup-new-count = Виявлено нових елементів · { $count }
piup-runtime = Сеанс · Pi { $version } · динамічних команд { $count }
piup-runtime-unknown = Сеанс · Pi { $version } · Команди недоступні
piup-local-docs = Локальна версія · RPC { $rpc } · методи інтерфейсу { $ui } · команди термінала { $terminal } · налаштування { $fields }
piup-no-docs = Немає повної довідки. Показано лише стан сеансу.
piup-new = Додано в локальній версії · { $names }
piup-missing = Немає в локальній довідці · { $names }
piup-sync-help = Перезавантаження оновлює моделі, навички та команди. Нові інтерфейси потребують підтримки застосунку.
piup-models = Каталог моделей
piup-model-refresh = Оновити каталог
piup-model-refreshing = Оновлення каталогу
piup-changelog = Список змін
piup-terminal = Відкрити термінал Pi
piup-current = Установлено останню версію Pi
piup-manual-hint = Оновиться лише Pi. Розширення залишаться без змін.
piup-no-curl = Для перевірки оновлень Pi потрібен curl
piup-network-error = Немає зв’язку з Pi. Перевірте мережу й повторіть спробу.
piup-offline = Pi в автономному режимі. Мережева перевірка недоступна.
piup-invalid-response = Хибні відомості про версію Pi. Оновлення пропущено.
piup-release-changed = Інсталяція або версія Pi змінилася. Повторіть перевірку.
piup-verify-failed = Очікувалася версія { $expected }, знайдено { $actual }. Перевірте шлях до Pi.
piup-verify-unreadable = Не вдалося перевірити версію Pi. Перевірте встановлення й повторіть спробу.
piup-command-failed = Помилка або тайм-аут оновлення Pi. Перевірте мережу й права на встановлення.
pi-cfg-invalid-number = Хибне число для { $field }. Відновлено попереднє значення.
piup-update-pi = Оновити Pi
piup-updating-pi-to = Оновлення pi до { $latest }
piup-check-for-app-updates = Перевірити оновлення застосунку
piup-updating-package = Оновлення { $package }
piup-update = Оновити
piup-extension-updates = Оновлення розширень
# After an update. { $label } is one of the "Updating …" texts above.
piup-done = Оновлення завершено · { $label }
piup-done-reloaded = Оновлення завершено · { $label }. Неактивні сеанси перезавантажено.
# Some sessions were reloaded; these were not, because pi is working in them.
piup-done-reload = Оновлення завершено · { $label }. Перезавантажте зайняті сеанси після завершення роботи.
piup-failed = { $label }: помилка: { $error }
# In the title bar, when extensions have updates.
piup-extensions = { $count ->
    [one] { $count } розширення
    [few] { $count } розширення
   *[many] { $count } розширень
}
piup-update-all = Оновити всі ({ $count })
piup-updating-extensions = { $count ->
    [one] Оновлення { $count } розширення
   *[other] Оновлення { $count } розширень
}

## Running pi

pi-not-found = pi не знайдено. Встановіть pi або вкажіть шлях до нього в PI_EXECUTABLE.
pi-version-unreadable = Не вдалося дізнатися версію { $program }: { $details }
pi-too-old = Встановлений pi { $version } ({ $program }) застарий: застосунку потрібен pi { $needed } або новіший. Оновіть pi і відкрийте застосунок знову.
pi-too-new = Встановлений pi { $version } ({ $program }) це нова мажорна версія: застосунок підтримує pi { $major }.x. Перевірте оновлення застосунку.
# A setup names a pi that is not there.
pi-no-such-file = такого файлу немає
pi-could-not-run-pi = не вдалося запустити pi: { $error }
pi-update-failed = pi update завершився з помилкою
pi-unexpected-output = неочікуваний вивід `{ $output }`
pi-exited-with = завершився: { $status }
pi-timed-out = час вийшов, а зупинити не вдалося: { $error }
pi-no-answer = немає відповіді за { $seconds } с
pi-exited-before-rename = pi завершився, не перейменувавши сесію
pi-rename-failed = не вдалося перейменувати
pi-process-stopped = процес зупинено
pi-process-no-input = процес не приймає введення

## Updating the app

update-not-in-dev-build = оновлення працюють у встановленому застосунку, а не в збірці для розробки
update-download-gone = завантаженого оновлення більше немає; його буде завантажено знову
update-could-not-restart = не вдалося перезапуститися для оновлення: { $error }
update-app-not-found = не вдалося знайти застосунок для перезапуску: { $error }
update-could-not-relaunch = не вдалося перезапуститися: { $error }; відкрийте застосунок знову
update-unexpected-answer = неочікувана відповідь GitHub: { $error }
update-could-not-run-curl = не вдалося запустити curl: { $error }
update-github-did-not-answer = GitHub не відповів: { $error }
update-no-home = немає домашньої теки
update-no-app-inside = у завантаженому архіві немає застосунку
update-wrong-app = завантажено не iqpi { $version } ({ $identifier } { $found })
update-cannot-write-move = не вдалося записати поруч із застосунком у { $folder } ({ $error }); перенесіть застосунок у теку, куди можна писати
update-app-does-not-run = завантажений застосунок не запускається: { $error }
update-wrong-version = завантажено не iqpi { $version } ({ $found })
update-cannot-write = не вдалося записати поруч із застосунком у { $folder } ({ $error })
update-could-not-replace = не вдалося замінити застосунок: { $error }
update-could-not-install = не вдалося встановити оновлення: { $error }
update-app-has-no-name = у застосунку немає імені
update-missing-key = у завантаженому застосунку немає { $key }

## Deleting a session file

trash-failed = не вдалося перемістити файл у Кошик
trash-failed-recycle-bin = не вдалося перемістити файл у Кошик
trash-no-tool = немає програми для роботи з кошиком (встановіть gio, kioclient або trash-cli)

## Dates and durations

# { $month } is a number from 1 to 12.
month-short = { $month ->
    [1] січ
    [2] лют
    [3] бер
    [4] квіт
    [5] трав
    [6] черв
    [7] лип
    [8] серп
    [9] вер
    [10] жовт
    [11] лист
   *[12] груд
}
# When a message was sent: "12 Nov 14:05", "12 Nov 2025 14:05" and, in the
# tooltip, "12 Nov 2025, 14:05:09".
time-this-year = { $day } { month-short } { $time }
time-other-year = { $day } { month-short } { $year } { $time }
time-full = { $day } { month-short } { $year }, { $time }
# How long ago a session was used, next to it in the sidebar: "now", "5m",
# "2h", "3d". Keep it short.
age-now = зараз
age-minutes = { $count }хв
age-hours = { $count }год
age-days = { $count }д
# How long a tool ran: "850 ms", "4.2 s", "3 m 05 s".
duration-ms = { $ms } мс
duration-s = { $seconds } с
duration-m-s = { $minutes } хв { $seconds } с
# The time left until a limit resets or the prompt cache expires.
until-under-a-minute = менше хвилини
until-minutes = { $minutes } хв
until-hours = { $hours } год { $minutes } хв
until-days = { $days } д { $hours } год
# The limits of a subscription plan.
limit-weekly = тижневий ліміт
limit-daily = денний ліміт
limit-hours = ліміт на { $hours } год
limit-minutes = ліміт на { $minutes } хв

## pi setups: a pi of its own for a project

setups-not-a-list = "pi_setups" має бути списком сетапів.
setups-no-name = У сетапу { $number } в "pi_setups" немає "name", його пропущено.
setups-duplicate = Є два сетапи з назвою «{ $name }»; другий пропущено.
setups-project-twice = { $project } вказано в сетапах «{ $first }» і «{ $second }»; він працює на «{ $first }».
# pi is working in these projects, so their sessions were not restarted.
setups-reload-to-apply = Сетап pi змінився для: { $projects }. Перезавантажте сесії проєкту (⌘⇧R), коли pi закінчить, щоб вони його використовували.
# The section of Settings.
setups-title = Профілі запуску
setups-about = Сетап визначає, як pi працює для його проєктів: який pi і яка тека агента з власними акаунтами, налаштуваннями й розширеннями. Проєкт, якого немає в жодному сетапі, працює на pi за замовчуванням. Змінні й аргументи для pi задаються в settings.json.
# The pi found on the system, with its own agent folder.
setups-default = За замовчуванням
# The menu of a project in the sidebar.
setups-menu-title = На чому працює проєкт
setups-manage = Налаштувати сетапи…
setups-new = Новий сетап
# The name a new setup gets.
setups-new-name = Сетап { $number }
setups-remove = Видалити сетап
setups-field-name = Назва
setups-field-agent-dir = Тека агента
setups-field-pi = pi
# Shown in the empty pi field of a setup.
setups-field-pi-placeholder = pi, знайдений у системі
setups-projects = { $count ->
    [one] { $count } проєкт
    [few] { $count } проєкти
   *[many] { $count } проєктів
}
# A setup also sets environment variables and arguments in settings.json.
setups-extras = Змінних: { $variables }, аргументів: { $arguments }
# Above the list of model providers: whose accounts they are.
setups-providers-of = Акаунти сетапу

# Wallpaper
wallpaper-title = Wallpaper
wallpaper-mode = Backdrop mode
wallpaper-mode-about = Switch between theme, translucent wallpaper, or pure black (keeps your library).
wallpaper-mode-normal = Theme
wallpaper-mode-wallpaper = Wallpaper
wallpaper-mode-black = Solid black
wallpaper-sources = Wallpaper library
wallpaper-sources-about = Link local folders or images directly without copying files (PNG, JPG, WebP).
wallpaper-connect-folder = Link folder
wallpaper-add-image = Add image
wallpaper-refresh = Refresh
wallpaper-next = Next
wallpaper-folder-missing = Folder unavailable
wallpaper-folder-count = { $count } images
wallpaper-disconnect = Unlink
wallpaper-fit = Display fit
wallpaper-fit-about = How the wallpaper fills the window.
wallpaper-fit-cover = Cover
wallpaper-fit-contain = Contain
wallpaper-fit-stretch = Stretch
wallpaper-glass-transparency = Прозорість скла
wallpaper-glass-transparency-about = Посуньте праворуч, щоб краще бачити шпалери. Навіть на максимумі текст збереже контраст.
wallpaper-glass-blur = Сила розмиття
wallpaper-glass-blur-about = За 0% шпалери чіткі. Посуньте праворуч, щоб розмити деталі під склом.
wallpaper-glass-reset = Скинути ефект скла
wallpaper-glass-reset-about = Повернути прозорість і розмиття до 50%, зберігши рівень затемнення тла.
wallpaper-dim = Типове затемнення
wallpaper-dim-about = Для шпалер без власного налаштування, від 0% (оригінал) до 95% (найтемніше)
wallpaper-dim-image = Свій рівень
wallpaper-dim-current = Збережіть затемнення для «{ $name }» або вимкніть, щоб застосувати типове значення
wallpaper-dim-uniform = Для всіх
wallpaper-dim-uniform-about = Усі шпалери використовуватимуть типове значення до вимкнення цього параметра
wallpaper-dim-locked = Вимкніть «Для всіх», щоб налаштувати ці шпалери
wallpaper-dim-using-default = Типове { $percent }%
wallpaper-rotation = Auto rotation
wallpaper-rotation-about = Automatically cycle through your wallpaper library while open.
wallpaper-on = On
wallpaper-off = Off
wallpaper-minutes = { $count } min
wallpaper-accent = Accent color
wallpaper-accent-about = Extract a matching accent color from the active wallpaper.
wallpaper-accent-wallpaper = From wallpaper
wallpaper-accent-theme = From theme
wallpaper-empty = No wallpapers linked yet. Click "Link folder" or "Add image" to start without copying files.
wallpaper-library-count = { $count } wallpapers
wallpaper-prev-page = Prev
wallpaper-next-page = Next
wallpaper-active-badge = Active
wallpaper-too-many-folders = At most { $max } folders can be linked at once.
wallpaper-file-too-large = Image exceeds the 16 MB limit.
wallpaper-unreadable = Не вдалося прочитати «{ $name }». Виберіть інше зображення.
wallpaper-pixel-limit = Зависока роздільна здатність. Виберіть менше зображення.
wallpaper-invalid-source = Виберіть доступну папку або файл PNG, JPEG чи WebP до 16 МБ
wallpaper-too-many-images = Можна додати до { $max } зображень
wallpaper-preview = Затемнення { $percent }%
wallpaper-scanning = Завантаження зображень…

# Collapsible settings sections
settings-sec-wallpaper = Шпалери
settings-sec-pi-engine = Рушій Pi
settings-sec-pi-plugins = Розширення Pi
settings-sec-models = Моделі й облікові записи
settings-sec-appearance = Вигляд
settings-sec-language = Мова й інше

# Pi engine settings & plugin manager
pi-scope-terminal = Terminal Pi
pi-cfg-no-path = Could not locate the Pi configuration folder.
pi-cfg-locked = Налаштування Pi зараз зайняті. Повторіть спробу трохи пізніше.
pi-cfg-open-json = Open JSON
pi-cfg-sync-to-terminal = Sync to Terminal Pi
pi-cfg-sync-profile = Синхронізувати з { $name }
pi-cfg-synced = Synced Pi preferences to { $target }.
pi-cfg-reload-sessions = Reload sessions
pi-cfg-target-path = { $path } · Перезавантажте сеанси, щоб застосувати зміни

pi-sub-model = Model & Thinking
pi-sub-tools = Tools & Interaction
pi-sub-sessions = Sessions & Compaction
pi-sub-terminal = Terminal & Display
pi-sub-network = Network & Retries
pi-sub-shell = Shell & Updates
pi-sub-extras = Інші параметри
pi-extra-auto = Авто
pi-extra-default = Типово
pi-extra-notice = Вартість прогрівання кешу
pi-extra-tree = Фільтр дерева термінала
pi-extra-tree-tools = Без інструментів
pi-extra-tree-user = Мої повідомлення
pi-extra-tree-label = З мітками
pi-extra-shrink = Вилучати порожні рядки під час скорочення
pi-extra-links = Посилання термінала
pi-extra-color = Повноколірний термінал
pi-extra-protocol = Протокол зображень термінала
pi-extra-indent = Відступ коду у пробілах
pi-extra-models = Моделі для перемикання через кому
pi-extra-budget = Бюджет міркування · { $level } (токени)
pi-extra-theme = Тема термінала
pi-extra-images = Ширина зображення у клітинках
pi-extra-scroll = Рядків за прокручування (1–100)
pi-extra-timeout = Час очікування провайдера (мс)
pi-extra-retries = Кількість повторів провайдера
pi-extra-delay = Максимальна затримка повтору (мс)

pi-opt-streaming = Streaming
pi-opt-idle = Idle
pi-opt-one-at-a-time = One at a time
pi-opt-all = All at once
pi-opt-ask = Ask
pi-opt-always = Always
pi-opt-never = Never
pi-opt-header-only = Header only

pi-s-default-provider = Default provider
pi-s-default-provider-desc = Startup AI provider name (leave blank for automatic).
pi-s-default-model = Default model
pi-s-default-model-desc = Startup model ID (leave blank for automatic).
pi-s-thinking-level = Default thinking level
pi-s-thinking-level-desc = Reasoning depth for new Pi sessions.
pi-s-hide-thinking = Hide thinking block
pi-s-hide-thinking-desc = Hide model reasoning blocks in transcripts.
pi-s-cache-warming = Prompt cache warming
pi-s-cache-warming-desc = Keep eligible prompt caches warm during runs or idle gaps.
pi-s-notice-cache-misses = Cache-miss notices
pi-s-notice-cache-misses-desc = Warn when a response re-bills prompt cache.
pi-s-notice-compaction = Compaction cost notices
pi-s-notice-compaction-desc = Show cost of context compactions and summaries.
pi-s-notice-reasoning-drops = Reasoning drop notices
pi-s-notice-reasoning-drops-desc = Warn when a provider drops reasoning items.

pi-s-default-tools = Enabled built-in tools
pi-s-default-tools-desc = Toggle which built-in tools Pi loads at startup (defaultTools).
pi-s-steering-mode = Steering queue mode
pi-s-steering-mode-desc = How queued mid-run messages are delivered.
pi-s-followup-mode = Follow-up queue mode
pi-s-followup-mode-desc = How queued follow-up messages are delivered.
pi-s-project-trust = Default project trust
pi-s-project-trust-desc = Trust policy for project-local .pi configurations.
pi-s-double-esc = Double-Esc action
pi-s-double-esc-desc = Action on double Escape in terminal Pi.
pi-s-codemode-mode = CodeMode presentation
pi-s-codemode-mode-desc = How codemode exposes tools (on / only).
pi-s-codemode-budget = CodeMode inline budget
pi-s-codemode-budget-desc = Token budget for inline tool declarations (0 = default).

pi-s-compaction-enabled = Auto compaction
pi-s-compaction-enabled-desc = Automatically summarize older context near window limit.
pi-s-compaction-reserve = Compaction reserve tokens
pi-s-compaction-reserve-desc = Free context tokens below which compaction triggers.
pi-s-compaction-keep = Keep recent tokens
pi-s-compaction-keep-desc = Recent tokens retained verbatim during compaction.
pi-s-branch-reserve = Branch summary reserve
pi-s-branch-reserve-desc = Tokens reserved when summarizing branch history.
pi-s-branch-skip = Skip branch summary prompt
pi-s-branch-skip-desc = Skip asking before summarizing branches.
pi-s-share-dest = Session share target
pi-s-share-dest-desc = Destination used by /share (auto / gist / radius).
pi-s-session-dir = Custom session directory
pi-s-session-dir-desc = Override where Pi stores session files.
pi-s-external-editor = External editor
pi-s-external-editor-desc = Command used by terminal Pi external-editor shortcut.

pi-s-tui-mode = Terminal UI mode
pi-s-tui-mode-desc = Fullscreen or regular terminal scrolling mode.
pi-s-quiet-startup = Quiet startup
pi-s-quiet-startup-desc = Hide startup banner and loaded resource listing in terminal Pi.
pi-s-hw-cursor = Hardware cursor
pi-s-hw-cursor-desc = Use native terminal cursor for IME compatibility.
pi-s-fs-copy = Copy on select (fullscreen)
pi-s-fs-copy-desc = Automatically copy selected text in fullscreen terminal Pi.
pi-s-fs-scrollbar = Fullscreen scrollbar
pi-s-fs-scrollbar-desc = Scrollbar visibility in fullscreen terminal Pi.
pi-s-fs-exit = Fullscreen exit output
pi-s-fs-exit-desc = Print full transcript or resume hint on terminal exit.
pi-s-autocomplete-max = Autocomplete max visible
pi-s-autocomplete-max-desc = Max visible completion entries (3–20).
pi-s-editor-pad-x = Editor horizontal padding
pi-s-editor-pad-x-desc = Terminal editor side padding in cells (0–3).
pi-s-output-pad = Transcript output padding
pi-s-output-pad-desc = Horizontal transcript padding in terminal Pi (0 or 1).
pi-s-term-images = Terminal inline images
pi-s-term-images-desc = Display inline images in supported terminals.
pi-s-term-progress = Terminal tab progress
pi-s-term-progress-desc = Show OSC 9;4 progress in terminal tab bar.
pi-s-img-autoresize = Auto-resize images
pi-s-img-autoresize-desc = Resize images to at most 2000×2000 before sending to models.
pi-s-img-block = Block sending images
pi-s-img-block-desc = Prevent images from being sent to models.
pi-s-mermaid = Mermaid diagram rendering
pi-s-mermaid-desc = Render Mermaid diagrams off, on final, or streaming.

pi-s-transport = Provider transport
pi-s-transport-desc = Preferred network transport (auto / SSE / WebSocket).
pi-s-http-proxy = HTTP / HTTPS proxy
pi-s-http-proxy-desc = Proxy URL for Pi-managed HTTP requests.
pi-s-http-timeout = HTTP idle timeout (ms)
pi-s-http-timeout-desc = Header/body idle timeout in milliseconds (0 disables).
pi-s-ws-timeout = WebSocket timeout (ms)
pi-s-ws-timeout-desc = WebSocket connection timeout in milliseconds.
pi-s-retry-enabled = Automatic retries
pi-s-retry-enabled-desc = Retry transient provider failures automatically.
pi-s-retry-max = Max retries
pi-s-retry-max-desc = Maximum automatic retry attempts (default 3).
pi-s-retry-base = Retry base delay (ms)
pi-s-retry-base-desc = Initial exponential backoff delay (default 2000).
pi-s-retry-cap = Retry max delay (ms)
pi-s-retry-cap-desc = Maximum retry backoff cap (default 60000).

pi-s-shell-path = Custom shell path
pi-s-shell-path-desc = Override shell executable used by Pi bash tool.
pi-s-shell-prefix = Shell command prefix
pi-s-shell-prefix-desc = Prefix prepended to every shell command.
pi-s-skill-commands = Skill slash commands
pi-s-skill-commands-desc = Register skills as /skill:name slash commands.
pi-s-collapse-changelog = Collapse changelog
pi-s-collapse-changelog-desc = Condense update changelogs to one line per package.
pi-s-warn-anthropic = Anthropic extra usage warning
pi-s-warn-anthropic-desc = Warn when subscription auth may incur extra usage.

pi-ext-builtins-title = Official Pi Built-in Extensions
pi-ext-mcp-desc = Built-in MCP server integration and tool bridging.
pi-ext-codemode-desc = Batch tool execution via scriptable codemode.
pi-ext-tool-search-desc = On-demand dynamic tool discovery.
pi-ext-llama-desc = Local llama.cpp model runner integration.

pi-pkg-installed-title = Installed Pi Packages ({ $count })
pi-pkg-installed-count = { $count } installed
pi-pkg-update-all = Update all
pi-pkg-config = Вибрати ресурси пакетів
pi-pkg-configuring = Виберіть ресурси в терміналі Pi. Після виходу список оновиться.
pi-pkg-configured = Налаштування перечитано. Перезавантажте сеанси для застосування вибору ресурсів.
pi-pkg-none-installed = No external Pi packages installed in this scope yet.
pi-pkg-filtered-note = Uses custom resource filters in settings.json
pi-pkg-uninstall = Uninstall
pi-pkg-install = Install
pi-pkg-pick-local = Local folder
pi-pkg-install-placeholder = npm:pi-web-access, git:github.com/user/repo, or local path
pi-pkg-empty-source = Enter a package name, git URL, or local path first.
pi-pkg-invalid-source = Неприпустиме джерело пакета. Перевірте назву, репозиторій або шлях.
pi-pkg-command-failed = Не вдалося завершити операцію з пакетом. Перевірте джерело, мережу та права на теку.
pi-pkg-installing = Installing { $source }…
pi-pkg-installed = Installed { $source }
pi-pkg-removing = Uninstalling { $source }…
pi-pkg-removed = Cleanly uninstalled { $source }
pi-pkg-updating = Updating installed Pi packages…
pi-pkg-updated = All installed Pi packages are up to date.

pi-pkg-gallery-title = Official Pi Package Gallery (npm keywords:pi-package)
pi-pkg-search-placeholder = Search official Pi plugins (e.g. web, mcp, subagent, memory)…
pi-pkg-search = Search
pi-pkg-searching = Searching official Pi package registry…
pi-pkg-gallery-hint = Search or click a tag above to browse official Pi packages and install/uninstall cleanly in one click.
pi-pkg-tag-popular = Popular
pi-pkg-tag-web = Web Search
pi-pkg-tag-subagent = Subagents
pi-pkg-tag-memory = Memory

hub-update-available = Доступна версія iqpi { $version }. Оновіть у Налаштуваннях.
hub-restart-drafts-question = Перезапустити для оновлення iqpi?
update-check-app = Перевірити оновлення оболонки
update-checking = Перевірка оновлень iqpi…
update-download-now = Оновити iqpi
update-available = Версія iqpi { $version } доступна на GitHub Releases.
update-portable-hint = Оновлення портативної версії замінює iqpi.exe та зберігає теку data.
update-checksum-missing = У SHA256SUMS.txt відсутній запис для { $asset }
update-checksum-mismatch = Невідповідність контрольної суми SHA-256 для { $asset }
update-source-repo = Джерело оновлень: GitHub · { $repo }
update-mirror-title = Дзеркало оновлень оболонки
update-mirror-about = Необов’язковий HTTPS-префікс для завантажень із GitHub (наприклад, https://ghfast.top). Контрольні суми все одно перевіряються напряму.
update-mirror-clear = Очистити
update-mirror-https-only = Адреса дзеркала має починатися з https://
tray-show = Показати iqpi
tray-hide = Згорнути в трей
tray-quit = Вийти з iqpi
settings-tray-group = Системний трей
settings-tray-icon = Значок у треї
settings-tray-icon-about = Показувати значок iqpi в області сповіщень Windows.
settings-close-to-tray = Згортати в трей при закритті
settings-close-to-tray-about = Ховати вікно в трей замість виходу при натисканні кнопки закриття.
settings-performance-group = Пам'ять і продуктивність
settings-idle-hibernate = Сон неактивних сесій
settings-idle-hibernate-about = Звільняти фонові процеси Pi при простої; при поверненні з'єднання відновиться автоматично.
settings-hibernate-off = Вимкнено
settings-hibernate-minutes = { $minutes } хв
chat-export-formats = Експорт підтримує .html/.htm та .jsonl (або введіть /export jsonl для вибору файлу).
chat-exported = Гілку сесії експортовано до { $path }
cmd-changelog = Журнал змін Pi
changelog-unavailable = Файл журналу змін для поточної інсталяції Pi не знайдено.
changelog-open-file = Відкрити файл
pi-res-scope-global = Глобально
pi-res-scope-project = Перевизначення проєкту
pi-res-search-placeholder = Фільтр розширень, навичок, шаблонів, тем…
pi-res-loading = Завантаження ресурсів пакетів…
pi-res-empty = Відповідних ресурсів не знайдено.
pi-res-ext = Розш.
pi-res-skill = Навичка
pi-res-prompt = Шаблон
pi-res-theme = Тема
settings-sec-mcp = Сервери MCP
slash-mcp = Керування серверами MCP
mcp-about = Налаштування глобальних і проєктних серверів MCP, режимів доступу та OAuth-входу без термінала.
mcp-refresh = Перевірити
mcp-add = Додати сервер
mcp-empty = Сервери MCP ще не налаштовано.
mcp-scope-global = Глобально
mcp-scope-project = Проєкт
mcp-scope-override = Перевизначення
mcp-status-connected = Підключено ({ $count } інстр.)
mcp-status-auth = Потрібен вхід
mcp-status-unprobed = Не перевірено
mcp-login = Увійти
mcp-logout = Вийти
mcp-remove = Видалити сервер
mcp-exposure = Доступність:
mcp-name = Назва
mcp-command = Команда
mcp-args = Аргументи
mcp-bearer-env = Змінна Bearer
mcp-desc = Опис
mcp-desc-placeholder = Необов’язковий короткий опис для моделі
mcp-save = Зберегти
mcp-saved = Сервер MCP { $name } збережено
mcp-updated = Сервер MCP { $name } оновлено
mcp-removed = Сервер MCP { $name } видалено
mcp-logged-in = Виконано вхід на сервер MCP { $name }
mcp-logged-out = Виконано вихід із сервера MCP { $name }
mcp-auth-failed = Помилка команди автентифікації MCP.
mcp-invalid-name = Назва має містити 1–64 символи: літери, цифри, '-' або '_'.
mcp-invalid-transport = Вкажіть команду або URL http:// / https://.

login-auth-reason = Деталі стану: { $reason }
models-invalid-id = ID провайдера: 1–128 символів без пробілів, не починаючи з '-'.
models-invalid-url = Базовий URL має починатися з http:// або https:// без пробілів.
models-invalid-api = Оберіть протокол API.
models-invalid-number = Вікно контексту та макс. токенів мають бути додатними числами.
models-name-placeholder = Відображувана назва (необов'язково)
models-saved = Власного провайдера { $id } збережено
models-removed = Власного провайдера { $id } видалено
models-custom-title = Власні провайдери та ендпоїнти (models.json)
models-custom-about = Налаштування OpenAI-compatible, Anthropic, Gemini, vLLM чи Ollama у models.json.
models-open-file = Відкрити models.json
models-add-provider = Додати провайдера
models-field-id = ID провайдера
models-field-name = Відображувана назва
models-field-api = Протокол API
models-field-base-url = Базовий URL
models-field-api-key = Ключ API або $ENV_VAR
models-field-models = ID моделей (через кому)
models-field-context = Вікно контексту
models-field-max-tokens = Макс. токенів
models-flag-reasoning = Міркування
models-flag-image = Підтримка зображень
models-flag-auth-header = Заголовок Bearer authHeader
models-custom-empty = У models.json ще немає власних провайдерів.
slash-llama = Керування локальними моделями llama.cpp
llama-invalid-url = URL роутера має починатися з http:// або https:// без пробілів.
llama-connect-error = Не вдалося підключитися до роутера llama.cpp за адресою { $url }.
llama-invalid-repo = Введіть ідентифікатор GGUF у форматі owner/repo[:quant] без пробілів.
llama-loaded = Завантажено модель { $id }
llama-unloaded = Вивантажено модель { $id }
llama-download-started = Розпочато завантаження { $repo }
llama-title = Локальні моделі (llama.cpp Router)
llama-about = Завантаження, вивантаження та скачування GGUF-моделей на локальному роутері llama.cpp (/llama).
llama-open = Відкрити роутер
llama-collapse = Сховати
llama-loading = Опитування роутера llama.cpp…
llama-empty = На цьому роутері ще немає GGUF-моделей.
llama-load = Завантажити
llama-unload = Вивантажити
llama-download = Скачати
llama-gated = Доступ обмежено
setups-field-tools = Дозволені інструменти (--tools)
setups-field-exclude-tools = Виключені інструменти (--exclude-tools)
setups-field-append-prompt = Дод. системний промпт (--append-system-prompt)
setups-append-prompt-placeholder = Необов’язкові інструкції до системного промпту
pi-res-context-title = Підключені файли контексту (AGENTS.md / CLAUDE.md)
pi-res-context-global = Глобально
pi-res-context-project = Проєкт
assistant-voice-custom = Власний промпт
assistant-prompt-placeholder = Введіть дод. системний промпт для нових і перезавантажених чатів…
assistant-prompt-save = Зберегти
assistant-prompt-reload = Застосувати й перезавантажити чати
assistant-prompt-open-agents = Глобальний AGENTS.md
assistant-prompt-per-setup = Перевизначення запусків
close-tray-prompt-title = Закрити вікно чи згорнути в трей?
close-tray-prompt-about = Оберіть, чи залишити iqpi у системному треї Windows, чи завершити роботу повністю. Це можна змінити в налаштуваннях.
close-tray-hide = Згорнути в трей
close-tray-always-hide = Завжди згортати в трей
close-tray-quit = Вийти повністю
settings-close-behavior = Дія кнопки закриття
settings-close-behavior-about = Питати, ховати в трей Windows або виходити під час закриття вікна.
settings-close-ask = Питати щоразу
settings-close-tray = Ховати в трей
settings-close-quit = Виходити одразу
settings-wake-hotkey = Гаряча клавіша виклику вікна
settings-wake-hotkey-about = Глобальна комбінація Windows для показу або приховування вікна з будь-якої програми (напр. F3, Ctrl+X, Alt+Space).
settings-hotkey-record = Записати
settings-hotkey-recording = Натисніть клавіші… (Esc скасувати)
settings-hotkey-clear = Очистити
settings-hotkey-active = Активна гаряча клавіша: { $key }
settings-hotkey-conflict = Не вдалося зареєструвати { $key }; можливо, її використовує інша програма.
settings-hotkey-need-modifier = Для звичайних клавіш додайте Ctrl, Alt або Win (F1–F24 працюють окремо).
settings-hotkey-invalid = Непідтримуваний формат. Спробуйте, наприклад, F3, Ctrl+X або Alt+Space.

media-loading = Завантаження зображення…
media-load-failed = Не вдалося завантажити зображення: { $error }
media-retry = Повторити
media-open-browser = Відкрити у браузері
media-copy-image = Копіювати зображення
media-save-image = Зберегти як…
media-reveal-file = Показати в теці
media-fit = За розміром
media-zoom-in = Збільшити
media-zoom-out = Зменшити
media-prev = Попереднє
media-next = Наступне

menu-open-link = Відкрити посилання
menu-copy-link = Копіювати адресу посилання
menu-reveal-in-folder = Показати в теці

toast-copied = Скопійовано до буфера
toast-link-copied = Посилання скопійовано
toast-image-copied = Зображення скопійовано
toast-image-saved = Зображення збережено
toast-image-copy-failed = Помилка копіювання зображення: { $error }
toast-image-save-failed = Помилка збереження зображення: { $error }
toast-link-not-found = Ціль не знайдено: { $target }
code-lines = { $count } рядків
code-preview = Попередній перегляд
code-wrap = Перенесення
code-scroll = Прокрутка
code-collapse = Згорнути
code-expand = Розгорнути
code-expand-more = Показати всі { $count } рядків
code-save = Зберегти як
table-copy-md = Копіювати Markdown
table-copy-tsv = Копіювати TSV
chat-regenerate = Згенерувати знову
chat-jump-bottom = Перейти донизу
mention-scanning = Сканування файлів проєкту…
mention-empty = Відповідних файлів не знайдено
mention-insert = Вставити шлях до файлу
snippets-title = Шаблони промптів
snippets-add = Новий шаблон
snippets-empty = Ще немає збережених шаблонів
snippets-name-placeholder = Назва шаблона…
snippets-body-placeholder = Текст промпта для вставки…
snippets-save = Зберегти
snippets-delete = Видалити шаблон
toast-preview-opened = Попередній перегляд відкрито в браузері
toast-file-saved = Збережено у файл
toast-file-save-failed = Помилка збереження файлу: { $error }
toast-snippet-saved = Шаблон збережено
toast-snippet-deleted = Шаблон видалено
tray-new-chat = Новий чат
tray-settings = Налаштування
notify-done-title = Завдання виконано
notify-done-body = У чаті { $title } готова відповідь.
notify-failed-title = Помилка виконання
notify-failed-body = Робота { $title } зупинилася через помилку.
notify-waiting-title = Потрібне підтвердження
notify-waiting-body = { $title } очікує на вашу відповідь або підтвердження.
settings-bg-notify = Фонові сповіщення
settings-bg-notify-about = Показувати сповіщення Windows і блимати на панелі завдань після завершення або запиту підтвердження.
settings-autostart = Запускати разом із Windows
settings-autostart-about = Автоматично запускати iqpi згорнутим у трей після входу в систему.
settings-autostart-portable-only = Доступно лише для портативної збірки
toast-autostart-enabled = Автозапуск Windows увімкнено
toast-autostart-disabled = Автозапуск Windows вимкнено
toast-autostart-failed = Не вдалося змінити автозапуск: { $error }
settings-wechat-auto-connect = Підтримувати зв’язок WeChat з iqpi
settings-wechat-auto-connect-about = Очищати завислі блокування під час запуску, блокувати сплячий режим для моста, перепідключатися після збою та коректно відключатися при виході.
hub-wechat-reconnecting = Сесія моста WeChat несподівано завершилася; перепідключення…
hub-wechat-taking-over = Перемикання підключення WeChat зі старої вкладки на поточну сесію…
weixin-mirror-title = Дзеркало WeChat
weixin-badge-online = WeChat онлайн
weixin-badge-login = Вхід у WeChat
weixin-badge-starting = WeChat запускається
weixin-badge-stopped = WeChat зупинено
weixin-status-running = Демон мосту запущено
weixin-status-running-pid = Демон мосту запущено (PID { $pid })
weixin-status-waiting-login = Очікування входу у WeChat
weixin-status-starting = Демон мосту запускається
weixin-status-stopped = Демон мосту зупинено
weixin-mirror-subtitle = Живе дзеркало pi-weixin-bridge лише для читання
weixin-mirror-synced-at = Синхронізовано { $time }
weixin-mirror-truncated = Показано останні 64 MiB сесії; старіші повідомлення приховано.
weixin-empty-running = Очікування нових повідомлень WeChat…
weixin-empty-stopped = Демон мосту зупинено. Запустіть його, щоб синхронізувати нові повідомлення.
weixin-empty-login = Відскануйте QR-код у терміналі мосту або завершіть вхід у журналі.
weixin-action-start = Запустити
weixin-action-stop = Зупинити
weixin-action-restart = Перезапустити
weixin-action-log = Журнал
weixin-action-new-session = Новий чат
weixin-action-new-session-tip = Очистити поточний контекст і старі фото WeChat для нового діалогу
weixin-action-open-live = Відкрити живий сеанс
weixin-toast-new-session = Розпочато новий діалог WeChat
weixin-toast-model-switched = Модель WeChat змінено на { $model }
weixin-toast-thinking-switched = Рівень мислення WeChat: { $level }
weixin-toast-started = Міст WeChat запущено
weixin-toast-stopped = Міст WeChat зупинено
weixin-toast-restarted = Міст WeChat перезапущено
weixin-toast-failed = Не вдалося виконати дію мосту WeChat: { $error }
weixin-locked-session = Ця вкладка мосту WeChat не може створити нову сесію, відгалузити, клонувати, перейменувати або відкрити термінал.
weixin-direct-connected = Прямий зв’язок WeChat
weixin-direct-placeholder = Напишіть повідомлення (спільний чат на ПК та в телефонному WeChat)…
weixin-sync-phone-on = Синхронізація у WeChat: Увімк.
weixin-sync-phone-off = Синхронізація у WeChat: Вимк.
weixin-sync-phone-tip = Перемкнути надсилання відповідей асистента з ПК до телефонного WeChat
weixin-badge-busy = WeChat зайнятий
weixin-live-sending = Надсилання до мосту WeChat…
weixin-live-preparing = Підготовка контексту…
weixin-live-thinking = Міркування…
weixin-live-streaming = Формування відповіді…
weixin-live-retrying = Повторний запит…
weixin-live-processing = Обробка…
weixin-live-tool = Запущено інструмент: { $tool }
weixin-live-image-sent = [Зображення надіслано]
weixin-toast-sent-failed = Помилка надсилання: { $error }
weixin-images-too-many = Забагато зображень (максимум { $max })
weixin-payload-too-large = Розмір повідомлення перевищує ліміт { $limit } МіБ
weixin-toast-not-ready = Прямий зв’язок WeChat недоступний; запустіть або оновіть pi-weixin-bridge
weixin-toast-aborted = Надіслано сигнал зупинки до мосту WeChat
weixin-mirror-readonly-hint = Запустіть службу мосту, щоб спілкуватися напряму з ПК та WeChat
settings-weixin-sync-phone = Надсилати відповіді з ПК у телефонний WeChat
settings-weixin-sync-phone-about = Якщо увімкнено, відповіді асистента з вкладки WeChat на ПК також надсилаються в телефонний WeChat без дублювання запитів; якщо вимкнено, вони залишаються локально у спільній сесії.
settings-weixin-bridge = Демон мосту WeChat
settings-weixin-bridge-mode = Життєвий цикл мосту
settings-weixin-bridge-mode-about = Виберіть, чи pi-weixin-bridge працює незалежно, чи запускається та зупиняється разом з iqpi.
settings-weixin-mode-independent = Незалежно
settings-weixin-mode-follow = Слідувати за iqpi

chat-export-markdown = Зберегти відповідь як Markdown
chat-retry-turn = Повторити
chat-process-thoughts = Міркування
chat-process-subagents = Субагентів: { $count }
chat-status-subagent = Субагент { $tool } працює
tool-copied = Скопійовано
tool-copy-command = Копіювати команду
tool-copy-output = Копіювати вивід
tool-copy-result = Копіювати результат
tool-diff-omitted = … ще рядків: { $count }
tool-tokens = { $tokens } токенів
dialog-status-pending = Чекає на вашу відповідь
dialog-status-answered = Відповіли
dialog-status-cancelled = Скасовано
dialog-status-closed = Закрито
callout-note = Примітка
callout-tip = Порада
callout-important = Важливо
callout-warning = Попередження
callout-caution = Обережно
md-details = Докладніше
md-copy-latex = Копіювати LaTeX
toast-latex-copied = LaTeX скопійовано
find-placeholder = Пошук у цьому чаті…
find-no-matches = Збігів немає
find-prev = Попередній збіг
find-next = Наступний збіг
find-close = Закрити пошук
chat-milestone-label = Проміжний підсумок
chat-milestone-expand = Показати повністю
chat-milestone-collapse = Згорнути
activity-tool-read = Читання файлів…
activity-tool-edit = Редагування файлів…
activity-tool-command = Виконання команди…
activity-tool-search = Пошук…
activity-tool-web = Звернення до мережі…
activity-tool-subagent = Запуск субагента…
activity-tool-mcp = Виклик зовнішнього сервісу…
activity-tool-generic = Виконання інструмента…
weixin-live-details-open = Докладніше
weixin-live-details-close = Сховати
weixin-live-raw-tool = Інструмент: { $tool }
