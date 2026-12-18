# iqpi in Russian. The source of every text is en.ftl next to this file;
# a text that is missing here is shown in English.
#
# Keep the ids and the { $names } as they are. Shortcuts are written the macOS
# way (⌘⇧R); on Linux and Windows the app shows them as Ctrl+Shift+R.

# The name of this language, in the language itself.
language-name = Русский

## The menu bar

menu-about = Об ассистенте
menu-check-for-updates = Проверить обновления Pi…
menu-settings = Настройки…
menu-services = Службы
menu-hide = Скрыть ассистента
menu-hide-others = Скрыть остальные
menu-show-all = Показать все
menu-quit = Закрыть ассистента
menu-file = Файл
menu-new-session = Новая сессия
menu-close-session = Закрыть сессию
menu-reload-sessions = Перезагрузить сессии проекта
menu-reload-all-sessions = Перезагрузить все сессии
menu-add-project = Добавить проект…
menu-search-sessions = Поиск по сессиям…
menu-edit = Правка
menu-undo = Отменить
menu-redo = Повторить
menu-cut = Вырезать
menu-copy = Скопировать
menu-copy-block = Скопировать весь блок
menu-paste = Вставить
menu-select-all = Выбрать все
menu-view = Вид
menu-left-panel = Левая панель
menu-right-panel = Правая панель
menu-files = Файлы
menu-changes = Изменения
menu-session-tree = Дерево сессии
menu-change-model = Сменить модель
menu-toggle-details = Развернуть или свернуть детали шагов
menu-enter-full-screen = Перейти в полноэкранный режим
menu-window = Окно
menu-minimize = Свернуть
menu-zoom = Изменить масштаб

## The title bar

titlebar-working = Работает
titlebar-ready = Готово
titlebar-stopped = Остановлено
titlebar-settings = Настройки
titlebar-search = Поиск
titlebar-session-tree = Дерево сессии
titlebar-collapse-step-details = Свернуть детали шагов
titlebar-expand-step-details = Развернуть детали шагов
titlebar-settings-and-more = Настройки и другое
titlebar-left-panel = Левая панель
titlebar-hide-left = Скрыть левую панель
titlebar-show-left = Показать левую панель
titlebar-logo-hint = { $action } · Щелчок правой кнопкой открывает меню ассистента
titlebar-right-panel = Правая панель
titlebar-downloading = Загрузка { $version }
titlebar-restart-to-update = Перезапустить и обновить
titlebar-downloaded = Загружена версия { $version }
titlebar-dismiss = Скрыть
titlebar-minimize = Свернуть
titlebar-restore = Восстановить
titlebar-maximize = Развернуть
titlebar-close = Закрыть

## The side panels

panel-projects = Проекты
panel-resize = Перетащите, чтобы изменить ширину. Двойной щелчок вернёт исходную.
panel-files = Файлы
panel-changes = Изменения

## Tabs and the sidebar

hub-empty-no-projects = Добавьте папку проекта, чтобы начать
hub-empty-no-session = Выберите сессию слева или начните новую
hub-add-project = Добавить проект
hub-new-session = Новая сессия
hub-close-question = Закрыть «{ $title }»?
hub-close-about = pi ещё работает в этой сессии. Если закрыть её, работа остановится. Сама сессия сохранится.
hub-remove-drafts-question = Убрать проект из списка?
hub-quit-question = Выйти из iqpi?
hub-unsent-warning = Неотправленный текст и вложения будут потеряны.
hub-close-changed = Состояние сессии изменилось. Закрытие отменено.
hub-close = Закрыть
hub-cancel = Отмена
hub-projects-not-saved = Не удалось сохранить список проектов: { $error }
hub-settings = Настройки
hub-close-settings = Закрыть настройки
hub-close-session = Закрыть сессию
hub-search-sessions = Поиск по сессиям
# The menu of a side panel.
hub-move-to-the-left = Переместить влево
hub-move-to-the-right = Переместить вправо
hub-hide-panel = Скрыть панель
hub-check-for-updates = Проверить обновления Pi
hub-about = Об ассистенте
hub-about-iqpi = Личный ассистент { $version } · На базе Pi CLI
hub-quit = Выйти
hub-reload-project = Перезагрузить сессии этого проекта
hub-remove-while-running = Идёт работа: сначала остановите её
hub-remove-project = Убрать из списка
hub-hide-hidden-sessions = Спрятать скрытые сессии
sidebar-switch = Перейти к диалогу
sidebar-switch-placeholder = Найти диалог, проект или группу
sidebar-search-body = Искать в сообщениях
sidebar-no-match = Диалог не найден. Попробуйте поискать в сообщениях.
sidebar-you = Вы
sidebar-extension = Расш.
sidebar-selected = Выбрано { $count }
sidebar-organize = Упорядочить выбранные сеансы
sidebar-cancel-selection = Снять выделение
sidebar-batch-changed = Выбор изменился. Сеансы не перемещены.
sidebar-pinned = Закреплённые
sidebar-working = В работе
sidebar-active = Недавние
sidebar-snoozed = Отложенные
sidebar-settled = Завершённые
sidebar-archived = Архив
sidebar-waiting = Нужен ответ
sidebar-terminal = В терминале
sidebar-unread = Не прочитано
sidebar-minutes = Через { $count } мин
sidebar-pin = Закрепить диалог
sidebar-unpin = Открепить
sidebar-mark-read = Отметить прочитанным
sidebar-mark-unread = Отметить непрочитанным
sidebar-group = Переместить в группу…
sidebar-group-name = Название новой группы
sidebar-create-group = Создать группу и переместить
sidebar-ungroup = Убрать из группы
sidebar-settle = Завершить
sidebar-reopen = Возобновить
sidebar-archive = В архив
sidebar-restore = Вернуть из архива
sidebar-later = Отложить…
sidebar-hour = Через час
sidebar-four-hours = Через 4 часа
sidebar-day = Завтра в это время
sidebar-week = Через неделю
sidebar-wake = Вернуть сейчас
sidebar-organized = Готово
sidebar-undo = Отменить
sidebar-back = Назад
sidebar-reveal = Показать в папке
sidebar-more = Ещё диалоги
sidebar-row-changed = Сеанс изменился. Выберите его снова.
sidebar-archive-empty = Pi ещё не сохранил этот сеанс.
sidebar-restore-first = Сначала восстановите сеанс из архива.
sidebar-archive-busy = Завершите задачу и проверьте черновики перед архивацией.
sidebar-attach-busy = Завершите текущее действие в диалоге перед добавлением файлов.
hub-no-sessions-yet = Сессий пока нет
hub-loading-sessions = Загрузка сессий…
# The "…" button on a session of the sidebar.
hub-more = Ещё
# The eye button on a session of the sidebar.
hub-show-hidden-toggle = Показать
hub-hide-toggle = Скрыть
hub-move-to-trash = Переместить в Корзину
hub-rename = Переименовать
hub-show-session = Показать сессию
hub-hide-session = Скрыть сессию
hub-delete-menu = Удалить…
hub-session-name = Название сессии
hub-pi-not-ready = pi ещё не готов, попробуйте через пару секунд.
# { $holder } is the name of another program, or the text of hub-another-app.
hub-rename-open-elsewhere = Эта сессия открыта в { $holder }. Переименуйте её там или сначала закройте.
hub-could-not-rename = Не удалось переименовать сессию: { $error }
hub-close-all-about = При закрытии работа остановится. Сами сессии сохранятся.
hub-delete-question = Удалить «{ $title }»?
hub-delete-about = Файл сессии переместится в Корзину, оттуда его можно восстановить.
hub-delete-confirm = Удалить
hub-delete-changed = Сеанс изменился или занят. Удаление отменено.
hub-delete-open-elsewhere = Эта сессия открыта в { $holder }. Сначала закройте её там.
hub-could-not-delete = Не удалось удалить сессию: { $error }
hub-hidden-sessions = { $count ->
    [one] { $count } скрытая сессия
    [few] { $count } скрытые сессии
   *[many] { $count } скрытых сессий
}

## Notices and questions of the window

hub-up-to-date = iqpi { $version }: это последняя версия.
hub-update-ready = Версия iqpi { $version } готова: нажмите «Перезапустить и обновить» в заголовке окна.
hub-update-failed = Не удалось обновить: { $error }
hub-updated = Приложение обновлено до iqpi { $version } (с { $previous }).
hub-restart-question = pi ещё работает. Всё равно перезапустить?
hub-restart-about = Работа остановится, сами сессии сохранятся.
hub-restart = Перезапустить
hub-reload = Перезагрузить
hub-reload-skipped = Пропущено занятых сессий при перезагрузке — { $count }.
hub-plugin-needs-session = Сначала откройте сессию: плагину некуда вставить текст.
# A iqpi:// link that points to a folder that is gone.
hub-link-no-project = Не удалось открыть { $url }: такой папки проекта нет.
# The button of the folder picker.
hub-add = Добавить
hub-picker-failed = Не удалось открыть выбор папки: { $error }
hub-project-still-running = В «{ $project }» ещё идёт работа. Остановите её, прежде чем убирать проект.
hub-add-a-project-first = Сначала добавьте проект.
hub-another-app = другом приложении
hub-open-elsewhere = Эта сессия открыта в { $holder }. Сначала закройте её там: pi не защищает файл сессии от записи из двух мест.
hub-pi-being-checked = pi ещё проверяется, попробуйте через пару секунд.
hub-pi-not-ready-steps = pi не готов: шаги показаны в основной области.
hub-reload-question = { $count ->
    [one] pi работает в { $count } сессии. Всё равно перезагрузить?
   *[other] pi работает в { $count } сессиях. Всё равно перезагрузить?
}
hub-reloaded = { $count ->
    [one] Перезагружена { $count } сессия.
    [few] Перезагружены { $count } сессии.
   *[many] Перезагружено { $count } сессий.
}

## When pi is missing, too old or too new

setup-checking-pi = Проверка pi…
# The chip at the bottom of the sidebar.
setup-chip-ready = pi { $version } (iqpi)
setup-chip-untested = pi { $version } (iqpi) · ещё не проверен
setup-chip-not-installed = pi не установлен
setup-chip-did-not-start = pi не запустился
setup-chip-update-needed = pi { $version } · нужно обновить
setup-chip-not-supported = pi { $version } · пока не поддерживается
setup-install-title = Установите pi, чтобы начать
setup-install-about = iqpi использует локальную установку Pi. В настройках можно выбрать модель и проверить папку конфигурации.
setup-missing = Pi не найден
setup-one-pi = iqpi и терминал будут использовать одни и те же модели, учётные записи и сеансы Pi.
setup-user-install = Установка для текущего пользователя добавит pi в его PATH.
setup-official = Официальный источник
setup-mirror = Зеркало в Китае
setup-download-source = Источник
setup-mirror-tip = Загрузка с npmmirror с той же проверкой целостности.
setup-one-click = Установить Pi { $version }
setup-offline-kit = Установить из архива
setup-kit-hint = Выберите pi-{ $version }-windows-x64-offline.zip
setup-download-step = Загрузка Node.js… { $percent }%
setup-check-step = Проверка архива…
setup-install-step = Установка Pi и зависимостей…
setup-verify-step = Проверка запуска Pi…
setup-system-tools = Нет системной утилиты загрузки или распаковки. Следуйте инструкции по установке Pi.
setup-install-io = Ошибка записи. Проверьте права доступа и свободное место на диске.
setup-unpack-failed = Ошибка распаковки. Проверьте место на диске и повторите попытку.
setup-kit-invalid = Версия архива не подходит или архив повреждён. Выберите исходный файл.
setup-download-failed = Загрузка не удалась. Смените источник или выберите архив.
setup-node-invalid = Установка остановлена из-за ошибки проверки Node.js.
setup-packages-failed = Ошибка установки зависимостей Pi. Проверьте место на диске или смените источник.
setup-verify-failed = Установка остановлена, так как Pi не запустился.
setup-install-conflict = Папка занята или недоступна. Проверьте наличие Pi ещё раз.
setup-path-failed = Pi установлен. Добавьте { $path } в PATH пользователя для запуска из терминала.
setup-update-title = Обновите pi
setup-update-about = Установлен pi { $version }. Приложению нужен pi { $needed } или новее.
setup-newer-title = pi { $major }.{ $minor } новее этого приложения
setup-newer-about = Эта версия iqpi поддерживает pi { $major }.x. Более новая версия приложения может поддерживать pi { $installed }.
setup-failed-title = Не удалось запустить pi
setup-failed-about = pi найден, но `pi --version` не ответил.
setup-copy = Скопировать
setup-check-again = Проверить снова
setup-checks-on-return = Проверка повторится и когда вы вернётесь в приложение
# Above a command to copy.
setup-installer = Установщик
setup-npm = Установка через npm (Node.js 22.19+)
setup-pi-documentation = Инструкция по установке
setup-unusual-place = pi установлен в необычном месте? Укажите путь к нему в PI_EXECUTABLE и откройте приложение заново.
setup-run-in-a-terminal = Выполните в терминале
setup-update-with-npm = Если команда недоступна, обновите Pi тем же способом, которым установили его.
setup-found = Найден { $program }
setup-check-for-updates = Проверить обновления
setup-check-pi-again = Проверить pi снова
setup-found-version = Найден pi { $version } в { $program }
setup-error = Ошибка
setup-needs-node = pi нужен Node.js 22.19 или новее в том же PATH.

## Chat

chat-message-placeholder = Сообщение для pi…
# The name of a pasted picture in the message field.
attachment-image = Изображение { $number }
attachment-image-label = Изображение
chat-link-checking = Проверка { $session }
chat-link-open = Открыть { $session }
chat-link-project-missing = проекта { $project } нет в боковой панели
chat-link-add-project = Эта сессия относится к { $folder }. Добавьте этот проект в боковую панель, чтобы открыть её здесь.
chat-link-current = Вы сейчас в этой сессии
chat-new-session = Новая сессия
chat-could-not-start = Не удалось запустить { $program }: { $error }
chat-pi-is-not-connected = pi не подключён
chat-unrecognized-line-from-pi = Непонятная строка от pi: { $line }
chat-run-stopped = Работа остановлена.
chat-retry = Повтор { $attempt }/{ $attempts }: { $error }
chat-retry-restored = Повторная попытка удалась. Соединение восстановлено.
chat-retry-stopped = Повтор остановлен
chat-retries-did-not-help = Повторы не помогли
chat-compaction-failed = Не удалось сжать контекст
chat-extension-error = Ошибка расширения { $extension }: { $error }
chat-unknown-error = неизвестная ошибка
chat-go-back-not-in-tree = Не удалось перейти: этого сообщения нет в дереве сессии pi.
# What /session prints. { $context } is one of the two lines after this one.
chat-info =
    Сессия: { $file }
    Сообщения: { $from_you } от вас, ответов: { $answers }, вызовов инструментов: { $tool_calls }.
    Токены: { $input } на вход, { $output } на выход, { $cache_read } из кэша.
    Стоимость: ${ $cost }.
    { $context }
chat-info-not-saved = ещё не сохранена
chat-info-context = Контекст: { $tokens } из { $window } ({ $percent }%).
chat-info-context-unknown = Контекст: станет известен после следующего ответа.
chat-process-open = Показать ход работы
chat-process-close = Скрыть ход работы
chat-process-done = Выполнено
chat-process-open-history = История процесса
chat-process-close-history = Скрыть историю
chat-process-tools = Вызовы инструментов · { $count }
chat-no-final = Нет итогового ответа
chat-message-copied = Скопировано
chat-edit-message = Изменить и отправить заново
chat-edit-wait = Дождитесь конца ответа, чтобы изменить сообщение
chat-edit-note = Правка · Исходный диалог сохранится
chat-edit-on-branch = Правка в новой ветке
chat-edit-send = Отправить заново
chat-edit-images = Оставить изображения · { $count }
chat-edit-command = Перед запуском команды отмените правку.
chat-edit-changed = Содержимое изменилось. Проверьте сообщение перед отправкой.
chat-copied-the-last-answer = Последний ответ скопирован.
chat-nothing-to-copy = Пока нет ответа, который можно скопировать.
chat-exported-to = Экспортировано в { $path }
chat-wait-to-clone = Дождитесь, пока pi освободится, и клонируйте.
chat-name-usage = Использование: /name <новое название сессии>
chat-wait-to-compact = Дождитесь, пока pi закончит, и сжимайте.
chat-wait-to-move = Дождитесь, пока pi освободится, и переходите по дереву.
chat-move-needs-extension = Для перехода по дереву нужно расширение pi от приложения, а записать его в папку данных приложения не удалось.
chat-fork-not-a-point = Не удалось сделать форк: pi не считает это сообщение точкой форка.
chat-fork-cancelled = Расширение отменило форк.
chat-search-models = Поиск моделей…
chat-unknown-status = статус неизвестен
chat-pi-exited = pi завершился ({ $status }).
chat-status-forking = Создаётся форк…
chat-status-moving = Переход по дереву сессии…
chat-status-compacting = Сжатие контекста…
chat-status-loading = Загрузка истории…
chat-status-sending = Отправка…
chat-status-waiting = Ожидание вашего ответа…
chat-status-running = Выполняется { $tool }…
chat-status-writing = Пишет…
chat-status-thinking = Думает…
chat-status-working = Работает…
chat-model = Модель
chat-restart-pi = Перезапустить pi
chat-steering-message = Корректирующее сообщение
chat-live-log = Лог в реальном времени
chat-full-log = Полный лог
chat-summary-branch = Сводка ветки, из которой вы ушли
chat-summary-compacted = Контекст сжат
chat-summary-stopped = Сжатие остановлено
chat-summary-failed = Не удалось сжать контекст: { $reason }
chat-summary-tokens = { $before } → { $after } токенов
chat-summary-from-tokens = было { $before } токенов
chat-notice-cache-warm = Кэш прогрет{ $note }{ $cost }
chat-notice-compaction-cost = Сжатие контекста · расход токенов · { $tokens }{ $cost }
chat-notice-branch-cost = Сводка ветки · расход токенов · { $tokens }{ $cost }
chat-notice-cache-miss = Промах кэша · повторно оплаченные токены · { $tokens }{ $cost }
chat-notice-cache-switch = Промах кэша после смены модели · повторно оплаченные токены · { $tokens }{ $cost }
chat-notice-cache-idle = Промах кэша после { $minutes } мин простоя · повторно оплаченные токены · { $tokens }{ $cost }
chat-notice-dropped = { $provider } · пропущенные фрагменты рассуждений · { $count }{ $reason }
chat-fork-from-this-message = Форк от этого сообщения
chat-fork-after-this-turn = Форк после этого хода
chat-go-back-to-message = Вернуться и изменить это сообщение
chat-go-back-to-this-answer = Вернуться к этому ответу
chat-loading-models = Загрузка моделей…
chat-refresh-from = Обновить модели Pi из { $path }
chat-refresh-models = Заново загрузить настройки моделей Pi
chat-models-queued = Модели обновятся, когда сеанс освободится
chat-models-protected = Чтобы сохранить текущий сеанс, обновите модели в новом сеансе
home-model-none = Pi подключён · Нет доступных моделей
home-model-active = { $model } · Доступно моделей: { $count }
home-model-count = Pi · Доступно моделей: { $count }
pi-model-directory = Папка настроек Pi: { $path }
home-pi-details = Уровней рассуждения: { $levels } · Локальных команд: { $commands } · { $path }
chat-model-list-failed = Не удалось загрузить модели
chat-retry-models = Повторить
chat-no-available-models = Нет доступных моделей. Настройте учётную запись для этого профиля Pi.
chat-no-models-match = Подходящих моделей нет
chat-thinking-level = Уровень рассуждения
pi-level-off = Выкл.
pi-level-minimal = Минимум
pi-level-low = Низкий
pi-level-medium = Средний
pi-level-high = Высокий
pi-level-xhigh = Очень высокий
pi-level-max = Максимум
pi-more-options = Расширенные настройки
wallpaper-more-options = Размер и смена обоев
wallpaper-library-options = Библиотека
pi-defaults-open = Модель и инструменты
settings-more-options = Ещё настройки
chat-change-model = Сменить модель
chat-add-files = Прикрепить файлы или изображения
chat-attach-failed = Не удалось прикрепить файлы. Выберите их ещё раз.
chat-images-text-only = Эта модель принимает только текст. Выберите модель с поддержкой изображений. Черновик сохранён.
chat-images-too-large = Общий размер изображений превышает 16 МиБ. Отправьте их частями.
chat-images-command = Эта команда не принимает изображения. Удалите их или отправьте обычное сообщение.
chat-steer-the-run = Скорректировать работу
chat-send = Отправить
chat-not-sent = Не удалось отправить сообщение. { $reason }
chat-no-receipt = Соединение потеряно. Доставку сообщения подтвердить не удалось.
chat-restore-draft = Вернуть черновик
chat-stop = Остановить
chat-compact-context = Сжать контекст
chat-loading-session-history = Загрузка истории сессии…
chat-ready = Готово
chat-choose-model-hint = Выберите модель или подключите провайдера в разделе «Модели и аккаунты»
chat-empty-hint = Enter отправляет  ·  Shift + Enter переносит строку
assistant-greeting = Чем помочь сегодня?
chat-short-placeholder = Сообщение…
chat-steer-placeholder = Уточнить…
dialog-select-placeholder = Введите номер варианта…
dialog-choose-above = Выберите «Да» или «Нет» выше
assistant-voice-title = Стиль ответа
assistant-voice-about = Для новых и перезагруженных чатов. Своя инструкция в параметрах запуска имеет приоритет.
assistant-voice-personal = Личный помощник
assistant-voice-original = Как в Pi
chat-provider-error = Ошибка провайдера
chat-response-interrupted = Ответ прерван.
chat-response-limit = Достигнут предел длины ответа. Напишите «продолжай», чтобы продолжить.
chat-status-preparing = Подготовка { $tool }…
chat-hide-output = Скрыть вывод
chat-show-output = Показать вывод
chat-hide-summary = Скрыть сводку
chat-show-summary = Показать сводку
chat-hide-thought = Скрыть размышление
chat-show-thought = Показать размышление
# Under the first lines of a tool's output.
chat-more-lines = { $count ->
    [one] … ещё { $count } строка
    [few] … ещё { $count } строки
   *[many] … ещё { $count } строк
}
# Above the last lines of a tool's output.
chat-earlier-lines = { $count ->
    [one] … { $count } строка выше
    [few] … { $count } строки выше
   *[many] … { $count } строк выше
}
# How fast an answer was written: "48 tok/s", "1.2k tokens in 25.7 s".
chat-speed-rate = { $rate } ток/с
chat-speed-detail = { $tokens } токенов за { $seconds } с
chat-copy-code = Скопировать код
# Inside "Retry 2/3: …" when pi gives no reason.
chat-provider-error-short = ошибка провайдера

## Chat: the command menu, the session tree and the context ring

chat-select = Выбрать
chat-complete = Дополнить
chat-run = Выполнить
chat-add-the-skill = Добавить скилл
chat-close = Закрыть
chat-loading-the-session-tree = Загрузка дерева сессии…
chat-tree-empty = Здесь пока пусто: сначала отправьте сообщение.
chat-your-message = Ваше сообщение
chat-answer = Ответ
chat-compaction-summary = Сводка сжатия
chat-branch-summary = Сводка ветки
chat-session-tree = Дерево сессии
# Under the title: "12 entries, 2 branch points".
chat-tree-summary = { $entries ->
    [one] { $entries } запись
    [few] { $entries } записи
   *[many] { $entries } записей
}, { $branches ->
    [0] без ветвлений
    [one] { $branches } точка ветвления
    [few] { $branches } точки ветвления
   *[many] { $branches } точек ветвления
}
chat-move = Перемещение
chat-branches = Ветки
chat-go-here = Перейти сюда
chat-go-here-summarize = Перейти сюда и сделать сводку покидаемой ветки
chat-fork-into-a-new-session = Форк в новую сессию
chat-context-compacted = Контекст сжат
chat-branch-summary-of = Сводка ветки: { $text }
# Who wrote an entry of the tree.
chat-tree-you = Вы
# A mark on the entry of the tree the session is at.
chat-tree-current = текущая
chat-context-used = Контекст занят на { $percent }%
chat-context-usage = Использование контекста
chat-context-used-of = Занято { $percent }% · { $tokens } / { $window } токенов
chat-context-known-later = Станет известно после следующего ответа · { $window } токенов
chat-unknown-for-this-model = Для этой модели неизвестно
chat-compacts-automatically-at = Автосжатие на { $percent }%
chat-automatic-compaction-is-off = Автосжатие выключено
chat-context-window = Контекстное окно
chat-last-turn = Последний ход
chat-cache-share = { $percent }% из кэша
chat-expires-in = Истекает через
# Instead of the time left, in "Expires in".
chat-cache-expired = истёк
chat-prompt-cache = Кэш промпта
chat-plan-limits = Лимиты тарифа
# { $time } is one of the "until" texts below: "3 hr 25 min".
chat-resets-in = до сброса: { $time }
# { $limit } is one of the "limit" texts below: "weekly limit".
chat-limit-used = { $percent }%, { $limit }
chat-last-answer = Последний ответ
chat-speed = Скорость
chat-written = Написано
chat-this-session = Эта сессия
chat-input-output = Вход / выход
chat-cache-read-write = Кэш: чтение / запись
chat-cost = Стоимость
chat-subscription = Подписка
chat-footer-context = Контекст { $percent }% ({ $tokens }/{ $window })
chat-footer-context-short = Конт { $percent }%
chat-footer-context-window = Контекст —/{ $window }
chat-footer-cache = Кэш { $percent }%
chat-footer-thinking = Мысль: { $level }
chat-footer-tools = Инстр. { $count }
chat-footer-tool-running = Инстр. { $count } · { $name }

## Chat: the commands after "/"

# Where a command of the menu comes from, shown next to it.
slash-source-app = приложение
slash-source-terminal = Терминал
slash-terminal-guide = Открыть в терминале Pi
slash-thinking = Посмотреть или сменить уровень рассуждения
slash-level = [уровень]
slash-resume = Найти и продолжить сеанс
cmd-scope = Модели для переключения
cmd-keys = Сочетания клавиш
cmd-assistant-menu = Меню ассистента
cmd-no-files = Уберите вложения. Опишите проблему текстом и выберите данные беседы на следующем шаге.
cmd-import = Импорт сеанса
cmd-import-path = [путь к файлу JSONL]
cmd-share = Поделиться сеансом
cmd-trust = Доверие к проекту
cmd-bug = Сообщить о проблеме в Pi
cmd-bug-hint = Что пошло не так? (необязательно)
cmd-review = Подтвердите действие
cmd-no-matches = Сочетаний не найдено
cmd-wait = Дождитесь завершения текущей задачи.
cmd-processing = Выполняется…
cmd-folder = Показать в папке
cmd-no-sdk = Нужны Node.js и локальные модули текущей версии Pi.
cmd-sdk-error = Pi не удалось завершить действие. Проверьте установку и сеть.
cmd-empty = В этом сеансе ещё нет сохранённых сообщений.
cmd-too-large = Сеанс больше 128 МиБ. Сначала экспортируйте более короткую ветку.
cmd-offline = Pi в автономном режиме. Сетевые действия отключены.
cmd-no-summary = Pi не может составить сводку с этой моделью. Выберите другое вложение.
cmd-bad-keys = Не удалось прочитать сочетания клавиш Pi.
keys-app = Приложение
keys-terminal = Терминал Pi
keys-search = Поиск по действиям и клавишам…
keys-newline = Новая строка
keys-model-list = Список моделей
keys-session-list = Список сеансов
keys-dialog-list = Меню выбора
keys-text-editor = Редактор
keys-fullscreen = Полноэкранный чат
keys-conversation = Чат
keys-fullscreen-toggle = Переключить полноэкранный режим
keys-open-tab = Перейти к сеансу 1–9
scope-add-shown = Выбрать найденные
scope-clear-shown = Снять выбор найденных
scope-list-missing = Выберите хотя бы одну доступную модель.
trust-force = Параметр запуска { $flag } имеет приоритет над сохранёнными решениями о доверии.
import-external = Другой проект откроется со своим профилем Pi и настройками доверия.
keys-unbound = Не назначено
keys-pi-tui-editor-cursorup = Переместить курсор вверх
keys-pi-tui-editor-cursordown = Переместить курсор вниз
keys-pi-tui-editor-historyprevious = Предыдущий запрос
keys-pi-tui-editor-historynext = Следующий запрос
keys-pi-tui-editor-cursorleft = Переместить курсор влево
keys-pi-tui-editor-cursorright = Переместить курсор вправо
keys-pi-tui-editor-cursorwordleft = На слово влево
keys-pi-tui-editor-cursorwordright = На слово вправо
keys-pi-tui-editor-cursorlinestart = В начало строки
keys-pi-tui-editor-cursorlineend = В конец строки
keys-pi-tui-editor-jumpforward = К следующему символу поиска
keys-pi-tui-editor-jumpbackward = К предыдущему символу поиска
keys-pi-tui-editor-pageup = На страницу вверх
keys-pi-tui-editor-pagedown = На страницу вниз
keys-pi-tui-editor-deletecharbackward = Удалить предыдущий символ
keys-pi-tui-editor-deletecharforward = Удалить следующий символ
keys-pi-tui-editor-deletewordbackward = Удалить предыдущее слово
keys-pi-tui-editor-deletewordforward = Удалить следующее слово
keys-pi-tui-editor-deletetolinestart = Удалить до начала строки
keys-pi-tui-editor-deletetolineend = Удалить до конца строки
keys-pi-tui-editor-yank = Вставить вырезанное
keys-pi-tui-editor-yankpop = Вставить ранее вырезанное
keys-pi-tui-editor-undo = Отменить
keys-pi-tui-input-newline = Новая строка
keys-pi-tui-input-submit = Отправить ввод
keys-pi-tui-input-tab = Табуляция или автодополнение
keys-pi-tui-input-copy = Копировать выделенное
keys-pi-tui-select-up = Выбрать предыдущий пункт
keys-pi-tui-select-down = Выбрать следующий пункт
keys-pi-tui-select-pageup = Предыдущая страница списка
keys-pi-tui-select-pagedown = Следующая страница списка
keys-pi-tui-select-confirm = Подтвердить выбор
keys-pi-tui-select-cancel = Отменить выбор
keys-pi-tui-altscreen-pageup = Прокрутить на страницу вверх
keys-pi-tui-altscreen-pagedown = Прокрутить на страницу вниз
keys-pi-tui-altscreen-halfpageup = Прокрутить на полстраницы вверх
keys-pi-tui-altscreen-halfpagedown = Прокрутить на полстраницы вниз
keys-pi-tui-altscreen-lineup = Прокрутить на строку вверх
keys-pi-tui-altscreen-linedown = Прокрутить на строку вниз
keys-pi-tui-altscreen-previousprompt = К предыдущему вопросу
keys-pi-tui-altscreen-nextprompt = К следующему вопросу
keys-pi-tui-altscreen-search = Поиск в беседе
keys-pi-tui-altscreen-searchnext = Следующее совпадение
keys-pi-tui-altscreen-searchprevious = Предыдущее совпадение
keys-pi-tui-altscreen-searchclose = Закрыть поиск
keys-pi-tui-altscreen-top = Прокрутить в начало
keys-pi-tui-altscreen-bottom = Прокрутить в конец
keys-pi-app-interrupt = Отменить или остановить задачу
keys-pi-app-clear = Очистить поле ввода
keys-pi-app-exit = Выйти, если поле пустое
keys-pi-app-suspend = Приостановить и убрать в фон
keys-pi-app-thinking-cycle = Сменить уровень рассуждения
keys-pi-app-thinking-save = Сохранить уровень рассуждения
keys-pi-app-model-cycleforward = Следующая модель
keys-pi-app-model-cyclebackward = Предыдущая модель
keys-pi-app-model-select = Открыть выбор модели
keys-pi-app-tools-expand = Развернуть или свернуть вывод инструментов
keys-pi-app-thinking-toggle = Показать или скрыть рассуждения
keys-pi-app-session-togglenamedfilter = Переключить фильтр именованных сеансов
keys-pi-app-editor-external = Открыть во внешнем редакторе
keys-pi-app-message-copy = Копировать выделение или последний ответ
keys-pi-app-message-followup = Поставить сообщение в очередь
keys-pi-app-message-dequeue = Вернуть сообщения из очереди в поле ввода
keys-pi-app-clipboard-pasteimage = Вставить изображение, текст или файлы в macOS
keys-pi-app-session-new = Новый сеанс
keys-pi-app-session-tree = Открыть дерево сеанса
keys-pi-app-session-fork = Создать ветку текущего сеанса
keys-pi-app-session-resume = Возобновить сеанс
keys-pi-app-tree-foldorup = Свернуть ветку или перейти выше
keys-pi-app-tree-unfoldordown = Развернуть ветку или перейти ниже
keys-pi-app-tree-editlabel = Изменить метку в дереве
keys-pi-app-tree-togglelabeltimestamp = Показать или скрыть время меток
keys-pi-app-session-togglepath = Показать или скрыть путь сеанса
keys-pi-app-session-togglesort = Изменить сортировку сеансов
keys-pi-app-session-rename = Переименовать сеанс
keys-pi-app-session-delete = Удалить сеанс
keys-pi-app-session-deletenoninvasive = Удалить сеанс при пустом поиске
keys-pi-app-models-save = Сохранить выбор моделей
keys-pi-app-models-enableall = Включить все модели
keys-pi-app-models-clearall = Снять выбор всех моделей
keys-pi-app-models-toggleprovider = Переключить все модели поставщика
keys-pi-app-models-reorderup = Переместить модель выше
keys-pi-app-models-reorderdown = Переместить модель ниже
keys-pi-app-tree-filter-default = Вернуть стандартный вид дерева
keys-pi-app-tree-filter-notools = Скрыть результаты инструментов в дереве
keys-pi-app-tree-filter-useronly = Показать в дереве только мои сообщения
keys-pi-app-tree-filter-labeledonly = Показать в дереве только записи с метками
keys-pi-app-tree-filter-all = Показать все записи дерева
keys-pi-app-tree-filter-cycleforward = Следующий фильтр дерева
keys-pi-app-tree-filter-cyclebackward = Предыдущий фильтр дерева
scope-count = Выбрано · { $count }
scope-help = Порядок переключения зависит от порядка выбора. Сеанс будет перезагружен.
scope-once = Только этот сеанс
scope-save = Сохранить по умолчанию
scope-clear = Снять выбор
scope-offline = Недоступные элементы · { $count }. Очистка или выбор всех заменит список.
scope-override = В параметрах запуска заданы модели. В других сеансах они сохранят приоритет.
scope-unavailable = Нет доступных моделей. Проверьте модели и учётные записи.
trust-project = Папка проекта
trust-default = Нет сохранённого решения. Действуют настройки Pi.
trust-allowed = Доверенный · { $path }
trust-denied = Нет доверия · { $path }
trust-about = Доверие позволит Pi загружать настройки, устанавливать пакеты и запускать расширения проекта.
trust-saved = Сохранено. Перезагрузите сеанс для применения.
trust-allow = Доверять проекту
trust-parent = Доверять родительской папке
trust-deny = Не доверять проекту
trust-inherit = Удалить решение для проекта
trust-applies = Область действия
trust-parent-note = Доверие разрешит расширения в родительской папке и подпапках без отдельных решений. Этот проект унаследует решение.
trust-deny-note = После перезагрузки Pi пропустит ресурсы проекта, требующие доверия.
trust-reset-note = Будет действовать решение родительской папки или политика Pi. Она может разрешить расширения.
trust-invalid = Не удалось установить область доверия. Проверьте папку и решения.
import-choose = Выбрать файл JSONL
import-destination = Папка сохранения
import-file = Файл сеанса
import-help = Сеанс откроется в новой вкладке. Проверьте источник файла и папку проекта.
import-info = Сообщений · { $count } · ID сеанса { $id }
import-invalid = Неподдерживаемый формат сеанса Pi JSONL или неполные записи.
import-missing = Сеанс откроется в текущем проекте. Недоступная исходная папка · { $path }
import-name-conflict = Слишком много одинаковых имён. Переименуйте файл перед импортом.
import-open = Импортировать и открыть
import-read-error = Не удалось прочитать сеанс. Проверьте путь и права доступа.
import-size = Выберите локальный файл JSONL до 128 МиБ.
share-session = Текущий сеанс
share-select = Выберите сервис
share-radius = Текущая ветка будет загружена в Radius и доступна вашей организации.
share-gist = Весь сеанс со всеми ветками попадёт в секретный GitHub Gist. Он доступен всем, у кого есть ссылка.
share-private = В переписке есть ваши сообщения, ответы и результаты инструментов. Возможны содержимое файлов и личные данные.
share-review = Проверить перед отправкой
share-now = Загрузить и поделиться
share-result = Ссылка создана
share-failed = Не удалось поделиться. Проверьте аккаунт и сеть.
share-login-github = Для GitHub Gist нужен вход в GitHub CLI.
share-login-radius = Войдите в Radius в разделе моделей и аккаунтов.
bug-description = Описание
bug-long = Сократите описание и повторите попытку.
bug-none = Без переписки
bug-none-note = Без текста сообщений, результатов инструментов и полных ошибок. Ваше описание сохранится без изменений.
bug-privacy = В отчёт входят версия Pi, система, модель, отдельные настройки и статистика ошибок текущей ветки.
bug-receiver = Разработчики Pi · radius.pi.dev · приватно
bug-result = Отчёт отправлен. Номер указан ниже.
bug-save-now = Сохранить ZIP
bug-saved = Отчёт сохранён локально без отправки разработчикам
bug-send-now = Отправить отчёт
bug-session = Приложить текущую ветку
bug-summary = Приложить сводку модели
bug-summary-note = Для сводки переписка отправляется поставщику модели. Возможна плата даже при сохранении ZIP.
bug-target = Получатель отчёта
bug-upload = Отправить в Pi…
bug-zip = Сохранить локально…
slash-reload = Перезагрузить сеансы Pi и ресурсы проекта
slash-clear-queue = Очистить очередь
slash-next-model = Следующая модель
slash-next-thinking = Следующий уровень рассуждения
slash-bash = Выполнить команду в проекте после подтверждения
slash-command = <команда>
slash-quit = Закрыть сеанс
terminal-only = Для /{ $name } нужен терминал Pi
terminal-guide = Введите /{ $name } в терминале этого сеанса. Выйдите из Pi, чтобы вернуться.
terminal-in-use = Сеанс открыт в терминале Pi. Выйдите из Pi для возврата
pi-reconnecting = Восстанавливаем связь с Pi…
pi-stop-failed = Не удалось подтвердить остановку Pi. Проверьте процесс перед перезагрузкой сеанса.
terminal-mcp = Проверьте состояние MCP или управляйте серверами в терминале Pi
terminal-mcp-status = Показать подключения
terminal-unavailable = Нужен сохранённый свободный сеанс без выбора сеанса и режима вывода в параметрах.
terminal-open-failed = Сбой терминала Pi. Проверьте установку и папку проекта.
thinking-unavailable = Эта модель не поддерживает { $level }. Выберите уровень из списка.
chat-export-confirm = Сохранить сеанс в HTML с заменой существующего файла
chat-bash-wait = Введите полную команду в свободном сеансе
chat-bash-context = Выполнить и передать результат модели?
chat-bash-local = Выполнить без добавления результата в контекст модели?
chat-command-confirm = Выполнить
chat-command-changed = Сеанс изменился. Действие отменено
chat-bash-private = bash · Вне контекста
chat-bash-running = Выполнение команды
chat-wait-retry = Ожидание повтора
chat-unknown-ui = Для взаимодействия { $name } нужен терминал Pi.
chat-follow-up = Следующий запрос
chat-follow-placeholder = Отправить после текущей задачи…
chat-queue-now = Дополнить
chat-queue-next = В очередь
chat-queue-tip = Смените режим или добавьте в очередь сочетанием клавиш
queue-count = Дополнения { $steer } · В очереди { $follow }
queue-empty = Очередь пуста
queue-removed = Удалено из очереди · { $count }
queue-unsent = Удалено из очереди
slash-source-extension = расширение
slash-source-prompt = промпт
slash-source-skill = скилл
# What a command takes after its name: square brackets when it also runs
# without it.
slash-arguments-instructions = [инструкции]
slash-arguments-provider = [провайдер]
slash-arguments-name = <название>
slash-compact = Сжать историю и освободить контекст
slash-tree = Открыть дерево сессии и перейти в другую точку
slash-fork = Форк от вашего сообщения (откроется дерево)
slash-clone = Скопировать эту сессию в новую
slash-model = Сменить модель
slash-login = Войти в аккаунт провайдера моделей
slash-logout = Выйти из аккаунта провайдера моделей
slash-new = Начать новую сессию
slash-name = Переименовать эту сессию
slash-session = Показать сведения о сессии, расход и стоимость
slash-copy = Скопировать последний ответ
slash-export = Экспортировать сессию в HTML

## Chat: a question from pi or a plugin

# In the message field while a question waits for typed text.
dialog-answer-placeholder = Введите ответ. Enter отправит его, Esc отменит.
dialog-yes = Да
dialog-no = Нет
dialog-answer-below = Ответьте в поле сообщения ниже
dialog-empty-answer = (пустой ответ)
dialog-cancelled = Отменено
dialog-closed = Ответ больше не ожидается
# What the keys under a question do: "↑↓ choose", "Enter answer", "Esc cancel".
dialog-key-choose = выбрать
dialog-key-answer = ответить
dialog-key-send = отправить
dialog-key-cancel = отмена
dialog-or-type = или введите ниже номер либо свой ответ
dialog-pi-is-asking = pi спрашивает
dialog-pi-asked = pi спросил

## Chat: the full output of a command

log-output = Вывод
log-arguments = Аргументы
log-extension = Состояние расширений
log-extension-limit = Слишком много записей или неверные ключи. Часть записей скрыта.
log-details = Подробности
log-exit = Код выхода { $code }
log-cancelled = Отменено
log-done = Готово
log-failed = Ошибка
log-untrusted-path = Автоматически открываются только локальные временные журналы Pi.
log-skipped-bytes = Показан конец вывода. Пропущено байт в начале — { $count }.
log-lines = { $count ->
    [one] { $count } строка
    [few] { $count } строки
   *[many] { $count } строк
}
log-loading = Загрузка полного лога…
log-file-gone = Полного лога больше нет ({ $error }); это то, что передал pi.
log-showing-the-end = Показаны последние 16 МБ; ещё { $megabytes } МБ есть в файле лога.
log-live = В реальном времени: самый свежий вывод (pi передаёт до 2000 строк или 50 КБ). Полный лог откроется здесь, когда команда завершится.
log-cut-and-gone = pi обрезал этот вывод, а файла с полным логом больше нет.
log-no-output-yet = Вывода пока нет…
log-no-output = Вывода нет.
log-copy-the-log = Скопировать лог
log-open-in-editor = Открыть в редакторе
log-close = Закрыть

## Chat: links to other sessions in a tool call

# A short reason next to a link that cannot be opened, then the long one for
# its tooltip.
link-file-not-found = файл не найден
link-file-not-found-long = { $file } не существует.
link-unreadable = не читается
link-unreadable-long = Не удалось прочитать { $file }: { $error }.
link-not-a-session = не сессия pi
link-not-a-session-long = { $file } не является файлом сессии pi.

## Plugins

plugin-show = Показать
plugin-hide = Скрыть
plugin-cancel = Отмена
# What the keys under a plugin's question do: "Enter submit", "Esc cancel".
plugin-key-submit = отправить
plugin-key-next = далее
plugin-key-cancel = отмена
plugin-key-move = перемещение
plugin-key-toggle = переключить
plugin-key-pick = выбрать
# Under a field for a secret such as an API key.
plugin-secret-note = Попадёт в плагин, а не в модель и не в чат
plugin-next = Далее
plugin-back = Назад
# On a view a plugin draws in a tool call, such as a game.
plugin-playing-elsewhere = Запущено в более новом сообщении
plugin-release-keyboard = Esc, чтобы вернуть клавиатуру
plugin-click-to-play = Нажмите, чтобы запустить
plugin-starting = Запуск { $title }…
plugin-type-your-answer = Введите ответ
plugin-other = Другое
plugin-already-loaded = Плагин { $id } уже загружен; копия в { $folder } пропущена.
plugin-not-loaded = Плагины не загружены: { $errors }
plugin-input = Ввод
plugin-secret-placeholder = Вставьте или введите значение
plugin-submit = Отправить
plugin-unavailable = Плагин «{ $name }» недоступен: { $error }
plugin-no-messages = Плагин «{ $name }» не принимает сообщения: { $error }
plugin-could-not-start = Не удалось запустить плагин «{ $name }»: { $error }
plugin-stopped = Плагин «{ $name }» остановился с ошибкой. { $details }

## Search in sessions

search-placeholder = Поиск по сессиям…
search-match-case = Учитывать регистр
search-match-whole-words = Слова целиком
search-use-regular-expression = Регулярное выражение
search-invalid-regular-expression = Неверное регулярное выражение: { $error }
search-about = Ищет по тому, что написали вы и что ответил pi, в сессиях всех проектов из боковой панели. По выводу инструментов поиск не идёт.
search-no-matches = Совпадений нет
# { $matches } and { $sessions } are numbers that pick the form; { $shown } is
# { $matches } written for reading: "1,204".
search-found = { $matches ->
    [one] { $shown } совпадение
    [few] { $shown } совпадения
   *[many] { $shown } совпадений
} в { $sessions ->
    [one] { $sessions } сессии
   *[other] { $sessions } сессиях
}
# { $found } is the text above.
search-found-truncated = { $found }. Поиск остановлен на { $limit }: уточните запрос, чтобы увидеть остальное
search-matches = { $matches ->
    [one] { $shown } совпадение
    [few] { $shown } совпадения
   *[many] { $shown } совпадений
}
search-searching = Идёт поиск
search-more-lines = В этой сессии совпадают и другие строки; откройте её, чтобы их увидеть.
# The title of the search.
search-title = Поиск по сессиям
search-close-search = Закрыть поиск
search-regex-too-big = регулярное выражение слишком большое
search-untitled-session = Сессия без названия

## The Changes panel

changes-modified = Изменён
changes-added = Добавлен
changes-deleted = Удалён
changes-renamed = Переименован
changes-untracked = Не отслеживается
changes-renamed-from = Переименован из { $path }
# Above the list: "3 files  +12 −4".
changes-files = { $count ->
    [one] { $count } файл
    [few] { $count } файла
   *[many] { $count } файлов
}
changes-more-lines = { $count ->
    [one] ещё { $count } строка не показана
    [few] ещё { $count } строки не показаны
   *[many] ещё { $count } строк не показано
}
changes-binary-file = Двоичный файл
changes-no-text-changes = Изменений в тексте нет
changes-no-session = Откройте сессию, чтобы увидеть изменения в её проекте.
changes-reading-git-diff = Чтение git diff…
changes-not-a-repository = Этот проект не является репозиторием git.
changes-git-diff-failed = git diff завершился с ошибкой: { $error }
changes-none = Изменений относительно HEAD нет.
changes-title = Рабочее дерево относительно HEAD
changes-refresh = Обновить
changes-could-not-run-git = не удалось запустить git: { $error }
changes-git-exited-with = git завершился: { $status }

## The Files panel

files-reveal-in-finder = Показать в Finder
files-show-in-file-manager = Показать в файловом менеджере
files-no-session = Откройте сессию, чтобы увидеть файлы её проекта.
files-could-not-read = Не удалось прочитать папку: { $error }
files-empty = Эта папка пуста.
files-refresh = Обновить
files-open-in-editor = Открыть в редакторе
files-add-to-message = Добавить в сообщение
files-copy-relative-path = Скопировать относительный путь

## Settings

settings-no-such-theme = В папке тем нет темы «{ $name }»; используется системное оформление.
settings-could-not-save = не удалось сохранить: { $error }
settings-not-an-object = в файле должен быть один объект JSON
settings-theme-file-empty = в "themes" нет тем
settings-theme-needs-background = нужен цвет "background" (или "style": {"{"}"editor.background"{"}"})
# A value typed into a setting of a plugin. { $setting } is its title.
settings-does-not-fit = «{ $text }» не подходит для настройки «{ $setting }».
settings-theme-not-loaded = Тема не загружена: { $error }
settings-width-standard = Обычная
settings-width-wide = Широкая
settings-width-full = На всё окно
settings-new-theme = Новая тема
settings-could-not-create-a-theme = Не удалось создать тему: { $error }
settings-open-the-themes-folder = Открыть папку тем
# The buttons around a text size.
settings-smaller = Меньше
settings-larger = Больше
settings-title = Настройки
settings-about = Хранятся в { $file }. Главный источник это файл: правьте его вручную или поручите агенту, приложение применит изменения при сохранении.
settings-open-settings-json = Открыть settings.json
settings-file-unreadable = Не удалось прочитать settings.json, действуют прежние настройки: { $error }
settings-model-providers = Провайдеры моделей
settings-language = Язык
settings-language-about = Язык интерфейса. «Системный» следует языкам вашего устройства. То, что пишут pi и модель, не переводится.
# The first choice of the language: follow the system.
settings-language-system = Системный
settings-your-languages = Свои языки
settings-your-languages-about = Файлы Fluent в { $folder }. Файл с именем нового языка, например de.ftl, добавляет язык; файл с именем языка из списка выше меняет его тексты. Правки применяются при сохранении.
settings-new-language = Новый язык
settings-could-not-create-a-language = Не удалось создать файл языка: { $error }
settings-open-the-languages-folder = Открыть папку языков
settings-appearance = Оформление
settings-theme-palette = Палитра темы
settings-theme-palette-about = Встроенные цвета интерфейса и кода.
settings-theme-mode = Режим темы
settings-mode-system = Системный
settings-mode-light = Светлый
settings-mode-dark = Тёмный
settings-theme-mode-about = «Системный» следует светлому или тёмному оформлению устройства.
settings-your-themes = Свои темы
settings-your-themes-about = Файлы JSON в { $folder }. Достаточно шести цветов; темы Zed тоже подходят. Правки применяются при сохранении.
settings-chat-width = Ширина чата
settings-chat-width-about = Сообщения и поле ввода не шире { $width } px. Другую ширину можно задать в settings.json.
settings-chat-width-full-about = Сообщения и поле ввода занимают всю ширину окна.
settings-fonts = Шрифты
settings-interface-font = Шрифт интерфейса
settings-interface-font-about = Шрифт всего интерфейса. ".SystemUIFont" означает системный шрифт.
settings-message-size = Размер сообщений
settings-message-size-about = Размер текста ваших сообщений и ответов агента.
settings-code-font = Шрифт кода
settings-code-font-about = Шрифт блоков кода, вывода инструментов и кода в строке.
settings-code-size = Размер кода
settings-code-size-about = Размер текста в блоках кода и выводе инструментов.

## Settings: logging pi in to a model provider

login-filter-placeholder = Найти провайдера…
login-pi-is-not-ready-yet = pi ещё не готов.
login-your-answer = Ваш ответ
login-could-not-start-pi = Не удалось запустить pi: { $error }
login-done = Теперь pi может использовать { $provider }.
login-done-reloaded = Теперь pi может использовать { $provider }. Открытые сессии перезагружены.
login-done-reload-later = Теперь pi может использовать { $provider }. Перезагрузите сессии (⌘⇧R), когда работа закончится, чтобы и они его использовали.
login-could-not-answer-pi = Не удалось ответить pi: { $error }
login-logged-out = Вы вышли из { $provider }. Открытые сессии продолжат его использовать до перезагрузки (⌘⇧R).
login-about = Войдите в аккаунт провайдера или укажите API-ключ, как через /login в терминале pi. Вход выполняет сам pi и хранит данные в { $file }; приложение их не читает.
login-asking-pi-about-providers = Запрашиваем у pi список провайдеров
login-could-not-list-providers = Не удалось получить список провайдеров: { $error }
# How a provider that is ready got its credentials.
login-how-account = аккаунт
login-how-api-key = API-ключ
login-how-stored = сохранённые данные
login-how-environment = переменные окружения или models.json
login-no-provider-yet = В pi ещё не настроен ни один провайдер.
login-ready = Подключено
# Before the row of provider buttons.
login-log-in-to = Добавить учётную запись
login-more-providers = Показать ещё { $count }
login-fewer-providers = Свернуть
login-confirm-logout = Выйти из { $provider }?
login-no-provider-matches = Такого провайдера нет. pi показывает те, в которые умеет входить.
login-logging-in-to = Вход в { $provider }
login-logged-in-to = Вход в { $provider } выполнен
login-cancelled = Вход в { $provider } отменён
login-did-not-finish = Вход в { $provider } не завершён
login-open-in-the-browser = Открыть в браузере
login-log-out = Выйти
login-send = Отправить
login-use-an-api-key-instead = Использовать API-ключ
login-cancel = Отмена
login-close = Закрыть
login-could-not-run-pi = не удалось запустить pi: { $error }
login-no-provider-list = pi не вернул список провайдеров
login-refresh = Обновить
login-no-stored-account = Вход не сохранён. Проверьте переменные окружения или models.json.
login-models-unavailable = Статус некоторых моделей недоступен. Обновите список или войдите.
login-logout-failed = pi auth logout завершился с ошибкой

## pi's version, and updates of pi and its extensions

piup-not-tested-chip = pi { $version } · ещё не проверен
piup-not-tested-tooltip = Приложение проверено с pi до { $major }.{ $minor }.x. Должно работать; проверьте обновления приложения.
piup-works = Можно обновить Pi без изменения расширений
piup-not-tested = Версия новее проверенного диапазона до { $major }.{ $minor }.x
piup-too-new = Приложение поддерживает pi { $major }.x. Сначала обновите iqpi или дождитесь версии с поддержкой pi { $latest }.
piup-title = Обновление Pi
piup-fallback = pi.dev недоступен. Версия проверена по официальному пакету Pi в npm.
piup-show-new = Новые параметры отображения ({ $count })
piup-from-schema = Из локальной версии Pi { $version }. Применится после перезагрузки.
pi-cfg-conflict = Изменился формат { $field }. Исходное значение сохранено. Проверьте файл настроек.
piup-local-only = Отслеживаем локальную версию
piup-local-check = Проверить локальную версию
piup-done-pending = { $label } обновлён. Занятые сессии переключатся после завершения работы. Несохранённые останутся на старой версии.
chat-unknown-command = /{ $name } не загружена. Попробуйте /reload или /terminal. Чтобы отправить как текст, добавьте слова в начале.
piup-local-change = Версия { $name } изменилась с { $from } на { $to }
piup-ahead = Локальная версия новее стабильной { $version }
piup-offline-mode = Pi работает автономно. Проверки приостановлены
piup-details = О версии
piup-fold = Скрыть подробности
piup-manual = Ручная проверка
piup-frequency = Проверка при запуске и каждые 6 часов. Установку запускаете вы
piup-now = Только что проверено
piup-minutes = Проверено { $minutes } мин назад
piup-retry-later = Проверим версию позже. Установка требует подтверждения.
piup-remind-on = Уведомления включены
piup-remind-off = Уведомления выключены
piup-environment = В этой конфигурации Pi отключены сетевые проверки
piup-pending = Сеансов на прежней версии · { $count }
piup-pending-help = Занятые сеансы переключатся после завершения. Несохранённые останутся на прежней версии.
piup-compat-check = Изменился интерфейс Pi
piup-new-count = Обнаружено новых элементов · { $count }
piup-runtime = Сеанс · Pi { $version } · динамических команд { $count }
piup-runtime-unknown = Сеанс · Pi { $version } · Команды недоступны
piup-local-docs = Локальная версия · RPC { $rpc } · методы интерфейса { $ui } · команды терминала { $terminal } · настройки { $fields }
piup-no-docs = Нет полной справки. Показано только состояние сеанса.
piup-new = Добавлено в локальной версии · { $names }
piup-missing = Нет в локальной справке · { $names }
piup-sync-help = Перезагрузка обновляет модели, навыки и команды. Для новых интерфейсов нужна поддержка приложения.
piup-models = Каталог моделей
piup-model-refresh = Обновить каталог
piup-model-refreshing = Обновление каталога
piup-changelog = Список изменений
piup-terminal = Открыть терминал Pi
piup-current = Установлена последняя версия Pi
piup-manual-hint = Обновится только Pi. Расширения останутся без изменений.
piup-no-curl = Для проверки обновлений Pi нужен curl
piup-network-error = Нет связи с Pi. Проверьте сеть и повторите попытку.
piup-offline = Pi в автономном режиме. Проверка через сеть недоступна.
piup-invalid-response = Некорректные сведения о версии Pi. Обновление пропущено.
piup-release-changed = Установка или версия Pi изменилась. Повторите проверку.
piup-verify-failed = Ожидалась версия { $expected }, обнаружена { $actual }. Проверьте путь к Pi.
piup-verify-unreadable = Не удалось проверить версию Pi. Проверьте установку и повторите попытку.
piup-command-failed = Ошибка или тайм-аут обновления Pi. Проверьте сеть и права на установку.
pi-cfg-invalid-number = Недопустимое число для { $field }. Восстановлено прежнее значение.
piup-update-pi = Обновить Pi
piup-updating-pi-to = Обновление pi до { $latest }
piup-check-for-app-updates = Проверить обновления приложения
piup-updating-package = Обновление { $package }
piup-update = Обновить
piup-extension-updates = Обновления расширений
# After an update. { $label } is one of the "Updating …" texts above.
piup-done = Обновление завершено · { $label }
piup-done-reloaded = Обновление завершено · { $label }. Неактивные сессии перезагружены.
# Some sessions were reloaded; these were not, because pi is working in them.
piup-done-reload = Обновление завершено · { $label }. Перезагрузите занятые сессии после завершения работы.
piup-failed = { $label }: ошибка: { $error }
# In the title bar, when extensions have updates.
piup-extensions = { $count ->
    [one] { $count } расширение
    [few] { $count } расширения
   *[many] { $count } расширений
}
piup-update-all = Обновить все ({ $count })
piup-updating-extensions = { $count ->
    [one] Обновление { $count } расширения
   *[other] Обновление { $count } расширений
}

## Running pi

pi-not-found = pi не найден. Установите pi или укажите путь к нему в PI_EXECUTABLE.
pi-version-unreadable = Не удалось узнать версию { $program }: { $details }
pi-too-old = Установленный pi { $version } ({ $program }) слишком старый: приложению нужен pi { $needed } или новее. Обновите pi и откройте приложение заново.
pi-too-new = Установленный pi { $version } ({ $program }) это новая мажорная версия: приложение поддерживает pi { $major }.x. Проверьте обновления приложения.
# A setup names a pi that is not there.
pi-no-such-file = такого файла нет
pi-could-not-run-pi = не удалось запустить pi: { $error }
pi-update-failed = pi update завершился с ошибкой
pi-unexpected-output = неожиданный вывод `{ $output }`
pi-exited-with = завершился: { $status }
pi-timed-out = время вышло, а остановить не удалось: { $error }
pi-no-answer = нет ответа за { $seconds } с
pi-exited-before-rename = pi завершился, не переименовав сессию
pi-rename-failed = не удалось переименовать
pi-process-stopped = процесс остановлен
pi-process-no-input = процесс не принимает ввод

## Updating the app

update-not-in-dev-build = обновления работают в установленном приложении, а не в сборке для разработки
update-download-gone = загруженного обновления больше нет; оно будет загружено снова
update-could-not-restart = не удалось перезапуститься для обновления: { $error }
update-app-not-found = не удалось найти приложение для перезапуска: { $error }
update-could-not-relaunch = не удалось перезапуститься: { $error }; откройте приложение снова
update-unexpected-answer = неожиданный ответ GitHub: { $error }
update-could-not-run-curl = не удалось запустить curl: { $error }
update-github-did-not-answer = GitHub не ответил: { $error }
update-no-home = нет домашней папки
update-no-app-inside = в загруженном архиве нет приложения
update-wrong-app = загружено не iqpi { $version } ({ $identifier } { $found })
update-cannot-write-move = не удалось записать рядом с приложением в { $folder } ({ $error }); перенесите приложение в папку, куда можно писать
update-app-does-not-run = загруженное приложение не запускается: { $error }
update-wrong-version = загружено не iqpi { $version } ({ $found })
update-cannot-write = не удалось записать рядом с приложением в { $folder } ({ $error })
update-could-not-replace = не удалось заменить приложение: { $error }
update-could-not-install = не удалось установить обновление: { $error }
update-app-has-no-name = у приложения нет имени
update-missing-key = в загруженном приложении нет { $key }

## Deleting a session file

trash-failed = не удалось переместить файл в Корзину
trash-failed-recycle-bin = не удалось переместить файл в Корзину
trash-no-tool = нет программы для работы с корзиной (установите gio, kioclient или trash-cli)

## Dates and durations

# { $month } is a number from 1 to 12.
month-short = { $month ->
    [1] янв
    [2] фев
    [3] мар
    [4] апр
    [5] мая
    [6] июн
    [7] июл
    [8] авг
    [9] сен
    [10] окт
    [11] ноя
   *[12] дек
}
# When a message was sent: "12 Nov 14:05", "12 Nov 2025 14:05" and, in the
# tooltip, "12 Nov 2025, 14:05:09".
time-this-year = { $day } { month-short } { $time }
time-other-year = { $day } { month-short } { $year } { $time }
time-full = { $day } { month-short } { $year }, { $time }
# How long ago a session was used, next to it in the sidebar: "now", "5m",
# "2h", "3d". Keep it short.
age-now = сейчас
age-minutes = { $count }м
age-hours = { $count }ч
age-days = { $count }д
# How long a tool ran: "850 ms", "4.2 s", "3 m 05 s".
duration-ms = { $ms } мс
duration-s = { $seconds } с
duration-m-s = { $minutes } мин { $seconds } с
# The time left until a limit resets or the prompt cache expires.
until-under-a-minute = меньше минуты
until-minutes = { $minutes } мин
until-hours = { $hours } ч { $minutes } мин
until-days = { $days } д { $hours } ч
# The limits of a subscription plan.
limit-weekly = недельный лимит
limit-daily = дневной лимит
limit-hours = лимит на { $hours } ч
limit-minutes = лимит на { $minutes } мин

## pi setups: a pi of its own for a project

setups-not-a-list = "pi_setups" должен быть списком сетапов.
setups-no-name = У сетапа { $number } в "pi_setups" нет "name", он пропущен.
setups-duplicate = Есть два сетапа с именем «{ $name }»; второй пропущен.
setups-project-twice = { $project } указан в сетапах «{ $first }» и «{ $second }»; он работает на «{ $first }».
# pi is working in these projects, so their sessions were not restarted.
setups-reload-to-apply = Сетап pi изменился для: { $projects }. Перезагрузите сессии проекта (⌘⇧R), когда pi закончит, чтобы они его использовали.
# The section of Settings.
setups-title = Профили запуска
setups-about = Сетап задаёт, как pi работает для его проектов: какой pi и какая папка агента со своими аккаунтами, настройками и расширениями. Проект, которого нет ни в одном сетапе, работает на pi по умолчанию. Переменные и аргументы для pi задаются в settings.json.
# The pi found on the system, with its own agent folder.
setups-default = По умолчанию
# The menu of a project in the sidebar.
setups-menu-title = На чём работает проект
setups-manage = Настроить сетапы…
setups-new = Новый сетап
# The name a new setup gets.
setups-new-name = Сетап { $number }
setups-remove = Удалить сетап
setups-field-name = Название
setups-field-agent-dir = Папка агента
setups-field-pi = pi
# Shown in the empty pi field of a setup.
setups-field-pi-placeholder = pi, найденный в системе
setups-projects = { $count ->
    [one] { $count } проект
    [few] { $count } проекта
   *[many] { $count } проектов
}
# A setup also sets environment variables and arguments in settings.json.
setups-extras = Переменных: { $variables }, аргументов: { $arguments }
# Above the list of model providers: whose accounts they are.
setups-providers-of = Аккаунты сетапа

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
wallpaper-glass-transparency = Прозрачность стекла
wallpaper-glass-transparency-about = Сдвиньте вправо, чтобы лучше видеть обои. Даже при максимуме текст останется контрастным.
wallpaper-glass-blur = Сила размытия
wallpaper-glass-blur-about = При 0% обои остаются чёткими. Сдвиньте вправо, чтобы размыть детали под стеклом.
wallpaper-glass-reset = Сбросить стекло
wallpaper-glass-reset-about = Вернуть прозрачность и размытие к 50%, сохранив уровень затемнения фона.
wallpaper-dim = Затемнение по умолчанию
wallpaper-dim-about = Для обоев без своей настройки, от 0% (оригинал) до 95% (темнее всего)
wallpaper-dim-image = Свой уровень
wallpaper-dim-current = Сохраните затемнение для «{ $name }» или выключите, чтобы использовать общее значение
wallpaper-dim-uniform = Для всех
wallpaper-dim-uniform-about = Применить общее значение ко всем обоям до отключения этой опции
wallpaper-dim-locked = Отключите «Для всех», чтобы настроить эти обои
wallpaper-dim-using-default = Общее { $percent }%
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
wallpaper-unreadable = Не удалось прочитать «{ $name }». Выберите другое изображение.
wallpaper-pixel-limit = Слишком высокое разрешение. Выберите изображение поменьше.
wallpaper-invalid-source = Выберите доступную папку или файл PNG, JPEG или WebP до 16 МБ
wallpaper-too-many-images = Можно добавить до { $max } изображений
wallpaper-preview = Затемнение { $percent }%
wallpaper-scanning = Загрузка изображений…

# Collapsible settings sections
settings-sec-wallpaper = Обои
settings-sec-pi-engine = Движок Pi
settings-sec-pi-plugins = Расширения Pi
settings-sec-models = Модели и аккаунты
settings-sec-appearance = Оформление
settings-sec-language = Язык и прочее

# Pi engine settings & plugin manager
pi-scope-terminal = Terminal Pi
pi-cfg-no-path = Could not locate the Pi configuration folder.
pi-cfg-locked = Настройки Pi сейчас заняты. Повторите попытку чуть позже.
pi-cfg-open-json = Open JSON
pi-cfg-sync-to-terminal = Sync to Terminal Pi
pi-cfg-sync-profile = Синхронизировать с { $name }
pi-cfg-synced = Synced Pi preferences to { $target }.
pi-cfg-reload-sessions = Reload sessions
pi-cfg-target-path = { $path } · Перезагрузите сессии для применения изменений

pi-sub-model = Model & Thinking
pi-sub-tools = Tools & Interaction
pi-sub-sessions = Sessions & Compaction
pi-sub-terminal = Terminal & Display
pi-sub-network = Network & Retries
pi-sub-shell = Shell & Updates
pi-sub-extras = Другие параметры
pi-extra-auto = Авто
pi-extra-default = По умолчанию
pi-extra-notice = Стоимость прогрева кеша
pi-extra-tree = Фильтр дерева терминала
pi-extra-tree-tools = Без инструментов
pi-extra-tree-user = Мои сообщения
pi-extra-tree-label = С метками
pi-extra-shrink = Удалять пустые строки при сокращении
pi-extra-links = Ссылки терминала
pi-extra-color = Полноцветный терминал
pi-extra-protocol = Протокол изображений терминала
pi-extra-indent = Отступ кода в пробелах
pi-extra-models = Модели для переключения через запятую
pi-extra-budget = Бюджет размышления · { $level } (токены)
pi-extra-theme = Тема терминала
pi-extra-images = Ширина картинки в ячейках
pi-extra-scroll = Строк за прокрутку (1–100)
pi-extra-timeout = Таймаут провайдера (мс)
pi-extra-retries = Число повторов провайдера
pi-extra-delay = Максимальная задержка повтора (мс)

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
pi-pkg-config = Выбрать ресурсы пакетов
pi-pkg-configuring = Выберите ресурсы в терминале Pi. После выхода список обновится.
pi-pkg-configured = Настройки перечитаны. Перезагрузите сеансы для применения выбора ресурсов.
pi-pkg-none-installed = No external Pi packages installed in this scope yet.
pi-pkg-filtered-note = Uses custom resource filters in settings.json
pi-pkg-uninstall = Uninstall
pi-pkg-install = Install
pi-pkg-pick-local = Local folder
pi-pkg-install-placeholder = npm:pi-web-access, git:github.com/user/repo, or local path
pi-pkg-empty-source = Enter a package name, git URL, or local path first.
pi-pkg-invalid-source = Недопустимый источник пакета. Проверьте имя, репозиторий или путь.
pi-pkg-command-failed = Не удалось завершить операцию с пакетом. Проверьте источник, сеть и права на папку.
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

hub-update-available = Доступна версия iqpi { $version }. Обновите в Настройках.
hub-restart-drafts-question = Перезапустить для обновления iqpi?
update-check-app = Проверить обновления оболочки
update-checking = Проверка обновлений iqpi…
update-download-now = Обновить iqpi
update-available = Версия iqpi { $version } доступна на GitHub Releases.
update-portable-hint = Обновление портативной версии заменяет iqpi.exe и сохраняет папку data.
update-checksum-missing = В SHA256SUMS.txt отсутствует запись для { $asset }
update-checksum-mismatch = Несовпадение контрольной суммы SHA-256 для { $asset }
update-source-repo = Источник обновлений: GitHub · { $repo }
update-mirror-title = Зеркало обновлений оболочки
update-mirror-about = Необязательный HTTPS-префикс для загрузок с GitHub (например, https://ghfast.top). Контрольные суммы по-прежнему проверяются напрямую.
update-mirror-clear = Очистить
update-mirror-https-only = Адрес зеркала должен начинаться с https://
tray-show = Показать iqpi
tray-hide = Свернуть в трей
tray-quit = Выйти из iqpi
settings-tray-group = Системный трей
settings-tray-icon = Значок в трее
settings-tray-icon-about = Показывать значок iqpi в области уведомлений Windows.
settings-close-to-tray = Сворачивать в трей при закрытии
settings-close-to-tray-about = Скрывать окно в трей вместо выхода при нажатии кнопки закрытия.
settings-performance-group = Память и производительность
settings-idle-hibernate = Сон неактивных сессий
settings-idle-hibernate-about = Освобождать фоновые процессы Pi при простое; при возврате соединение восстановится автоматически.
settings-hibernate-off = Выкл
settings-hibernate-minutes = { $minutes } мин
chat-export-formats = Экспорт поддерживает .html/.htm и .jsonl (или введите /export jsonl для выбора файла).
chat-exported = Ветка сессии экспортирована в { $path }
cmd-changelog = Список изменений Pi
changelog-unavailable = Файл списка изменений для текущей установки Pi не найден.
changelog-open-file = Открыть файл
pi-res-scope-global = Глобально
pi-res-scope-project = Переопределения проекта
pi-res-search-placeholder = Фильтр расширений, навыков, шаблонов, тем…
pi-res-loading = Загрузка ресурсов пакетов…
pi-res-empty = Подходящие ресурсы не найдены.
pi-res-ext = Расш.
pi-res-skill = Навык
pi-res-prompt = Шаблон
pi-res-theme = Тема
settings-sec-mcp = Серверы MCP
slash-mcp = Управление серверами MCP
mcp-about = Настройка глобальных и проектных серверов MCP, режимов доступа и входа OAuth без терминала.
mcp-refresh = Проверить
mcp-add = Добавить сервер
mcp-empty = Серверы MCP пока не настроены.
mcp-scope-global = Глобально
mcp-scope-project = Проект
mcp-scope-override = Переопределение
mcp-status-connected = Подключено ({ $count } инстр.)
mcp-status-auth = Нужен вход
mcp-status-unprobed = Не проверено
mcp-login = Войти
mcp-logout = Выйти
mcp-remove = Удалить сервер
mcp-exposure = Доступность:
mcp-name = Имя
mcp-command = Команда
mcp-args = Аргументы
mcp-bearer-env = Переменная Bearer
mcp-desc = Описание
mcp-desc-placeholder = Необязательное краткое описание для модели
mcp-save = Сохранить
mcp-saved = Сервер MCP { $name } сохранён
mcp-updated = Сервер MCP { $name } обновлён
mcp-removed = Сервер MCP { $name } удалён
mcp-logged-in = Выполнен вход на сервер MCP { $name }
mcp-logged-out = Выполнен выход с сервера MCP { $name }
mcp-auth-failed = Ошибка команды аутентификации MCP.
mcp-invalid-name = Имя должно содержать 1–64 символа: буквы, цифры, '-' или '_'.
mcp-invalid-transport = Укажите команду или URL http:// / https://.

login-auth-reason = Подробности статуса: { $reason }
models-invalid-id = ID провайдера: 1–128 символов без пробелов, не начиная с '-'.
models-invalid-url = Базовый URL должен начинаться с http:// или https:// без пробелов.
models-invalid-api = Выберите протокол API.
models-invalid-number = Контекст и макс. токенов должны быть положительными числами.
models-name-placeholder = Отображаемое имя (необязательно)
models-saved = Пользовательский провайдер { $id } сохранён
models-removed = Пользовательский провайдер { $id } удалён
models-custom-title = Свои провайдеры и эндпоинты (models.json)
models-custom-about = Настройка OpenAI-compatible, Anthropic, Gemini, vLLM или Ollama в models.json.
models-open-file = Открыть models.json
models-add-provider = Добавить провайдера
models-field-id = ID провайдера
models-field-name = Отображаемое имя
models-field-api = Протокол API
models-field-base-url = Базовый URL
models-field-api-key = Ключ API или $ENV_VAR
models-field-models = ID моделей (через запятую)
models-field-context = Окно контекста
models-field-max-tokens = Макс. токенов
models-flag-reasoning = Рассуждение
models-flag-image = Поддержка изображений
models-flag-auth-header = Заголовок Bearer authHeader
models-custom-empty = В models.json пока нет своих провайдеров.
slash-llama = Управление локальными моделями llama.cpp
llama-invalid-url = URL роутера должен начинаться с http:// или https:// без пробелов.
llama-connect-error = Не удалось подключиться к роутеру llama.cpp по адресу { $url }.
llama-invalid-repo = Введите идентификатор GGUF вида owner/repo[:quant] без пробелов.
llama-loaded = Загружена модель { $id }
llama-unloaded = Выгружена модель { $id }
llama-download-started = Запущена загрузка { $repo }
llama-title = Локальные модели (llama.cpp Router)
llama-about = Загрузка, выгрузка и скачивание GGUF-моделей на локальном роутере llama.cpp (/llama).
llama-open = Открыть роутер
llama-collapse = Скрыть
llama-loading = Опрос роутера llama.cpp…
llama-empty = На этом роутере пока нет GGUF-моделей.
llama-load = Загрузить
llama-unload = Выгрузить
llama-download = Скачать
llama-gated = Доступ ограничен
setups-field-tools = Разрешённые инструменты (--tools)
setups-field-exclude-tools = Исключённые инструменты (--exclude-tools)
setups-field-append-prompt = Доп. системный промпт (--append-system-prompt)
setups-append-prompt-placeholder = Необязательные инструкции для системного промпта
pi-res-context-title = Подключённые файлы контекста (AGENTS.md / CLAUDE.md)
pi-res-context-global = Глобально
pi-res-context-project = Проект
assistant-voice-custom = Свой промпт
assistant-prompt-placeholder = Введите доп. системный промпт для новых и перезагруженных чатов…
assistant-prompt-save = Сохранить
assistant-prompt-reload = Применить и перезагрузить чаты
assistant-prompt-open-agents = Глобальный AGENTS.md
assistant-prompt-per-setup = Настройки запусков
close-tray-prompt-title = Закрыть окно или свернуть в трей?
close-tray-prompt-about = Выберите, оставить iqpi в системном трее Windows или полностью завершить работу. Позже это можно изменить в настройках.
close-tray-hide = Свернуть в трей
close-tray-always-hide = Всегда сворачивать в трей
close-tray-quit = Закрыть полностью
settings-close-behavior = Действие кнопки закрытия
settings-close-behavior-about = Спрашивать, скрывать в трей Windows или завершать приложение при закрытии окна.
settings-close-ask = Спрашивать всегда
settings-close-tray = В трей
settings-close-quit = Закрывать
settings-wake-hotkey = Горячая клавиша вызова окна
settings-wake-hotkey-about = Глобальное сочетание Windows для показа или скрытия окна из любого приложения (напр. F3, Ctrl+X, Alt+Space).
settings-hotkey-record = Записать
settings-hotkey-recording = Нажмите клавиши… (Esc отмена)
settings-hotkey-clear = Сбросить
settings-hotkey-active = Активная горячая клавиша: { $key }
settings-hotkey-conflict = Не удалось зарегистрировать { $key }; возможно, сочетание занято другой программой.
settings-hotkey-need-modifier = Для обычных клавиш добавьте Ctrl, Alt или Win (F1–F24 работают отдельно).
settings-hotkey-invalid = Неподдерживаемый формат. Попробуйте, например, F3, Ctrl+X или Alt+Space.

media-loading = Загрузка изображения…
media-load-failed = Не удалось загрузить изображение: { $error }
media-retry = Повторить
media-open-browser = Открыть в браузере
media-copy-image = Копировать картинку
media-save-image = Сохранить как…
media-reveal-file = Показать в папке
media-fit = По размеру
media-zoom-in = Увеличить
media-zoom-out = Уменьшить
media-prev = Предыдущая
media-next = Следующая

menu-open-link = Открыть ссылку
menu-copy-link = Копировать адрес ссылки
menu-reveal-in-folder = Показать в папке

toast-copied = Скопировано в буфер обмена
toast-link-copied = Ссылка скопирована
toast-image-copied = Изображение скопировано
toast-image-saved = Изображение сохранено
toast-image-copy-failed = Ошибка копирования изображения: { $error }
toast-image-save-failed = Ошибка сохранения изображения: { $error }
toast-link-not-found = Не найден путь: { $target }
code-lines = { $count } строк
code-preview = Предпросмотр
code-wrap = Перенос строк
code-scroll = Прокрутка
code-collapse = Свернуть
code-expand = Развернуть
code-expand-more = Показать все { $count } строк
code-save = Сохранить как
table-copy-md = Копировать Markdown
table-copy-tsv = Копировать TSV
chat-regenerate = Сгенерировать заново
chat-jump-bottom = К последнему сообщению
mention-scanning = Сканирование файлов проекта…
mention-empty = Подходящих файлов не найдено
mention-insert = Вставить путь к файлу
snippets-title = Шаблоны промптов
snippets-add = Новый шаблон
snippets-empty = Пока нет сохранённых шаблонов
snippets-name-placeholder = Название шаблона…
snippets-body-placeholder = Текст промпта для вставки…
snippets-save = Сохранить
snippets-delete = Удалить шаблон
toast-preview-opened = Предпросмотр открыт в браузере
toast-file-saved = Сохранено в файл
toast-file-save-failed = Ошибка сохранения файла: { $error }
toast-snippet-saved = Шаблон сохранён
toast-snippet-deleted = Шаблон удалён
tray-new-chat = Новый чат
tray-settings = Настройки
notify-done-title = Задача выполнена
notify-done-body = В чате { $title } готов ответ.
notify-failed-title = Ошибка выполнения
notify-failed-body = Работа { $title } завершилась с ошибкой.
notify-waiting-title = Требуется подтверждение
notify-waiting-body = { $title } ожидает вашего ответа или подтверждения.
settings-bg-notify = Фоновые уведомления
settings-bg-notify-about = Показывать уведомления Windows и мигать иконкой на панели задач при завершении или запросе подтверждения.
settings-autostart = Запускать вместе с Windows
settings-autostart-about = Автоматически запускать iqpi свёрнутым в трей после входа в систему.
settings-autostart-portable-only = Доступно только для переносимой сборки
toast-autostart-enabled = Автозапуск Windows включён
toast-autostart-disabled = Автозапуск Windows отключён
toast-autostart-failed = Не удалось изменить автозапуск: { $error }
settings-wechat-auto-connect = Поддерживать связь WeChat с iqpi
settings-wechat-auto-connect-about = Очищать зависшие блокировки при запуске, запрещать спящий режим для моста, переподключаться после сбоя и корректно отключаться при выходе.
hub-wechat-reconnecting = Сессия моста WeChat неожиданно завершилась; переподключение…
hub-wechat-taking-over = Переключение подключения WeChat со старой вкладки на текущую сессию…
weixin-mirror-title = Зеркало WeChat
weixin-badge-online = WeChat онлайн
weixin-badge-login = Вход в WeChat
weixin-badge-starting = WeChat запускается
weixin-badge-stopped = WeChat остановлен
weixin-status-running = Демон моста запущен
weixin-status-running-pid = Демон моста запущен (PID { $pid })
weixin-status-waiting-login = Ожидание входа в WeChat
weixin-status-starting = Демон моста запускается
weixin-status-stopped = Демон моста остановлен
weixin-mirror-subtitle = Живое зеркало pi-weixin-bridge только для чтения
weixin-mirror-synced-at = Синхронизировано { $time }
weixin-mirror-truncated = Показаны последние 64 MiB сессии; более старые сообщения скрыты.
weixin-empty-running = Ожидание новых сообщений WeChat…
weixin-empty-stopped = Демон моста остановлен. Запустите его, чтобы синхронизировать новые сообщения.
weixin-empty-login = Отсканируйте QR-код в терминале моста или завершите вход в журнале.
weixin-action-start = Запустить
weixin-action-stop = Остановить
weixin-action-restart = Перезапустить
weixin-action-log = Журнал
weixin-action-new-session = Новый чат
weixin-action-new-session-tip = Очистить текущий контекст и старые фото WeChat для нового диалога
weixin-action-open-live = Открыть живую сессию
weixin-toast-new-session = Начат новый диалог WeChat
weixin-toast-model-switched = Модель WeChat переключена на { $model }
weixin-toast-thinking-switched = Уровень мышления WeChat: { $level }
weixin-toast-started = Мост WeChat запущен
weixin-toast-stopped = Мост WeChat остановлен
weixin-toast-restarted = Мост WeChat перезапущен
weixin-toast-failed = Не удалось выполнить действие моста WeChat: { $error }
weixin-locked-session = Эта вкладка моста WeChat не может создать новую сессию, ответвить, клонировать, переименовать или открыть терминал.
weixin-direct-connected = Прямая связь WeChat
weixin-direct-placeholder = Напишите сообщение (общий чат на ПК и в телефонном WeChat)…
weixin-sync-phone-on = Синхронизация в WeChat: Вкл
weixin-sync-phone-off = Синхронизация в WeChat: Выкл
weixin-sync-phone-tip = Переключить отправку ответов ассистента с ПК в телефонный WeChat
weixin-badge-busy = WeChat занят
weixin-live-sending = Отправка в мост WeChat…
weixin-live-preparing = Подготовка контекста…
weixin-live-thinking = Размышление…
weixin-live-streaming = Формирование ответа…
weixin-live-retrying = Повторная попытка…
weixin-live-processing = Обработка…
weixin-live-tool = Запущен инструмент: { $tool }
weixin-live-image-sent = [Изображение отправлено]
weixin-toast-sent-failed = Ошибка отправки: { $error }
weixin-images-too-many = Слишком много изображений (максимум { $max })
weixin-payload-too-large = Размер сообщения превышает лимит { $limit } МиБ
weixin-toast-not-ready = Прямая связь WeChat недоступна; запустите или обновите pi-weixin-bridge
weixin-toast-aborted = Сигнал остановки отправлен в мост WeChat
weixin-mirror-readonly-hint = Запустите службу моста, чтобы общаться напрямую с ПК и WeChat
settings-weixin-sync-phone = Отправлять ответы с ПК в телефонный WeChat
settings-weixin-sync-phone-about = Если включено, ответы ассистента из вкладки WeChat на ПК также отправляются в телефонный WeChat без дублирования запросов; если выключено, они остаются локально в общей сессии.
settings-weixin-bridge = Демон моста WeChat
settings-weixin-bridge-mode = Жизненный цикл моста
settings-weixin-bridge-mode-about = Выберите, работает ли pi-weixin-bridge независимо или запускается и останавливается вместе с iqpi.
settings-weixin-mode-independent = Независимо
settings-weixin-mode-follow = Следовать за iqpi

chat-export-markdown = Сохранить ответ как Markdown
chat-retry-turn = Повторить
chat-process-thoughts = Размышления
chat-process-subagents = Субагентов: { $count }
chat-status-subagent = Субагент { $tool } работает
tool-copied = Скопировано
tool-copy-command = Копировать команду
tool-copy-output = Копировать вывод
tool-copy-result = Копировать результат
tool-diff-omitted = … ещё строк: { $count }
tool-tokens = { $tokens } токенов
dialog-status-pending = Ждёт вашего ответа
dialog-status-answered = Отвечено
dialog-status-cancelled = Отменено
dialog-status-closed = Закрыто
callout-note = Заметка
callout-tip = Совет
callout-important = Важно
callout-warning = Предупреждение
callout-caution = Осторожно
md-details = Подробности
md-copy-latex = Копировать LaTeX
toast-latex-copied = LaTeX скопирован
find-placeholder = Поиск в этом чате…
find-no-matches = Совпадений нет
find-prev = Предыдущее совпадение
find-next = Следующее совпадение
find-close = Закрыть поиск
chat-milestone-label = Промежуточный итог
chat-milestone-expand = Показать полностью
chat-milestone-collapse = Свернуть
activity-tool-read = Чтение файлов…
activity-tool-edit = Редактирование файлов…
activity-tool-command = Выполнение команды…
activity-tool-search = Поиск…
activity-tool-web = Запрос к сети…
activity-tool-subagent = Запуск субагента…
activity-tool-mcp = Вызов внешнего сервиса…
activity-tool-generic = Выполнение инструмента…
weixin-live-details-open = Подробнее
weixin-live-details-close = Скрыть
weixin-live-raw-tool = Инструмент: { $tool }
