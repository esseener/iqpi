# iqpi in Polish. The source of every text is en.ftl next to this file;
# a text that is missing here is shown in English.
#
# Keep the ids and the { $names } as they are. Shortcuts are written the macOS
# way (⌘⇧R); on Linux and Windows the app shows them as Ctrl+Shift+R.

# The name of this language, in the language itself.
language-name = Polski

## The menu bar

menu-about = O asystencie
menu-check-for-updates = Sprawdź aktualizacje Pi…
menu-settings = Ustawienia…
menu-services = Usługi
menu-hide = Ukryj asystenta
menu-hide-others = Ukryj pozostałe
menu-show-all = Pokaż wszystkie
menu-quit = Zamknij asystenta
menu-file = Plik
menu-new-session = Nowa sesja
menu-close-session = Zamknij sesję
menu-reload-sessions = Przeładuj sesje projektu
menu-reload-all-sessions = Przeładuj wszystkie sesje
menu-add-project = Dodaj projekt…
menu-search-sessions = Szukaj w sesjach…
menu-edit = Edycja
menu-undo = Cofnij
menu-redo = Ponów
menu-cut = Wytnij
menu-copy = Kopiuj
menu-copy-block = Kopiuj cały blok
menu-paste = Wklej
menu-select-all = Zaznacz wszystko
menu-view = Widok
menu-left-panel = Lewy panel
menu-right-panel = Prawy panel
menu-files = Pliki
menu-changes = Zmiany
menu-session-tree = Drzewo sesji
menu-change-model = Zmień model
menu-toggle-details = Rozwiń lub zwiń szczegóły kroków
menu-enter-full-screen = Włącz pełny ekran
menu-window = Okno
menu-minimize = Zminimalizuj
menu-zoom = Powiększ

## The title bar

titlebar-working = Pracuje
titlebar-ready = Gotowe
titlebar-stopped = Zatrzymano
titlebar-settings = Ustawienia
titlebar-search = Szukaj
titlebar-session-tree = Drzewo sesji
titlebar-collapse-step-details = Zwiń szczegóły kroków
titlebar-expand-step-details = Rozwiń szczegóły kroków
titlebar-settings-and-more = Ustawienia i więcej
titlebar-left-panel = Lewy panel
titlebar-hide-left = Ukryj lewy panel
titlebar-show-left = Pokaż lewy panel
titlebar-logo-hint = { $action } · Prawy przycisk myszy otwiera menu asystenta
titlebar-right-panel = Prawy panel
titlebar-downloading = Pobieranie { $version }
titlebar-restart-to-update = Uruchom ponownie i uaktualnij
titlebar-downloaded = Pobrano wersję { $version }
titlebar-dismiss = Ukryj
titlebar-minimize = Zminimalizuj
titlebar-restore = Przywróć
titlebar-maximize = Zmaksymalizuj
titlebar-close = Zamknij

## The side panels

panel-projects = Projekty
panel-resize = Przeciągnij, aby zmienić szerokość. Kliknij dwukrotnie, aby ją przywrócić.
panel-files = Pliki
panel-changes = Zmiany

## Tabs and the sidebar

hub-empty-no-projects = Dodaj folder projektu, aby zacząć
hub-empty-no-session = Wybierz sesję po lewej albo zacznij nową
hub-add-project = Dodaj projekt
hub-new-session = Nowa sesja
hub-close-question = Zamknąć „{ $title }”?
hub-close-about = pi nadal pracuje w tej sesji. Zamknięcie zatrzyma pracę. Sama sesja zostanie zachowana.
hub-remove-drafts-question = Usunąć ten projekt z listy?
hub-quit-question = Zamknąć iqpi?
hub-unsent-warning = Niewysłany tekst i załączniki zostaną utracone.
hub-close-changed = Stan sesji się zmienił. Anulowano zamykanie.
hub-close = Zamknij
hub-cancel = Anuluj
hub-projects-not-saved = Nie udało się zapisać listy projektów: { $error }
hub-settings = Ustawienia
hub-close-settings = Zamknij ustawienia
hub-close-session = Zamknij sesję
hub-search-sessions = Szukaj w sesjach
# The menu of a side panel.
hub-move-to-the-left = Przenieś na lewo
hub-move-to-the-right = Przenieś na prawo
hub-hide-panel = Ukryj panel
hub-check-for-updates = Sprawdź aktualizacje Pi
hub-about = O asystencie
hub-about-iqpi = Osobisty asystent { $version } · Oparty na Pi CLI
hub-quit = Zakończ
hub-reload-project = Przeładuj sesje tego projektu
hub-remove-while-running = Trwa praca: najpierw ją zatrzymaj
hub-remove-project = Usuń z listy
hub-hide-hidden-sessions = Schowaj ukryte sesje
sidebar-switch = Przełącz sesję
sidebar-switch-placeholder = Znajdź sesję, projekt lub grupę
sidebar-search-body = Szukaj w wiadomościach
sidebar-no-match = Nie znaleziono sesji. Przeszukaj wiadomości.
sidebar-you = Ty
sidebar-extension = Dodatek
sidebar-selected = Wybrano { $count }
sidebar-organize = Uporządkuj wybrane sesje
sidebar-cancel-selection = Wyczyść zaznaczenie
sidebar-batch-changed = Wybór się zmienił. Nie przeniesiono żadnej sesji.
sidebar-pinned = Przypięte
sidebar-working = W toku
sidebar-active = Ostatnie
sidebar-snoozed = Odłożone
sidebar-settled = Zakończone
sidebar-archived = Archiwum
sidebar-waiting = Czeka na odpowiedź
sidebar-terminal = W terminalu
sidebar-unread = Nieprzeczytane
sidebar-minutes = Za { $count } min
sidebar-pin = Przypnij sesję
sidebar-unpin = Odepnij
sidebar-mark-read = Oznacz jako przeczytane
sidebar-mark-unread = Oznacz jako nieprzeczytane
sidebar-group = Przenieś do grupy…
sidebar-group-name = Nazwa nowej grupy
sidebar-create-group = Utwórz grupę i przenieś
sidebar-ungroup = Usuń z grupy
sidebar-settle = Zakończ
sidebar-reopen = Otwórz ponownie
sidebar-archive = Archiwizuj sesję
sidebar-restore = Przywróć z archiwum
sidebar-later = Odłóż…
sidebar-hour = Za godzinę
sidebar-four-hours = Za 4 godziny
sidebar-day = Jutro o tej porze
sidebar-week = Za tydzień
sidebar-wake = Wznów teraz
sidebar-organized = Zmieniono
sidebar-undo = Cofnij
sidebar-back = Wróć
sidebar-reveal = Pokaż w folderze
sidebar-more = Wczytaj starsze sesje
sidebar-row-changed = Sesja się zmieniła. Wybierz ją ponownie.
sidebar-archive-empty = Pi nie zapisało jeszcze tej sesji.
sidebar-restore-first = Najpierw przywróć sesję z archiwum.
sidebar-archive-busy = Przed archiwizacją zakończ zadanie i sprawdź niewysłane szkice.
sidebar-attach-busy = Przed dodaniem plików zakończ bieżącą czynność w tej sesji.
hub-no-sessions-yet = Nie ma jeszcze sesji
hub-loading-sessions = Wczytywanie sesji…
# The "…" button on a session of the sidebar.
hub-more = Więcej
# The eye button on a session of the sidebar.
hub-show-hidden-toggle = Pokaż
hub-hide-toggle = Ukryj
hub-move-to-trash = Przenieś do Kosza
hub-rename = Zmień nazwę
hub-show-session = Pokaż sesję
hub-hide-session = Ukryj sesję
hub-delete-menu = Usuń…
hub-session-name = Nazwa sesji
hub-pi-not-ready = pi nie jest jeszcze gotowy, spróbuj za chwilę.
# { $holder } is the name of another program, or the text of hub-another-app.
hub-rename-open-elsewhere = Ta sesja jest otwarta w: { $holder }. Zmień jej nazwę tam albo najpierw ją zamknij.
hub-could-not-rename = Nie udało się zmienić nazwy sesji: { $error }
hub-close-all-about = Zamknięcie zatrzyma pracę. Same sesje zostaną zachowane.
hub-delete-question = Usunąć „{ $title }”?
hub-delete-about = Plik sesji trafi do Kosza, więc da się go stamtąd przywrócić.
hub-delete-confirm = Usuń
hub-delete-changed = Sesja uległa zmianie lub jest zajęta. Nic nie usunięto.
hub-delete-open-elsewhere = Ta sesja jest otwarta w: { $holder }. Najpierw zamknij ją tam.
hub-could-not-delete = Nie udało się usunąć sesji: { $error }
hub-hidden-sessions = { $count ->
    [one] { $count } ukryta sesja
    [few] { $count } ukryte sesje
   *[many] { $count } ukrytych sesji
}

## Notices and questions of the window

hub-up-to-date = iqpi { $version } to najnowsza wersja.
hub-update-ready = iqpi { $version } czeka: kliknij „Uruchom ponownie i uaktualnij” na pasku tytułu.
hub-update-failed = Uaktualnienie nie powiodło się: { $error }
hub-updated = Uaktualniono do iqpi { $version } (z { $previous }).
hub-restart-question = pi nadal pracuje. Mimo to uruchomić ponownie?
hub-restart-about = Praca zostanie zatrzymana, same sesje są zapisane.
hub-restart = Uruchom ponownie
hub-reload = Przeładuj
hub-reload-skipped = Pominięto zajęte sesje podczas wczytywania ({ $count }).
hub-plugin-needs-session = Najpierw otwórz sesję: wtyczka nie ma gdzie wstawić tekstu.
# A iqpi:// link that points to a folder that is gone.
hub-link-no-project = Nie można otworzyć { $url }: nie ma takiego folderu projektu.
# The button of the folder picker.
hub-add = Dodaj
hub-picker-failed = Nie udało się otworzyć wyboru folderu: { $error }
hub-project-still-running = W „{ $project }” nadal trwa praca. Zatrzymaj ją, zanim usuniesz projekt.
hub-add-a-project-first = Najpierw dodaj projekt.
hub-another-app = inna aplikacja
hub-open-elsewhere = Ta sesja jest otwarta w: { $holder }. Najpierw zamknij ją tam: pi nie chroni pliku sesji przed zapisem z dwóch miejsc.
hub-pi-being-checked = pi jest jeszcze sprawdzany, spróbuj za chwilę.
hub-pi-not-ready-steps = pi nie jest gotowy: kroki są w głównej części okna.
hub-reload-question = { $count ->
    [one] pi pracuje w { $count } sesji. Mimo to przeładować?
   *[other] pi pracuje w { $count } sesjach. Mimo to przeładować?
}
hub-reloaded = { $count ->
    [one] Przeładowano { $count } sesję.
    [few] Przeładowano { $count } sesje.
   *[many] Przeładowano { $count } sesji.
}

## When pi is missing, too old or too new

setup-checking-pi = Sprawdzanie pi…
# The chip at the bottom of the sidebar.
setup-chip-ready = pi { $version } (iqpi)
setup-chip-untested = pi { $version } (iqpi) · jeszcze nietestowany
setup-chip-not-installed = pi nie jest zainstalowany
setup-chip-did-not-start = pi się nie uruchomił
setup-chip-update-needed = pi { $version } · wymaga uaktualnienia
setup-chip-not-supported = pi { $version } · jeszcze nieobsługiwany
setup-install-title = Zainstaluj pi, aby zacząć
setup-install-about = iqpi korzysta z lokalnej instalacji Pi. Wybierz model i sprawdź folder konfiguracji w ustawieniach.
setup-missing = Nie znaleziono Pi
setup-one-pi = iqpi i terminal będą korzystać z tych samych modeli, kont i sesji Pi.
setup-user-install = Instalacja dla bieżącego użytkownika doda pi do jego PATH.
setup-official = Oficjalne źródło
setup-mirror = Serwer w Chinach
setup-download-source = Źródło
setup-mirror-tip = Pobiera z npmmirror z taką samą weryfikacją plików.
setup-one-click = Zainstaluj Pi { $version }
setup-offline-kit = Użyj pakietu offline
setup-kit-hint = Wybierz pi-{ $version }-windows-x64-offline.zip
setup-download-step = Pobieranie Node.js… { $percent }%
setup-check-step = Sprawdzanie pakietu…
setup-install-step = Instalowanie Pi i zależności…
setup-verify-step = Sprawdzanie uruchamiania Pi…
setup-system-tools = Brak narzędzi do pobrania lub rozpakowania. Użyj instrukcji instalacji Pi.
setup-install-io = Nie można zapisać w katalogu instalacji. Sprawdź uprawnienia i miejsce na dysku.
setup-unpack-failed = Nie udało się rozpakować. Sprawdź miejsce na dysku i spróbuj ponownie.
setup-kit-invalid = Nieprawidłowy lub uszkodzony pakiet. Wybierz oryginalne archiwum.
setup-download-failed = Pobieranie nie powiodło się. Zmień źródło lub użyj pakietu offline.
setup-node-invalid = Instalację przerwano z powodu błędu weryfikacji Node.js.
setup-packages-failed = Nie udało się zainstalować zależności Pi. Sprawdź dysk lub zmień źródło.
setup-verify-failed = Instalację przerwano, ponieważ nie udało się uruchomić Pi.
setup-install-conflict = Katalog jest zajęty lub niedostępny. Wyszukaj Pi ponownie.
setup-path-failed = Pi zainstalowano. Dodaj { $path } do PATH użytkownika, aby uruchomić Pi w terminalu.
setup-update-title = Uaktualnij pi
setup-update-about = Zainstalowany jest pi { $version }. Aplikacja wymaga pi { $needed } lub nowszego.
setup-newer-title = pi { $major }.{ $minor } jest nowszy niż ta aplikacja
setup-newer-about = Ta wersja iqpi obsługuje pi { $major }.x. Nowsza wersja aplikacji może obsługiwać pi { $installed }.
setup-failed-title = Nie udało się uruchomić pi
setup-failed-about = Znaleziono pi, ale `pi --version` nie odpowiedział.
setup-copy = Kopiuj
setup-check-again = Sprawdź ponownie
setup-checks-on-return = Sprawdzi też ponownie, gdy wrócisz do aplikacji
# Above a command to copy.
setup-installer = Instalator
setup-npm = Instalacja przez npm (Node.js 22.19+)
setup-pi-documentation = Instrukcja instalacji
setup-unusual-place = Zainstalowany w nietypowym miejscu? Ustaw jego ścieżkę w PI_EXECUTABLE i otwórz aplikację ponownie.
setup-run-in-a-terminal = Uruchom w terminalu
setup-update-with-npm = Jeśli polecenie jest niedostępne, użyj pierwotnej metody instalacji.
setup-found = Znaleziono { $program }
setup-check-for-updates = Sprawdź uaktualnienia
setup-check-pi-again = Sprawdź pi ponownie
setup-found-version = Znaleziono pi { $version } w { $program }
setup-error = Błąd
setup-needs-node = pi wymaga Node.js 22.19 lub nowszego w tym samym PATH.

## Chat

chat-message-placeholder = Wiadomość do pi…
# The name of a pasted picture in the message field.
attachment-image = Obraz { $number }
attachment-image-label = Obraz
chat-link-checking = Sprawdzanie { $session }
chat-link-open = Otwórz { $session }
chat-link-project-missing = projektu { $project } nie ma w panelu bocznym
chat-link-add-project = Ta sesja należy do { $folder }. Dodaj ten projekt do panelu bocznego, aby otworzyć ją tutaj.
chat-link-current = To sesja, w której jesteś
chat-new-session = Nowa sesja
chat-could-not-start = Nie udało się uruchomić { $program }: { $error }
chat-pi-is-not-connected = pi nie jest połączony
chat-unrecognized-line-from-pi = Nierozpoznany wiersz od pi: { $line }
chat-run-stopped = Zatrzymano pracę.
chat-retry = Ponowienie { $attempt }/{ $attempts }: { $error }
chat-retry-restored = Ponowienie powiodło się. Przywrócono połączenie.
chat-retry-stopped = Zatrzymano ponawianie
chat-retries-did-not-help = Ponowienia nie pomogły
chat-compaction-failed = Kompresja nie powiodła się
chat-extension-error = Błąd rozszerzenia { $extension }: { $error }
chat-unknown-error = nieznany błąd
chat-go-back-not-in-tree = Nie można tam przejść: tej wiadomości nie ma w drzewie sesji pi.
# What /session prints. { $context } is one of the two lines after this one.
chat-info =
    Sesja: { $file }
    Wiadomości: { $from_you } od ciebie, odpowiedzi: { $answers }, wywołania narzędzi: { $tool_calls }.
    Tokeny: { $input } wejście, { $output } wyjście, { $cache_read } z pamięci podręcznej.
    Koszt: ${ $cost }.
    { $context }
chat-info-not-saved = jeszcze niezapisana
chat-info-context = Kontekst: { $tokens } z { $window } ({ $percent }%).
chat-info-context-unknown = Kontekst: nieznany do następnej odpowiedzi.
chat-process-open = Pokaż przebieg
chat-process-close = Ukryj przebieg
chat-process-done = Zakończono
chat-process-open-history = Pokaż historię
chat-process-close-history = Ukryj historię
chat-process-tools = Wywołania narzędzi · { $count }
chat-no-final = Brak końcowej odpowiedzi
chat-message-copied = Skopiowano
chat-edit-message = Edytuj i wyślij ponownie
chat-edit-wait = Zaczekaj na zakończenie odpowiedzi, aby edytować
chat-edit-note = Edycja · Oryginalna rozmowa zostanie zachowana
chat-edit-on-branch = Edycja w nowej gałęzi
chat-edit-send = Wyślij ponownie
chat-edit-images = Zachowaj obrazy · { $count }
chat-edit-command = Anuluj edycję przed uruchomieniem polecenia.
chat-edit-changed = Treść się zmieniła. Sprawdź wiadomość przed wysłaniem.
chat-copied-the-last-answer = Skopiowano ostatnią odpowiedź.
chat-nothing-to-copy = Nie ma jeszcze odpowiedzi do skopiowania.
chat-exported-to = Wyeksportowano do { $path }
chat-wait-to-clone = Poczekaj, aż pi będzie bezczynny, i wtedy klonuj.
chat-name-usage = Użycie: /name <nowa nazwa sesji>
chat-wait-to-compact = Poczekaj, aż pi skończy, i wtedy kompresuj.
chat-wait-to-move = Poczekaj, aż pi będzie bezczynny, i wtedy przechodź po drzewie.
chat-move-needs-extension = Przechodzenie po drzewie wymaga rozszerzenia pi z aplikacji, a nie udało się go zapisać w folderze danych aplikacji.
chat-fork-not-a-point = Nie udało się utworzyć forka: pi nie podaje tej wiadomości jako punktu forka.
chat-fork-cancelled = Rozszerzenie anulowało fork.
chat-search-models = Szukaj modeli…
chat-unknown-status = nieznany status
chat-pi-exited = pi zakończył działanie ({ $status }).
chat-status-forking = Tworzenie forka…
chat-status-moving = Przechodzenie po drzewie sesji…
chat-status-compacting = Kompresowanie kontekstu…
chat-status-loading = Wczytywanie historii…
chat-status-sending = Wysyłanie…
chat-status-waiting = Czekam na twoją odpowiedź…
chat-status-running = Działa { $tool }…
chat-status-writing = Pisze…
chat-status-thinking = Myśli…
chat-status-working = Pracuje…
chat-model = Model
chat-restart-pi = Uruchom pi ponownie
chat-steering-message = Wiadomość korygująca
chat-live-log = Log na żywo
chat-full-log = Pełny log
chat-summary-branch = Podsumowanie opuszczonej gałęzi
chat-summary-compacted = Skompresowano kontekst
chat-summary-stopped = Zatrzymano kompresję
chat-summary-failed = Kompresja nie powiodła się: { $reason }
chat-summary-tokens = { $before } → { $after } tokenów
chat-summary-from-tokens = z { $before } tokenów
chat-notice-cache-warm = Pamięć podręczna rozgrzana{ $note }{ $cost }
chat-notice-compaction-cost = Kompresja kontekstu · zużyte tokeny · { $tokens }{ $cost }
chat-notice-branch-cost = Podsumowanie gałęzi · zużyte tokeny · { $tokens }{ $cost }
chat-notice-cache-miss = Brak trafienia w pamięci podręcznej · ponownie rozliczone tokeny · { $tokens }{ $cost }
chat-notice-cache-switch = Brak trafienia po zmianie modelu · ponownie rozliczone tokeny · { $tokens }{ $cost }
chat-notice-cache-idle = Brak trafienia po { $minutes } min bezczynności · ponownie rozliczone tokeny · { $tokens }{ $cost }
chat-notice-dropped = { $provider } · pominięte elementy rozumowania · { $count }{ $reason }
chat-fork-from-this-message = Fork od tej wiadomości
chat-fork-after-this-turn = Fork po tej turze
chat-go-back-to-message = Wróć i edytuj tę wiadomość
chat-go-back-to-this-answer = Wróć do tej odpowiedzi
chat-loading-models = Wczytywanie modeli…
chat-refresh-from = Wczytaj ponownie modele Pi z { $path }
chat-refresh-models = Wczytaj ponownie modele z Pi
chat-models-queued = Modele odświeżą się po zakończeniu bieżącego zadania
chat-models-protected = Aby zachować tę sesję, odśwież modele w nowej sesji
home-model-none = Połączono z Pi · Brak dostępnych modeli
home-model-active = { $model } · Dostępne modele: { $count }
home-model-count = Pi · Dostępne modele: { $count }
pi-model-directory = Katalog ustawień Pi: { $path }
home-pi-details = Poziomy myślenia: { $levels } · Polecenia lokalne: { $commands } · { $path }
chat-model-list-failed = Nie udało się wczytać modeli
chat-retry-models = Spróbuj ponownie
chat-no-available-models = Brak dostępnych modeli. Skonfiguruj konto dla tego profilu Pi.
chat-no-models-match = Brak pasujących modeli
chat-thinking-level = Poziom myślenia
pi-level-off = Wył.
pi-level-minimal = Minimalny
pi-level-low = Niski
pi-level-medium = Średni
pi-level-high = Wysoki
pi-level-xhigh = Bardzo wysoki
pi-level-max = Maks.
pi-more-options = Ustawienia zaawansowane
wallpaper-more-options = Dopasowanie i zmiana
wallpaper-library-options = Biblioteka
pi-defaults-open = Domyślny model i narzędzia
settings-more-options = Więcej ustawień
chat-change-model = Zmień model
chat-add-files = Załącz pliki lub obrazy
chat-attach-failed = Nie dodano plików. Wybierz je ponownie.
chat-images-text-only = Ten model obsługuje tylko tekst. Wybierz model obsługujący obrazy. Szkic jest zachowany.
chat-images-too-large = Łączny rozmiar obrazów przekracza 16 MiB. Wyślij je w mniejszych grupach.
chat-images-command = To polecenie nie przyjmuje obrazów. Usuń je lub wyślij zwykłą wiadomość.
chat-steer-the-run = Skoryguj pracę
chat-send = Wyślij
chat-not-sent = Nie wysłano wiadomości. { $reason }
chat-no-receipt = Utracono połączenie. Nie można potwierdzić dostarczenia wiadomości.
chat-restore-draft = Przywróć szkic
chat-stop = Zatrzymaj
chat-compact-context = Skompresuj kontekst
chat-loading-session-history = Wczytywanie historii sesji…
chat-ready = Gotowe
chat-choose-model-hint = Wybierz model lub połącz dostawcę w sekcji Modele i konta
chat-empty-hint = Enter wysyła  ·  Shift + Enter dodaje wiersz
assistant-greeting = W czym mogę dziś pomóc?
chat-short-placeholder = Wiadomość…
chat-steer-placeholder = Dodaj szczegół…
dialog-select-placeholder = Wpisz numer opcji…
dialog-choose-above = Wybierz Tak lub Nie powyżej
assistant-voice-title = Styl odpowiedzi
assistant-voice-about = Dotyczy nowych lub ponownie wczytanych rozmów. Własne argumenty instrukcji mają pierwszeństwo.
assistant-voice-personal = Osobisty asystent
assistant-voice-original = Domyślny Pi
chat-provider-error = Błąd dostawcy
chat-response-interrupted = Odpowiedź przerwana.
chat-response-limit = Odpowiedź osiągnęła limit modelu. Napisz „kontynuuj”, aby ją wznowić.
chat-status-preparing = Przygotowywanie { $tool }…
chat-hide-output = Ukryj wynik
chat-show-output = Pokaż wynik
chat-hide-summary = Ukryj podsumowanie
chat-show-summary = Pokaż podsumowanie
chat-hide-thought = Ukryj myśl
chat-show-thought = Pokaż myśl
# Under the first lines of a tool's output.
chat-more-lines = { $count ->
    [one] … jeszcze { $count } wiersz
    [few] … jeszcze { $count } wiersze
   *[many] … jeszcze { $count } wierszy
}
# Above the last lines of a tool's output.
chat-earlier-lines = { $count ->
    [one] … { $count } wcześniejszy wiersz
    [few] … { $count } wcześniejsze wiersze
   *[many] … { $count } wcześniejszych wierszy
}
# How fast an answer was written: "48 tok/s", "1.2k tokens in 25.7 s".
chat-speed-rate = { $rate } tok./s
chat-speed-detail = { $tokens } tokenów w { $seconds } s
chat-copy-code = Kopiuj kod
# Inside "Retry 2/3: …" when pi gives no reason.
chat-provider-error-short = błąd dostawcy

## Chat: the command menu, the session tree and the context ring

chat-select = Wybierz
chat-complete = Uzupełnij
chat-run = Uruchom
chat-add-the-skill = Dodaj skill
chat-close = Zamknij
chat-loading-the-session-tree = Wczytywanie drzewa sesji…
chat-tree-empty = Na razie pusto: najpierw wyślij wiadomość.
chat-your-message = Twoja wiadomość
chat-answer = Odpowiedź
chat-compaction-summary = Podsumowanie kompresji
chat-branch-summary = Podsumowanie gałęzi
chat-session-tree = Drzewo sesji
# Under the title: "12 entries, 2 branch points".
chat-tree-summary = { $entries ->
    [one] { $entries } wpis
    [few] { $entries } wpisy
   *[many] { $entries } wpisów
}, { $branches ->
    [0] bez rozgałęzień
    [one] { $branches } punkt rozgałęzienia
    [few] { $branches } punkty rozgałęzienia
   *[many] { $branches } punktów rozgałęzienia
}
chat-move = Ruch
chat-branches = Gałęzie
chat-go-here = Przejdź tutaj
chat-go-here-summarize = Przejdź tutaj i podsumuj opuszczaną gałąź
chat-fork-into-a-new-session = Fork do nowej sesji
chat-context-compacted = Skompresowano kontekst
chat-branch-summary-of = Podsumowanie gałęzi: { $text }
# Who wrote an entry of the tree.
chat-tree-you = Ty
# A mark on the entry of the tree the session is at.
chat-tree-current = bieżąca
chat-context-used = Kontekst zajęty w { $percent }%
chat-context-usage = Użycie kontekstu
chat-context-used-of = Zajęte { $percent }% · { $tokens } / { $window } tokenów
chat-context-known-later = Znane po następnej odpowiedzi · { $window } tokenów
chat-unknown-for-this-model = Nieznane dla tego modelu
chat-compacts-automatically-at = Automatyczna kompresja przy { $percent }%
chat-automatic-compaction-is-off = Automatyczna kompresja jest wyłączona
chat-context-window = Okno kontekstu
chat-last-turn = Ostatnia tura
chat-cache-share = { $percent }% z pamięci podręcznej
chat-expires-in = Wygasa za
# Instead of the time left, in "Expires in".
chat-cache-expired = wygasła
chat-prompt-cache = Pamięć podręczna promptu
chat-plan-limits = Limity planu
# { $time } is one of the "until" texts below: "3 hr 25 min".
chat-resets-in = do resetu: { $time }
# { $limit } is one of the "limit" texts below: "weekly limit".
chat-limit-used = { $percent }%, { $limit }
chat-last-answer = Ostatnia odpowiedź
chat-speed = Szybkość
chat-written = Napisano
chat-this-session = Ta sesja
chat-input-output = Wejście / wyjście
chat-cache-read-write = Pamięć podręczna: odczyt / zapis
chat-cost = Koszt
chat-subscription = Subskrypcja
chat-footer-context = Kontekst { $percent }% ({ $tokens }/{ $window })
chat-footer-context-short = Ktx { $percent }%
chat-footer-context-window = Kontekst —/{ $window }
chat-footer-cache = Cache { $percent }%
chat-footer-thinking = Myślenie: { $level }
chat-footer-tools = Narzędzia { $count }
chat-footer-tool-running = Narzędzia { $count } · { $name }

## Chat: the commands after "/"

# Where a command of the menu comes from, shown next to it.
slash-source-app = aplikacja
slash-source-terminal = Terminal
slash-terminal-guide = Użyj w terminalu Pi
slash-thinking = Pokaż lub zmień poziom myślenia
slash-level = [poziom]
slash-resume = Znajdź i wznów sesję
cmd-scope = Wybór modeli do przełączania
cmd-keys = Skróty klawiszowe
cmd-assistant-menu = Menu asystenta
cmd-no-files = Usuń załączniki. Wpisz opis tekstowy i wybierz dane rozmowy w następnym kroku.
cmd-import = Importuj sesję
cmd-import-path = [ścieżka do pliku JSONL]
cmd-share = Udostępnij sesję
cmd-trust = Zaufanie do projektu
cmd-bug = Zgłoś problem zespołowi Pi
cmd-bug-hint = Co się stało? (opcjonalnie)
cmd-review = Sprawdź działanie
cmd-no-matches = Nie znaleziono skrótów
cmd-wait = Poczekaj na zakończenie bieżącego zadania.
cmd-processing = Przetwarzanie…
cmd-folder = Pokaż w folderze
cmd-no-sdk = Wymagane są Node.js i moduły zgodne z bieżącą wersją Pi.
cmd-sdk-error = Pi nie ukończył działania. Sprawdź instalację i połączenie.
cmd-empty = Ta sesja nie ma jeszcze zapisanych wiadomości.
cmd-too-large = Sesja przekracza 128 MiB. Najpierw wyeksportuj krótszą gałąź.
cmd-offline = Pi działa offline. Działania sieciowe są wyłączone.
cmd-no-summary = Pi nie może utworzyć podsumowania za pomocą tego modelu. Wybierz inny załącznik.
cmd-bad-keys = Nie udało się odczytać skrótów Pi.
keys-app = Aplikacja
keys-terminal = Terminal Pi
keys-search = Szukaj działań lub klawiszy…
keys-newline = Nowy wiersz
keys-model-list = Lista modeli
keys-session-list = Lista sesji
keys-dialog-list = Menu wyboru
keys-text-editor = Edytor
keys-fullscreen = Czat pełnoekranowy
keys-conversation = Rozmowa
keys-fullscreen-toggle = Przełącz pełny ekran
keys-open-tab = Przejdź do sesji 1–9
scope-add-shown = Zaznacz pasujące
scope-clear-shown = Odznacz pasujące
scope-list-missing = Wybierz przynajmniej jeden dostępny model.
trust-force = Opcja uruchomienia { $flag } zastępuje zapisane decyzje o zaufaniu.
import-external = Inny projekt użyje własnego profilu Pi i zasad zaufania.
keys-unbound = Nie przypisano
keys-pi-tui-editor-cursorup = Przesuń kursor w górę
keys-pi-tui-editor-cursordown = Przesuń kursor w dół
keys-pi-tui-editor-historyprevious = Poprzedni wpis w historii
keys-pi-tui-editor-historynext = Następny wpis w historii
keys-pi-tui-editor-cursorleft = Przesuń kursor w lewo
keys-pi-tui-editor-cursorright = Przesuń kursor w prawo
keys-pi-tui-editor-cursorwordleft = Przesuń o słowo w lewo
keys-pi-tui-editor-cursorwordright = Przesuń o słowo w prawo
keys-pi-tui-editor-cursorlinestart = Przejdź do początku wiersza
keys-pi-tui-editor-cursorlineend = Przejdź do końca wiersza
keys-pi-tui-editor-jumpforward = Znajdź znak dalej
keys-pi-tui-editor-jumpbackward = Znajdź znak wstecz
keys-pi-tui-editor-pageup = Strona w górę
keys-pi-tui-editor-pagedown = Strona w dół
keys-pi-tui-editor-deletecharbackward = Usuń poprzedni znak
keys-pi-tui-editor-deletecharforward = Usuń następny znak
keys-pi-tui-editor-deletewordbackward = Usuń poprzednie słowo
keys-pi-tui-editor-deletewordforward = Usuń następne słowo
keys-pi-tui-editor-deletetolinestart = Usuń do początku wiersza
keys-pi-tui-editor-deletetolineend = Usuń do końca wiersza
keys-pi-tui-editor-yank = Wklej ostatnio wycięty tekst
keys-pi-tui-editor-yankpop = Wstaw poprzednio wycięty tekst
keys-pi-tui-editor-undo = Cofnij
keys-pi-tui-input-newline = Wstaw nowy wiersz
keys-pi-tui-input-submit = Wyślij tekst
keys-pi-tui-input-tab = Tabulator lub uzupełnianie
keys-pi-tui-input-copy = Kopiuj zaznaczenie
keys-pi-tui-select-up = Wybierz poprzednią pozycję
keys-pi-tui-select-down = Wybierz następną pozycję
keys-pi-tui-select-pageup = Poprzednia strona listy
keys-pi-tui-select-pagedown = Następna strona listy
keys-pi-tui-select-confirm = Potwierdź wybór
keys-pi-tui-select-cancel = Anuluj wybór
keys-pi-tui-altscreen-pageup = Przewiń widok o stronę w górę
keys-pi-tui-altscreen-pagedown = Przewiń widok o stronę w dół
keys-pi-tui-altscreen-halfpageup = Przewiń o pół strony w górę
keys-pi-tui-altscreen-halfpagedown = Przewiń o pół strony w dół
keys-pi-tui-altscreen-lineup = Przewiń o wiersz w górę
keys-pi-tui-altscreen-linedown = Przewiń o wiersz w dół
keys-pi-tui-altscreen-previousprompt = Przejdź do poprzedniego pytania
keys-pi-tui-altscreen-nextprompt = Przejdź do następnego pytania
keys-pi-tui-altscreen-search = Szukaj w rozmowie
keys-pi-tui-altscreen-searchnext = Następny wynik
keys-pi-tui-altscreen-searchprevious = Poprzedni wynik
keys-pi-tui-altscreen-searchclose = Zamknij wyszukiwanie
keys-pi-tui-altscreen-top = Przewiń na początek
keys-pi-tui-altscreen-bottom = Przewiń na koniec
keys-pi-app-interrupt = Anuluj lub zatrzymaj zadanie
keys-pi-app-clear = Wyczyść pole tekstowe
keys-pi-app-exit = Wyjdź, gdy pole jest puste
keys-pi-app-suspend = Wstrzymaj i przenieś w tło
keys-pi-app-thinking-cycle = Zmień poziom rozumowania
keys-pi-app-thinking-save = Zapisz poziom rozumowania
keys-pi-app-model-cycleforward = Następny model
keys-pi-app-model-cyclebackward = Poprzedni model
keys-pi-app-model-select = Otwórz wybór modelu
keys-pi-app-tools-expand = Rozwiń lub zwiń wyniki narzędzi
keys-pi-app-thinking-toggle = Pokaż lub ukryj rozumowanie
keys-pi-app-session-togglenamedfilter = Przełącz filtr nazwanych sesji
keys-pi-app-editor-external = Otwórz w zewnętrznym edytorze
keys-pi-app-message-copy = Kopiuj zaznaczenie lub ostatnią odpowiedź
keys-pi-app-message-followup = Dodaj wiadomość do kolejki
keys-pi-app-message-dequeue = Przywróć wiadomości z kolejki
keys-pi-app-clipboard-pasteimage = Wklej obraz, tekst lub pliki w macOS
keys-pi-app-session-new = Rozpocznij sesję
keys-pi-app-session-tree = Otwórz drzewo sesji
keys-pi-app-session-fork = Utwórz gałąź bieżącej sesji
keys-pi-app-session-resume = Wznów sesję
keys-pi-app-tree-foldorup = Zwiń gałąź lub przejdź w górę
keys-pi-app-tree-unfoldordown = Rozwiń gałąź lub przejdź w dół
keys-pi-app-tree-editlabel = Edytuj etykietę w drzewie
keys-pi-app-tree-togglelabeltimestamp = Pokaż lub ukryj czas etykiet
keys-pi-app-session-togglepath = Pokaż lub ukryj ścieżkę sesji
keys-pi-app-session-togglesort = Zmień kolejność sesji
keys-pi-app-session-rename = Zmień nazwę sesji
keys-pi-app-session-delete = Usuń sesję
keys-pi-app-session-deletenoninvasive = Usuń sesję, gdy wyszukiwanie jest puste
keys-pi-app-models-save = Zapisz wybór modeli
keys-pi-app-models-enableall = Włącz wszystkie modele
keys-pi-app-models-clearall = Wyczyść wybór modeli
keys-pi-app-models-toggleprovider = Przełącz wszystkie modele dostawcy
keys-pi-app-models-reorderup = Przesuń model w górę
keys-pi-app-models-reorderdown = Przesuń model w dół
keys-pi-app-tree-filter-default = Przywróć domyślny widok drzewa
keys-pi-app-tree-filter-notools = Ukryj wyniki narzędzi w drzewie
keys-pi-app-tree-filter-useronly = Pokaż w drzewie tylko moje wiadomości
keys-pi-app-tree-filter-labeledonly = Pokaż w drzewie tylko wpisy z etykietą
keys-pi-app-tree-filter-all = Pokaż całe drzewo
keys-pi-app-tree-filter-cycleforward = Następny filtr drzewa
keys-pi-app-tree-filter-cyclebackward = Poprzedni filtr drzewa
scope-count = Wybrane · { $count }
scope-help = Modele zmieniają się w kolejności wyboru. Zastosowanie przeładuje sesję.
scope-once = Tylko ta sesja
scope-save = Zapisz jako domyślne
scope-clear = Wyczyść wybór
scope-offline = Niedostępne pozycje · { $count }. Wyczyszczenie lub zaznaczenie wszystkich zastąpi listę.
scope-override = Opcje startowe określają modele. W innych sesjach nadal mają pierwszeństwo.
scope-unavailable = Brak modeli. Sprawdź ustawienia modeli i kont.
trust-project = Folder projektu
trust-default = Brak zapisanej decyzji. Obowiązują ustawienia Pi.
trust-allowed = Zaufany · { $path }
trust-denied = Niezaufany · { $path }
trust-about = Zaufanie pozwala Pi wczytywać ustawienia, instalować pakiety i uruchamiać rozszerzenia projektu.
trust-saved = Zapisano. Przeładuj sesję, aby zastosować.
trust-allow = Zaufaj projektowi
trust-parent = Zaufaj folderowi nadrzędnemu
trust-deny = Nie ufaj projektowi
trust-inherit = Usuń decyzję dla projektu
trust-applies = Zakres
trust-parent-note = Zaufanie obejmie folder nadrzędny i podfoldery bez własnej decyzji. Pozwoli na uruchamianie rozszerzeń. Ten projekt odziedziczy decyzję.
trust-deny-note = Po przeładowaniu Pi pominie zasoby wymagające zaufania.
trust-reset-note = Decyzja nadrzędna lub domyślna może zezwolić na uruchomienie rozszerzeń projektu.
trust-invalid = Nie można odczytać zakresu zaufania. Sprawdź folder i decyzje.
import-choose = Wybierz plik JSONL
import-destination = Miejsce zapisu
import-file = Plik sesji
import-help = Sesja otworzy się w nowej karcie. Sprawdź źródło pliku i folder projektu.
import-info = Wiadomości · { $count } · ID sesji { $id }
import-invalid = Plik nie jest obsługiwaną sesją Pi JSONL lub wpisy są niepełne.
import-missing = Sesja otworzy się w bieżącym projekcie. Niedostępny folder · { $path }
import-name-conflict = Zbyt wiele plików o tej nazwie. Zmień nazwę przed importem.
import-open = Importuj i otwórz
import-read-error = Nie można odczytać pliku sesji. Sprawdź ścieżkę i uprawnienia.
import-size = Wybierz lokalny plik JSONL do 128 MiB.
share-session = Bieżąca sesja
share-select = Wybierz miejsce udostępnienia
share-radius = Prześlij bieżącą gałąź do Radius. Będzie widoczna dla organizacji.
share-gist = Prześlij całą sesję z gałęziami jako niepubliczny GitHub Gist. Każdy z linkiem może ją zobaczyć.
share-private = Zapis obejmuje wiadomości, odpowiedzi i wyniki narzędzi. Może zawierać treści plików i dane prywatne.
share-review = Sprawdź udostępnianie
share-now = Prześlij i udostępnij
share-result = Utworzono link
share-failed = Udostępnianie nie powiodło się. Sprawdź konto i sieć.
share-login-github = GitHub Gist wymaga zalogowania w GitHub CLI.
share-login-radius = Zaloguj się do Radius w sekcji modeli i kont.
bug-description = Opis
bug-long = Skróć opis i spróbuj ponownie.
bug-none = Bez rozmowy
bug-none-note = Bez wiadomości, wyników narzędzi i treści błędów. Opis zostanie zachowany bez zmian.
bug-privacy = Raport zawiera wersję Pi, system, model, wybrane ustawienia i statystyki błędów bieżącej gałęzi.
bug-receiver = Zespół Pi · radius.pi.dev · prywatnie
bug-result = Wysłano zgłoszenie. Poniżej podano numer.
bug-save-now = Zapisz plik ZIP
bug-saved = Zapisano lokalnie bez wysyłania do twórców
bug-send-now = Wyślij zgłoszenie
bug-session = Dołącz bieżącą gałąź
bug-summary = Dołącz podsumowanie modelu
bug-summary-note = Podsumowanie wysyła rozmowę do dostawcy modelu i może kosztować, nawet przy zapisie ZIP.
bug-target = Miejsce docelowe
bug-upload = Wyślij do Pi…
bug-zip = Eksportuj lokalnie…
slash-reload = Przeładuj sesje Pi i zasoby projektu
slash-clear-queue = Wyczyść kolejkę
slash-next-model = Następny model
slash-next-thinking = Następny poziom myślenia
slash-bash = Uruchom polecenie w projekcie po potwierdzeniu
slash-command = <polecenie>
slash-quit = Zamknij sesję
terminal-only = /{ $name } wymaga terminala Pi
terminal-guide = Wpisz /{ $name } w terminalu tej sesji. Zamknij Pi, aby wrócić.
terminal-in-use = Sesja jest w terminalu Pi. Zamknij Pi, aby wrócić
pi-reconnecting = Ponowne łączenie z Pi…
pi-stop-failed = Nie potwierdzono zakończenia Pi. Sprawdź proces przed ponownym wczytaniem.
terminal-mcp = Sprawdź stan MCP lub zarządzaj serwerami w terminalu Pi
terminal-mcp-status = Pokaż połączenia
terminal-unavailable = Użyj bezczynnej zapisanej sesji bez wyboru sesji i trybu wyjścia w opcjach.
terminal-open-failed = Błąd terminala Pi. Sprawdź instalację i katalog projektu.
thinking-unavailable = Ten model nie obsługuje { $level }. Wybierz poziom z listy.
chat-export-confirm = Eksportuj sesję do HTML i zastąp istniejący plik
chat-bash-wait = Wpisz pełne polecenie, gdy sesja jest bezczynna
chat-bash-context = Uruchomić i dodać wynik do kontekstu modelu?
chat-bash-local = Uruchomić bez dodawania wyniku do kontekstu modelu?
chat-command-confirm = Wykonaj
chat-command-changed = Sesja się zmieniła. Anulowano operację
chat-bash-private = bash · Poza kontekstem
chat-bash-running = Wykonywanie polecenia
chat-wait-retry = Oczekiwanie na ponowienie
chat-unknown-ui = Interakcja { $name } wymaga terminala Pi.
chat-follow-up = Kolejna wiadomość
chat-follow-placeholder = Wyślij po bieżącym zadaniu…
chat-queue-now = Uzupełnij
chat-queue-next = Do kolejki
chat-queue-tip = Zmień tryb lub użyj skrótu, aby dodać do kolejki
queue-count = Uzupełnienia { $steer } · Kolejne { $follow }
queue-empty = Kolejka jest pusta
queue-removed = Usunięto z kolejki · { $count }
queue-unsent = Wycofano z kolejki
slash-source-extension = rozszerzenie
slash-source-prompt = prompt
slash-source-skill = skill
# What a command takes after its name: square brackets when it also runs
# without it.
slash-arguments-instructions = [instrukcje]
slash-arguments-provider = [dostawca]
slash-arguments-name = <nazwa>
slash-compact = Streść wcześniejszą historię, aby zwolnić kontekst
slash-tree = Przejrzyj drzewo sesji i przejdź do innego punktu
slash-fork = Fork od jednej z twoich wiadomości (otwiera drzewo)
slash-clone = Skopiuj tę sesję do nowej
slash-model = Zmień model
slash-login = Zaloguj pi u dostawcy modeli
slash-logout = Wyloguj pi u dostawcy modeli
slash-new = Zacznij nową sesję
slash-name = Zmień nazwę tej sesji
slash-session = Pokaż informacje o sesji, użycie i koszt
slash-copy = Skopiuj ostatnią odpowiedź
slash-export = Wyeksportuj sesję do HTML

## Chat: a question from pi or a plugin

# In the message field while a question waits for typed text.
dialog-answer-placeholder = Wpisz odpowiedź. Enter ją wysyła, Esc anuluje.
dialog-yes = Tak
dialog-no = Nie
dialog-answer-below = Odpowiedz w polu wiadomości poniżej
dialog-empty-answer = (pusta odpowiedź)
dialog-cancelled = Anulowano
dialog-closed = Odpowiedź nie jest już oczekiwana
# What the keys under a question do: "↑↓ choose", "Enter answer", "Esc cancel".
dialog-key-choose = wybór
dialog-key-answer = odpowiedź
dialog-key-send = wyślij
dialog-key-cancel = anuluj
dialog-or-type = albo wpisz poniżej numer lub własną odpowiedź
dialog-pi-is-asking = pi pyta
dialog-pi-asked = pi zapytał

## Chat: the full output of a command

log-output = Wynik
log-arguments = Argumenty
log-extension = Szczegóły rozszerzeń
log-extension-limit = Za dużo wpisów lub błędne klucze. Część wpisów ukryto.
log-details = Szczegóły
log-exit = Kod zakończenia { $code }
log-cancelled = Anulowano
log-done = Ukończono
log-failed = Niepowodzenie
log-untrusted-path = Automatycznie otwierają się tylko lokalne dzienniki tymczasowe Pi.
log-skipped-bytes = Wyświetlono najnowszy wynik. Pominięto bajty na początku ({ $count }).
log-lines = { $count ->
    [one] { $count } wiersz
    [few] { $count } wiersze
   *[many] { $count } wierszy
}
log-loading = Wczytywanie pełnego logu…
log-file-gone = Pełnego logu już nie ma ({ $error }); to jest to, co przekazał pi.
log-showing-the-end = Pokazano ostatnie 16 MB; w pliku logu jest jeszcze { $megabytes } MB.
log-live = Na żywo: najnowszy wynik (pi wysyła do 2000 wierszy lub 50 KB). Pełny log otworzy się tutaj, gdy polecenie się zakończy.
log-cut-and-gone = pi przyciął ten wynik, a pliku z pełnym logiem już nie ma.
log-no-output-yet = Jeszcze brak wyniku…
log-no-output = Brak wyniku.
log-copy-the-log = Kopiuj log
log-open-in-editor = Otwórz w edytorze
log-close = Zamknij

## Chat: links to other sessions in a tool call

# A short reason next to a link that cannot be opened, then the long one for
# its tooltip.
link-file-not-found = nie znaleziono pliku
link-file-not-found-long = { $file } nie istnieje.
link-unreadable = nie da się odczytać
link-unreadable-long = Nie udało się odczytać { $file }: { $error }.
link-not-a-session = to nie sesja pi
link-not-a-session-long = { $file } nie jest plikiem sesji pi.

## Plugins

plugin-show = Pokaż
plugin-hide = Ukryj
plugin-cancel = Anuluj
# What the keys under a plugin's question do: "Enter submit", "Esc cancel".
plugin-key-submit = wyślij
plugin-key-next = dalej
plugin-key-cancel = anuluj
plugin-key-move = ruch
plugin-key-toggle = przełącz
plugin-key-pick = wybierz
# Under a field for a secret such as an API key.
plugin-secret-note = Trafia do wtyczki, nie do modelu ani do czatu
plugin-next = Dalej
plugin-back = Wstecz
# On a view a plugin draws in a tool call, such as a game.
plugin-playing-elsewhere = Działa w nowszej wiadomości
plugin-release-keyboard = Esc zwalnia klawiaturę
plugin-click-to-play = Kliknij, aby uruchomić
plugin-starting = Uruchamianie { $title }…
plugin-type-your-answer = Wpisz odpowiedź
plugin-other = Inne
plugin-already-loaded = Wtyczka { $id } jest już wczytana; pominięto kopię w { $folder }.
plugin-not-loaded = Nie wczytano wtyczek: { $errors }
plugin-input = Dane
plugin-secret-placeholder = Wklej lub wpisz wartość
plugin-submit = Wyślij
plugin-unavailable = Wtyczka „{ $name }” jest niedostępna: { $error }
plugin-no-messages = Wtyczka „{ $name }” nie przyjmuje wiadomości: { $error }
plugin-could-not-start = Nie udało się uruchomić wtyczki „{ $name }”: { $error }
plugin-stopped = Wtyczka „{ $name }” zakończyła działanie z błędem. { $details }

## Search in sessions

search-placeholder = Szukaj w sesjach…
search-match-case = Uwzględniaj wielkość liter
search-match-whole-words = Całe wyrazy
search-use-regular-expression = Wyrażenie regularne
search-invalid-regular-expression = Błędne wyrażenie regularne: { $error }
search-about = Szuka w twoich wiadomościach i odpowiedziach pi, w sesjach wszystkich projektów z panelu bocznego. Wyniki narzędzi nie są przeszukiwane.
search-no-matches = Brak wyników
# { $matches } and { $sessions } are numbers that pick the form; { $shown } is
# { $matches } written for reading: "1,204".
search-found = { $matches ->
    [one] { $shown } wynik
    [few] { $shown } wyniki
   *[many] { $shown } wyników
} w { $sessions ->
    [one] { $sessions } sesji
   *[other] { $sessions } sesjach
}
# { $found } is the text above.
search-found-truncated = { $found }. Zatrzymano na { $limit }: zawęź wyszukiwanie, aby zobaczyć resztę
search-matches = { $matches ->
    [one] { $shown } wynik
    [few] { $shown } wyniki
   *[many] { $shown } wyników
}
search-searching = Szukam
search-more-lines = W tej sesji pasuje więcej wierszy; otwórz ją, aby je zobaczyć.
# The title of the search.
search-title = Szukaj w sesjach
search-close-search = Zamknij wyszukiwanie
search-regex-too-big = wyrażenie regularne jest za duże
search-untitled-session = Sesja bez nazwy

## The Changes panel

changes-modified = Zmieniony
changes-added = Dodany
changes-deleted = Usunięty
changes-renamed = Zmieniona nazwa
changes-untracked = Nieśledzony
changes-renamed-from = Zmieniona nazwa z { $path }
# Above the list: "3 files  +12 −4".
changes-files = { $count ->
    [one] { $count } plik
    [few] { $count } pliki
   *[many] { $count } plików
}
changes-more-lines = { $count ->
    [one] nie pokazano jeszcze { $count } wiersza
   *[other] nie pokazano jeszcze { $count } wierszy
}
changes-binary-file = Plik binarny
changes-no-text-changes = Brak zmian w tekście
changes-no-session = Otwórz sesję, aby zobaczyć zmiany w jej projekcie.
changes-reading-git-diff = Odczytywanie git diff…
changes-not-a-repository = Ten projekt nie jest repozytorium git.
changes-git-diff-failed = git diff nie powiódł się: { $error }
changes-none = Brak zmian względem HEAD.
changes-title = Drzewo robocze względem HEAD
changes-refresh = Odśwież
changes-could-not-run-git = nie udało się uruchomić git: { $error }
changes-git-exited-with = git zakończył działanie: { $status }

## The Files panel

files-reveal-in-finder = Pokaż w Finderze
files-show-in-file-manager = Pokaż w menedżerze plików
files-no-session = Otwórz sesję, aby zobaczyć pliki jej projektu.
files-could-not-read = Nie udało się odczytać folderu: { $error }
files-empty = Ten folder jest pusty.
files-refresh = Odśwież
files-open-in-editor = Otwórz w edytorze
files-add-to-message = Dodaj do wiadomości
files-copy-relative-path = Kopiuj ścieżkę względną

## Settings

settings-no-such-theme = W folderze motywów nie ma motywu „{ $name }”; używany jest wygląd systemu.
settings-could-not-save = nie udało się zapisać: { $error }
settings-not-an-object = plik musi zawierać jeden obiekt JSON
settings-theme-file-empty = w "themes" nie ma motywów
settings-theme-needs-background = wymaga koloru "background" (lub "style": {"{"}"editor.background"{"}"})
# A value typed into a setting of a plugin. { $setting } is its title.
settings-does-not-fit = „{ $text }” nie pasuje do ustawienia „{ $setting }”.
settings-theme-not-loaded = Nie wczytano motywu: { $error }
settings-width-standard = Standardowa
settings-width-wide = Szeroka
settings-width-full = Pełna
settings-new-theme = Nowy motyw
settings-could-not-create-a-theme = Nie udało się utworzyć motywu: { $error }
settings-open-the-themes-folder = Otwórz folder motywów
# The buttons around a text size.
settings-smaller = Mniejszy
settings-larger = Większy
settings-title = Ustawienia
settings-about = Zapisane w { $file }. Źródłem prawdy jest plik: edytuj go ręcznie albo zleć to agentowi, a aplikacja zastosuje zmiany po zapisaniu.
settings-open-settings-json = Otwórz settings.json
settings-file-unreadable = Nie udało się odczytać settings.json, obowiązują poprzednie ustawienia: { $error }
settings-model-providers = Dostawcy modeli
settings-language = Język
settings-language-about = Język interfejsu. „Systemowy” podąża za językami urządzenia. To, co piszą pi i model, zostaje bez zmian.
# The first choice of the language: follow the system.
settings-language-system = Systemowy
settings-your-languages = Własne języki
settings-your-languages-about = Pliki Fluent w { $folder }. Plik nazwany kodem nowego języka, na przykład de.ftl, dodaje go; plik nazwany kodem języka z listy powyżej zmienia jego teksty. Zmiany działają po zapisaniu.
settings-new-language = Nowy język
settings-could-not-create-a-language = Nie udało się utworzyć pliku języka: { $error }
settings-open-the-languages-folder = Otwórz folder języków
settings-appearance = Wygląd
settings-theme-palette = Paleta motywu
settings-theme-palette-about = Wbudowane kolory interfejsu i kodu.
settings-theme-mode = Tryb motywu
settings-mode-system = Systemowy
settings-mode-light = Jasny
settings-mode-dark = Ciemny
settings-theme-mode-about = „Systemowy” podąża za jasnym lub ciemnym wyglądem urządzenia.
settings-your-themes = Własne motywy
settings-your-themes-about = Pliki JSON w { $folder }. Wystarczy sześć kolorów; motywy Zed też działają. Zmiany działają po zapisaniu.
settings-chat-width = Szerokość czatu
settings-chat-width-about = Wiadomości i pole wiadomości mają najwyżej { $width } px szerokości. Inną szerokość można ustawić w settings.json.
settings-chat-width-full-about = Wiadomości i pole wiadomości zajmują całą szerokość okna.
settings-fonts = Czcionki
settings-interface-font = Czcionka interfejsu
settings-interface-font-about = Krój czcionki całego interfejsu. ".SystemUIFont" to czcionka systemowa.
settings-message-size = Rozmiar wiadomości
settings-message-size-about = Rozmiar tekstu twoich wiadomości i odpowiedzi agenta.
settings-code-font = Czcionka kodu
settings-code-font-about = Krój czcionki bloków kodu, wyników narzędzi i kodu w wierszu.
settings-code-size = Rozmiar kodu
settings-code-size-about = Rozmiar tekstu bloków kodu i wyników narzędzi.

## Settings: logging pi in to a model provider

login-filter-placeholder = Znajdź dostawcę…
login-pi-is-not-ready-yet = pi nie jest jeszcze gotowy.
login-your-answer = Twoja odpowiedź
login-could-not-start-pi = Nie udało się uruchomić pi: { $error }
login-done = pi może już używać { $provider }.
login-done-reloaded = pi może już używać { $provider }. Otwarte sesje zostały przeładowane.
login-done-reload-later = pi może już używać { $provider }. Przeładuj sesje (⌘⇧R), gdy praca się skończy, żeby też z niego korzystały.
login-could-not-answer-pi = Nie udało się odpowiedzieć pi: { $error }
login-logged-out = Wylogowano z { $provider }. Otwarte sesje korzystają z niego do przeładowania (⌘⇧R).
login-about = Zaloguj pi u dostawcy kontem albo kluczem API, tak jak /login w terminalu pi. Logowaniem zajmuje się pi i to on trzyma dane w { $file }; aplikacja nigdy ich nie czyta.
login-asking-pi-about-providers = Pytam pi o dostawców
login-could-not-list-providers = Nie udało się pobrać listy dostawców: { $error }
# How a provider that is ready got its credentials.
login-how-account = konto
login-how-api-key = klucz API
login-how-stored = zapisane dane logowania
login-how-environment = środowisko lub models.json
login-no-provider-yet = pi nie ma jeszcze skonfigurowanego dostawcy.
login-ready = Połączono
# Before the row of provider buttons.
login-log-in-to = Dodaj konto
login-more-providers = Pokaż pozostałe ({ $count })
login-fewer-providers = Pokaż mniej
login-confirm-logout = Wylogować z { $provider }?
login-no-provider-matches = Żaden dostawca nie pasuje. pi podaje tych, do których potrafi się zalogować.
login-logging-in-to = Logowanie do { $provider }
login-logged-in-to = Zalogowano do { $provider }
login-cancelled = Anulowano logowanie do { $provider }
login-did-not-finish = Logowanie do { $provider } nie zostało dokończone
login-open-in-the-browser = Otwórz w przeglądarce
login-log-out = Wyloguj
login-send = Wyślij
login-use-an-api-key-instead = Użyj klucza API
login-cancel = Anuluj
login-close = Zamknij
login-could-not-run-pi = nie udało się uruchomić pi: { $error }
login-no-provider-list = pi nie podał listy dostawców
login-refresh = Odśwież
login-no-stored-account = Brak zapisanego logowania. Sprawdź zmienne środowiskowe lub models.json.
login-models-unavailable = Nie udało się sprawdzić stanu części modeli. Odśwież lub zaloguj się.
login-logout-failed = pi auth logout nie powiódł się

## pi's version, and updates of pi and its extensions

piup-not-tested-chip = pi { $version } · jeszcze nietestowany
piup-not-tested-tooltip = Aplikację testowano z pi do { $major }.{ $minor }.x. Powinno działać; sprawdź uaktualnienia aplikacji.
piup-works = Można zaktualizować Pi bez zmiany rozszerzeń
piup-not-tested = Ta wersja jest nowsza niż przetestowane wersje do { $major }.{ $minor }.x
piup-too-new = Aplikacja obsługuje pi { $major }.x. Najpierw uaktualnij iqpi albo poczekaj na wersję obsługującą pi { $latest }.
piup-title = Aktualizacja Pi
piup-fallback = Brak połączenia z pi.dev. Sprawdzono oficjalny pakiet Pi w npm.
piup-show-new = Nowe opcje wyświetlania ({ $count })
piup-from-schema = Z lokalnego Pi { $version }. Wczytaj ponownie, aby zastosować.
pi-cfg-conflict = Format { $field } uległ zmianie. Zachowano oryginalną wartość. Sprawdź konfigurację.
piup-local-only = Wykrywanie lokalnych zmian wersji
piup-local-check = Sprawdź lokalną wersję
piup-done-pending = Zaktualizowano { $label }. Zajęte sesje przełączą się po zakończeniu pracy. Niezapisane sesje zachowają starą wersję.
chat-unknown-command = Nie wczytano /{ $name }. Użyj /reload lub /terminal. Aby wysłać jako tekst, dodaj kilka słów na początku.
piup-local-change = { $name } zmieniono z { $from } na { $to }
piup-ahead = Wersja lokalna jest nowsza od stabilnej { $version }
piup-offline-mode = Pi jest offline. Sprawdzanie wstrzymane
piup-details = Szczegóły wersji
piup-fold = Ukryj szczegóły
piup-manual = Sprawdzanie ręczne
piup-frequency = Sprawdza przy starcie i co 6 godzin. Ty decydujesz o instalacji
piup-now = Sprawdzono przed chwilą
piup-minutes = Sprawdzono { $minutes } min temu
piup-retry-later = Sprawdzimy ponownie później. Instalacja wymaga potwierdzenia.
piup-remind-on = Powiadomienia włączone
piup-remind-off = Powiadomienia wyłączone
piup-environment = Konfiguracja Pi wyłącza automatyczne sprawdzanie
piup-pending = Sesje w poprzedniej wersji · { $count }
piup-pending-help = Zajęte sesje przełączą się po zakończeniu. Niezapisane pozostaną w poprzedniej wersji.
piup-compat-check = Wykryto zmiany interfejsu
piup-new-count = Nowe pozycje · { $count }
piup-runtime = Sesja · Pi { $version } · polecenia dynamiczne { $count }
piup-runtime-unknown = Sesja · Pi { $version } · Brak listy poleceń
piup-local-docs = Lokalny Pi · RPC { $rpc } · interakcje rozszerzeń { $ui } · polecenia terminala { $terminal } · ustawienia { $fields }
piup-no-docs = Brak pełnej dokumentacji. Pokazano tylko stan sesji.
piup-new = Nowe w tej wersji · { $names }
piup-missing = Brak w lokalnej dokumentacji · { $names }
piup-sync-help = Przeładuj sesje, aby odświeżyć modele, umiejętności i polecenia. Nowe interfejsy wymagają obsługi w aplikacji.
piup-models = Katalog modeli
piup-model-refresh = Odśwież modele
piup-model-refreshing = Odświeżanie modeli
piup-changelog = Lista zmian
piup-terminal = Otwórz terminal Pi
piup-current = Pi jest aktualne
piup-manual-hint = Aktualizacja dotyczy tylko Pi. Rozszerzenia pozostaną bez zmian.
piup-no-curl = Do sprawdzenia aktualizacji Pi potrzebny jest curl
piup-network-error = Nie udało się połączyć z Pi. Sprawdź sieć i spróbuj ponownie.
piup-offline = Pi jest offline. Sprawdzanie online jest niedostępne.
piup-invalid-response = Nieprawidłowe dane wersji Pi. Pominięto aktualizację.
piup-release-changed = Instalacja lub wersja Pi uległa zmianie. Sprawdź ponownie.
piup-verify-failed = Oczekiwano { $expected }, wykryto { $actual }. Sprawdź ścieżkę Pi.
piup-verify-unreadable = Nie można potwierdzić wersji Pi. Sprawdź instalację i spróbuj ponownie.
piup-command-failed = Aktualizacja Pi nie powiodła się lub przekroczyła limit czasu. Sprawdź sieć i uprawnienia.
pi-cfg-invalid-number = Nieprawidłowa liczba dla { $field }. Przywrócono poprzednią wartość.
piup-update-pi = Zaktualizuj Pi
piup-updating-pi-to = Uaktualnianie pi do { $latest }
piup-check-for-app-updates = Sprawdź uaktualnienia aplikacji
piup-updating-package = Uaktualnianie { $package }
piup-update = Uaktualnij
piup-extension-updates = Uaktualnienia rozszerzeń
# After an update. { $label } is one of the "Updating …" texts above.
piup-done = Zaktualizowano { $label }
piup-done-reloaded = Zaktualizowano { $label }. Wczytano ponownie bezczynne sesje.
# Some sessions were reloaded; these were not, because pi is working in them.
piup-done-reload = Zaktualizowano { $label }. Wczytaj aktywne sesje ponownie po zakończeniu pracy.
piup-failed = { $label }: błąd: { $error }
# In the title bar, when extensions have updates.
piup-extensions = { $count ->
    [one] { $count } rozszerzenie
    [few] { $count } rozszerzenia
   *[many] { $count } rozszerzeń
}
piup-update-all = Uaktualnij wszystkie ({ $count })
piup-updating-extensions = { $count ->
    [one] Uaktualnianie { $count } rozszerzenia
   *[other] Uaktualnianie { $count } rozszerzeń
}

## Running pi

pi-not-found = Nie znaleziono pi. Zainstaluj pi albo ustaw jego ścieżkę w PI_EXECUTABLE.
pi-version-unreadable = Nie udało się odczytać wersji { $program }: { $details }
pi-too-old = Zainstalowany pi { $version } ({ $program }) jest za stary: aplikacja wymaga pi { $needed } lub nowszego. Uaktualnij pi i otwórz aplikację ponownie.
pi-too-new = Zainstalowany pi { $version } ({ $program }) to nowa wersja główna: aplikacja obsługuje pi { $major }.x. Sprawdź uaktualnienia aplikacji.
# A setup names a pi that is not there.
pi-no-such-file = nie ma takiego pliku
pi-could-not-run-pi = nie udało się uruchomić pi: { $error }
pi-update-failed = pi update nie powiódł się
pi-unexpected-output = nieoczekiwany wynik `{ $output }`
pi-exited-with = zakończył działanie: { $status }
pi-timed-out = upłynął czas i nie udało się go zatrzymać: { $error }
pi-no-answer = brak odpowiedzi przez { $seconds } s
pi-exited-before-rename = pi zakończył działanie przed zmianą nazwy sesji
pi-rename-failed = zmiana nazwy nie powiodła się
pi-process-stopped = proces został zatrzymany
pi-process-no-input = proces nie przyjmuje danych

## Updating the app

update-not-in-dev-build = uaktualnienia działają w zainstalowanej aplikacji, nie w wersji deweloperskiej
update-download-gone = pobranego uaktualnienia już nie ma; zostanie pobrane ponownie
update-could-not-restart = nie udało się uruchomić ponownie, aby uaktualnić: { $error }
update-app-not-found = nie udało się znaleźć aplikacji do ponownego uruchomienia: { $error }
update-could-not-relaunch = nie udało się uruchomić ponownie: { $error }; otwórz aplikację jeszcze raz
update-unexpected-answer = nieoczekiwana odpowiedź GitHuba: { $error }
update-could-not-run-curl = nie udało się uruchomić curl: { $error }
update-github-did-not-answer = GitHub nie odpowiedział: { $error }
update-no-home = brak katalogu domowego
update-no-app-inside = w pobranym pliku nie ma aplikacji
update-wrong-app = pobrany plik to nie iqpi { $version } ({ $identifier } { $found })
update-cannot-write-move = nie udało się zapisać obok aplikacji w { $folder } ({ $error }); przenieś aplikację do folderu, w którym możesz zapisywać
update-app-does-not-run = pobrana aplikacja nie działa: { $error }
update-wrong-version = pobrany plik to nie iqpi { $version } ({ $found })
update-cannot-write = nie udało się zapisać obok aplikacji w { $folder } ({ $error })
update-could-not-replace = nie udało się podmienić aplikacji: { $error }
update-could-not-install = nie udało się zainstalować uaktualnienia: { $error }
update-app-has-no-name = aplikacja nie ma nazwy
update-missing-key = w pobranej aplikacji brakuje { $key }

## Deleting a session file

trash-failed = nie udało się przenieść pliku do Kosza
trash-failed-recycle-bin = nie udało się przenieść pliku do Kosza
trash-no-tool = nie znaleziono narzędzia kosza (zainstaluj gio, kioclient lub trash-cli)

## Dates and durations

# { $month } is a number from 1 to 12.
month-short = { $month ->
    [1] sty
    [2] lut
    [3] mar
    [4] kwi
    [5] maj
    [6] cze
    [7] lip
    [8] sie
    [9] wrz
    [10] paź
    [11] lis
   *[12] gru
}
# When a message was sent: "12 Nov 14:05", "12 Nov 2025 14:05" and, in the
# tooltip, "12 Nov 2025, 14:05:09".
time-this-year = { $day } { month-short } { $time }
time-other-year = { $day } { month-short } { $year } { $time }
time-full = { $day } { month-short } { $year }, { $time }
# How long ago a session was used, next to it in the sidebar: "now", "5m",
# "2h", "3d". Keep it short.
age-now = teraz
age-minutes = { $count } min
age-hours = { $count } h
age-days = { $count } d
# How long a tool ran: "850 ms", "4.2 s", "3 m 05 s".
duration-ms = { $ms } ms
duration-s = { $seconds } s
duration-m-s = { $minutes } min { $seconds } s
# The time left until a limit resets or the prompt cache expires.
until-under-a-minute = mniej niż minuta
until-minutes = { $minutes } min
until-hours = { $hours } godz. { $minutes } min
until-days = { $days } d { $hours } godz.
# The limits of a subscription plan.
limit-weekly = limit tygodniowy
limit-daily = limit dzienny
limit-hours = limit { $hours }-godzinny
limit-minutes = limit { $minutes }-minutowy

## pi setups: a pi of its own for a project

setups-not-a-list = "pi_setups" musi być listą konfiguracji.
setups-no-name = Konfiguracja { $number } w "pi_setups" nie ma "name" i została pominięta.
setups-duplicate = Są dwie konfiguracje o nazwie „{ $name }”; druga została pominięta.
setups-project-twice = { $project } jest w konfiguracjach „{ $first }” i „{ $second }”; działa na „{ $first }”.
# pi is working in these projects, so their sessions were not restarted.
setups-reload-to-apply = Konfiguracja pi zmieniła się dla: { $projects }. Przeładuj sesje projektu (⌘⇧R), gdy pi skończy, żeby z niej korzystały.
# The section of Settings.
setups-title = Profile uruchamiania
setups-about = Konfiguracja określa, jak pi działa dla jej projektów: który pi i który folder agenta z własnymi kontami, ustawieniami i rozszerzeniami. Projekt, którego nie ma w żadnej konfiguracji, działa na domyślnym pi. Zmienne i argumenty dla pi ustawia się w settings.json.
# The pi found on the system, with its own agent folder.
setups-default = Domyślna
# The menu of a project in the sidebar.
setups-menu-title = Na czym działa projekt
setups-manage = Zarządzaj konfiguracjami…
setups-new = Nowa konfiguracja
# The name a new setup gets.
setups-new-name = Konfiguracja { $number }
setups-remove = Usuń konfigurację
setups-field-name = Nazwa
setups-field-agent-dir = Folder agenta
setups-field-pi = pi
# Shown in the empty pi field of a setup.
setups-field-pi-placeholder = pi znaleziony w systemie
setups-projects = { $count ->
    [one] { $count } projekt
    [few] { $count } projekty
   *[many] { $count } projektów
}
# A setup also sets environment variables and arguments in settings.json.
setups-extras = Zmienne: { $variables }, argumenty: { $arguments }
# Above the list of model providers: whose accounts they are.
setups-providers-of = Konta konfiguracji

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
wallpaper-glass-transparency = Przezroczystość szkła
wallpaper-glass-transparency-about = Przesuń w prawo, aby odsłonić więcej tapety. Nawet najwyższy poziom zachowuje kontrast tekstu.
wallpaper-glass-blur = Siła rozmycia
wallpaper-glass-blur-about = Przy 0% tapeta jest ostra. Przesuń w prawo, aby rozmyć szczegóły pod szkłem.
wallpaper-glass-reset = Przywróć szkło
wallpaper-glass-reset-about = Ustaw przezroczystość i rozmycie na 50%. Przyciemnienie tła pozostanie bez zmian.
wallpaper-dim = Domyślne przyciemnienie
wallpaper-dim-about = Dla tapet bez własnego ustawienia, od 0% (oryginał) do 95% (najciemniej)
wallpaper-dim-image = Własny poziom
wallpaper-dim-current = Zapisz przyciemnienie tapety „{ $name }” lub wyłącz, aby użyć domyślnego poziomu
wallpaper-dim-uniform = Dla wszystkich
wallpaper-dim-uniform-about = Używaj domyślnego poziomu dla wszystkich tapet do czasu wyłączenia tej opcji
wallpaper-dim-locked = Wyłącz „Dla wszystkich”, aby dostosować tę tapetę
wallpaper-dim-using-default = Domyślnie { $percent }%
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
wallpaper-unreadable = Nie można odczytać „{ $name }”. Wybierz inny obraz.
wallpaper-pixel-limit = Za duża rozdzielczość. Wybierz mniejszy obraz.
wallpaper-invalid-source = Wybierz dostępny folder lub obraz PNG, JPEG albo WebP do 16 MB
wallpaper-too-many-images = Możesz dodać do { $max } obrazów
wallpaper-preview = Przyciemnienie { $percent }%
wallpaper-scanning = Wczytywanie obrazów…

# Collapsible settings sections
settings-sec-wallpaper = Tapeta
settings-sec-pi-engine = Silnik Pi
settings-sec-pi-plugins = Rozszerzenia Pi
settings-sec-models = Modele i konta
settings-sec-appearance = Wygląd
settings-sec-language = Język i inne

# Pi engine settings & plugin manager
pi-scope-terminal = Terminal Pi
pi-cfg-no-path = Could not locate the Pi configuration folder.
pi-cfg-locked = Ustawienia Pi są używane. Spróbuj ponownie za chwilę.
pi-cfg-open-json = Open JSON
pi-cfg-sync-to-terminal = Sync to Terminal Pi
pi-cfg-sync-profile = Synchronizuj z { $name }
pi-cfg-synced = Synced Pi preferences to { $target }.
pi-cfg-reload-sessions = Reload sessions
pi-cfg-target-path = { $path } · Przeładuj sesje, aby zastosować zmiany

pi-sub-model = Model & Thinking
pi-sub-tools = Tools & Interaction
pi-sub-sessions = Sessions & Compaction
pi-sub-terminal = Terminal & Display
pi-sub-network = Network & Retries
pi-sub-shell = Shell & Updates
pi-sub-extras = Więcej opcji
pi-extra-auto = Auto
pi-extra-default = Domyślnie
pi-extra-notice = Pokaż koszty rozgrzewania pamięci
pi-extra-tree = Filtr drzewa w terminalu
pi-extra-tree-tools = Ukryj narzędzia
pi-extra-tree-user = Moje wiadomości
pi-extra-tree-label = Oznaczone
pi-extra-shrink = Wyczyść puste wiersze po skróceniu treści
pi-extra-links = Odnośniki terminala
pi-extra-color = Pełny kolor w terminalu
pi-extra-protocol = Protokół obrazu terminala
pi-extra-indent = Wcięcie kodu w spacjach
pi-extra-models = Modele do przełączania, oddzielone przecinkami
pi-extra-budget = Budżet rozumowania · { $level } (tokeny)
pi-extra-theme = Motyw terminala
pi-extra-images = Szerokość obrazu w komórkach
pi-extra-scroll = Przewijanie w pełnym ekranie (1–100)
pi-extra-timeout = Limit czasu dostawcy (ms)
pi-extra-retries = Próby dostawcy
pi-extra-delay = Maksymalny czas oczekiwania (ms)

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
pi-pkg-config = Wybierz zasoby pakietów
pi-pkg-configuring = Wybierz zasoby w terminalu Pi. Po wyjściu lista zostanie odświeżona.
pi-pkg-configured = Odświeżono konfigurację. Wczytaj sesje ponownie, aby zastosować wybór zasobów.
pi-pkg-none-installed = No external Pi packages installed in this scope yet.
pi-pkg-filtered-note = Uses custom resource filters in settings.json
pi-pkg-uninstall = Uninstall
pi-pkg-install = Install
pi-pkg-pick-local = Local folder
pi-pkg-install-placeholder = npm:pi-web-access, git:github.com/user/repo, or local path
pi-pkg-empty-source = Enter a package name, git URL, or local path first.
pi-pkg-invalid-source = Nieprawidłowe źródło pakietu. Sprawdź nazwę, repozytorium lub ścieżkę.
pi-pkg-command-failed = Pi nie ukończyło operacji na pakiecie. Sprawdź źródło, sieć i uprawnienia do folderu.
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

hub-update-available = Dostępna jest wersja iqpi { $version }. Zaktualizuj w Ustawieniach.
hub-restart-drafts-question = Uruchomić ponownie, aby zaktualizować iqpi?
update-check-app = Sprawdź aktualizacje powłoki
update-checking = Sprawdzanie aktualizacji iqpi…
update-download-now = Zaktualizuj iqpi
update-available = Wersja iqpi { $version } jest dostępna w GitHub Releases.
update-portable-hint = Aktualizacja wersji przenośnej zastępuje plik iqpi.exe i zachowuje katalog data.
update-checksum-missing = Plik SHA256SUMS.txt nie zawiera wpisu dla { $asset }
update-checksum-mismatch = Niezgodność sumy kontrolnej SHA-256 dla { $asset }
update-source-repo = Źródło aktualizacji: GitHub · { $repo }
update-mirror-title = Lustro aktualizacji powłoki
update-mirror-about = Opcjonalny prefiks lustra HTTPS dla pobrań z GitHub (np. https://ghfast.top). Sumy SHA-256 są nadal weryfikowane bezpośrednio.
update-mirror-clear = Wyczyść
update-mirror-https-only = Adres lustra musi zaczynać się od https://
tray-show = Pokaż iqpi
tray-hide = Ukryj w zasobniku
tray-quit = Zakończ iqpi
settings-tray-group = Zasobnik systemowy
settings-tray-icon = Ikona w zasobniku
settings-tray-icon-about = Pokazuj ikonę iqpi w obszarze powiadomień systemu Windows.
settings-close-to-tray = Zamykaj do zasobnika
settings-close-to-tray-about = Ukryj okno w zasobniku zamiast kończyć program po kliknięciu zamknięcia.
settings-performance-group = Pamięć i wydajność
settings-idle-hibernate = Usypiaj nieaktywne sesje
settings-idle-hibernate-about = Zwalnia procesy Pi w tle po bezczynności; powrót automatycznie wznawia połączenie.
settings-hibernate-off = Wyłączone
settings-hibernate-minutes = { $minutes } min
chat-export-formats = Eksport obsługuje pliki .html/.htm lub .jsonl (użyj /export jsonl, aby wybrać plik).
chat-exported = Wyeksportowano gałąź sesji do { $path }
cmd-changelog = Dziennik zmian Pi
changelog-unavailable = Brak pliku dziennika zmian dla bieżącej instalacji Pi.
changelog-open-file = Otwórz plik
pi-res-scope-global = Globalne
pi-res-scope-project = Nadpisania projektu
pi-res-search-placeholder = Filtruj rozszerzenia, umiejętności, szablony, motywy…
pi-res-loading = Ładowanie zasobów pakietów…
pi-res-empty = Brak pasujących zasobów.
pi-res-ext = Rozsz.
pi-res-skill = Umiej.
pi-res-prompt = Szablon
pi-res-theme = Motyw
settings-sec-mcp = Serwery MCP
slash-mcp = Zarządzaj serwerami MCP
mcp-about = Zarządzaj globalnymi i projektowymi serwerami MCP, trybem ekspozycji i logowaniem OAuth bez terminala.
mcp-refresh = Sprawdź stan
mcp-add = Dodaj serwer
mcp-empty = Brak skonfigurowanych serwerów MCP.
mcp-scope-global = Globalne
mcp-scope-project = Projekt
mcp-scope-override = Nadpisanie projektu
mcp-status-connected = Połączono ({ $count } narzędzi)
mcp-status-auth = Wymagane logowanie
mcp-status-unprobed = Niesprawdzono
mcp-login = Zaloguj
mcp-logout = Wyloguj
mcp-remove = Usuń serwer
mcp-exposure = Ekspozycja:
mcp-name = Nazwa
mcp-command = Polecenie
mcp-args = Argumenty
mcp-bearer-env = Zmienna Bearer
mcp-desc = Opis
mcp-desc-placeholder = Opcjonalny krótki opis widoczny dla modelu
mcp-save = Zapisz
mcp-saved = Zapisano serwer MCP { $name }
mcp-updated = Zaktualizowano serwer MCP { $name }
mcp-removed = Usunięto serwer MCP { $name }
mcp-logged-in = Zalogowano do serwera MCP { $name }
mcp-logged-out = Wylogowano z serwera MCP { $name }
mcp-auth-failed = Polecenie uwierzytelniania MCP nie powiodło się.
mcp-invalid-name = Nazwa serwera musi mieć 1–64 znaki (litery, cyfry, '-' lub '_').
mcp-invalid-transport = Podaj polecenie lub adres http:// / https://.

login-auth-reason = Szczegóły stanu: { $reason }
models-invalid-id = ID dostawcy musi mieć 1–128 znaków bez spacji i nie może zaczynać się od '-'.
models-invalid-url = Bazowy URL musi zaczynać się od http:// lub https:// bez spacji.
models-invalid-api = Wybierz protokół API.
models-invalid-number = Okno kontekstu i maks. liczba tokenów muszą być liczbami dodatnimi.
models-name-placeholder = Nazwa wyświetlana (opcjonalnie)
models-saved = Zapisano własnego dostawcę { $id }
models-removed = Usunięto własnego dostawcę { $id }
models-custom-title = Własni dostawcy i punkty końcowe (models.json)
models-custom-about = Skonfiguruj punkty OpenAI-compatible, Anthropic, Gemini, vLLM lub Ollama w models.json.
models-open-file = Otwórz models.json
models-add-provider = Dodaj dostawcę
models-field-id = ID dostawcy
models-field-name = Nazwa wyświetlana
models-field-api = Protokół API
models-field-base-url = Bazowy URL
models-field-api-key = Klucz API lub $ENV_VAR
models-field-models = ID modeli (oddzielone przecinkami)
models-field-context = Okno kontekstu
models-field-max-tokens = Maks. tokenów
models-flag-reasoning = Rozumowanie
models-flag-image = Obsługa obrazów
models-flag-auth-header = Wyślij Bearer authHeader
models-custom-empty = Brak własnych dostawców w models.json.
slash-llama = Zarządzaj lokalnymi modelami llama.cpp
llama-invalid-url = Adres routera musi zaczynać się od http:// lub https:// bez spacji.
llama-connect-error = Brak połączenia z routerem llama.cpp pod adresem { $url }.
llama-invalid-repo = Podaj identyfikator GGUF w formacie owner/repo[:quant] bez spacji.
llama-loaded = Załadowano { $id }
llama-unloaded = Wyładowano { $id }
llama-download-started = Zlecono pobieranie { $repo }
llama-title = Lokalne modele (llama.cpp Router)
llama-about = Ładuj, wyładowuj i pobieraj modele GGUF na lokalnym routerze llama.cpp (/llama).
llama-open = Otwórz router
llama-collapse = Ukryj
llama-loading = Odpytywanie routera llama.cpp…
llama-empty = Brak modeli GGUF na tym routerze.
llama-load = Załaduj
llama-unload = Wyładuj
llama-download = Pobierz
llama-gated = Wymaga zgody
setups-field-tools = Dozwolone narzędzia (--tools)
setups-field-exclude-tools = Wykluczone narzędzia (--exclude-tools)
setups-field-append-prompt = Dopisany prompt systemowy (--append-system-prompt)
setups-append-prompt-placeholder = Opcjonalne dodatkowe instrukcje do promptu systemowego
pi-res-context-title = Wczytane pliki kontekstu (AGENTS.md / CLAUDE.md)
pi-res-context-global = Globalne
pi-res-context-project = Projekt
assistant-voice-custom = Własny
assistant-prompt-placeholder = Wpisz dodatkowy prompt systemowy dla nowych lub przeładowanych sesji…
assistant-prompt-save = Zapisz
assistant-prompt-reload = Zastosuj i przeładuj sesje
assistant-prompt-open-agents = Globalny AGENTS.md
assistant-prompt-per-setup = Nadpisania konfiguracji
close-tray-prompt-title = Zamknąć okno czy zminimalizować do zasobnika?
close-tray-prompt-about = Wybierz, czy iqpi ma pozostać w zasobniku systemu Windows, czy zakończyć działanie. Możesz to zmienić w Ustawieniach.
close-tray-hide = Minimalizuj do zasobnika
close-tray-always-hide = Zawsze minimalizuj do zasobnika
close-tray-quit = Zamknij całkowicie
settings-close-behavior = Akcja przycisku zamknięcia
settings-close-behavior-about = Pytaj, ukrywaj w zasobniku Windows lub kończ program przy zamykaniu okna.
settings-close-ask = Pytaj zawsze
settings-close-tray = Ukryj w zasobniku
settings-close-quit = Zamknij od razu
settings-wake-hotkey = Skrót wybudzania / przełączania okna
settings-wake-hotkey-about = Globalny skrót Windows do wywołania lub ukrycia okna z dowolnego miejsca (np. F3, Ctrl+X, Alt+Space).
settings-hotkey-record = Nagraj
settings-hotkey-recording = Naciśnij skrót… (Esc anuluje)
settings-hotkey-clear = Wyczyść
settings-hotkey-active = Aktywny skrót globalny: { $key }
settings-hotkey-conflict = Nie udało się zarejestrować skrótu { $key }; może go używać inny program.
settings-hotkey-need-modifier = Dla zwykłych klawiszy dodaj Ctrl, Alt lub Win (F1–F24 działają samodzielnie).
settings-hotkey-invalid = Nieobsługiwany format skrótu. Spróbuj np. F3, Ctrl+X lub Alt+Space.

media-loading = Wczytywanie obrazu…
media-load-failed = Nie udało się wczytać obrazu: { $error }
media-retry = Ponów
media-open-browser = Otwórz w przeglądarce
media-copy-image = Kopiuj obraz
media-save-image = Zapisz jako…
media-reveal-file = Pokaż w folderze
media-fit = Dopasuj
media-zoom-in = Powiększ
media-zoom-out = Pomniejsz
media-prev = Poprzedni obraz
media-next = Następny obraz

menu-open-link = Otwórz link
menu-copy-link = Kopiuj adres linku
menu-reveal-in-folder = Pokaż w folderze

toast-copied = Skopiowano do schowka
toast-link-copied = Link skopiowany
toast-image-copied = Obraz skopiowany do schowka
toast-image-saved = Obraz zapisany
toast-image-copy-failed = Nie udało się skopiować obrazu: { $error }
toast-image-save-failed = Nie udało się zapisać obrazu: { $error }
toast-link-not-found = Nie znaleziono elementu: { $target }
code-lines = { $count } linii
code-preview = Podgląd
code-wrap = Zawijanie
code-scroll = Przewijanie
code-collapse = Zwiń
code-expand = Rozwiń
code-expand-more = Pokaż wszystkie { $count } linii
code-save = Zapisz jako
table-copy-md = Kopiuj Markdown
table-copy-tsv = Kopiuj TSV
chat-regenerate = Wygeneruj ponownie
chat-jump-bottom = Przejdź na dół
mention-scanning = Skanowanie plików obszaru roboczego…
mention-empty = Brak pasujących plików
mention-insert = Wstaw ścieżkę pliku
snippets-title = Szablony promptów
snippets-add = Nowy szablon
snippets-empty = Brak zapisanych szablonów
snippets-name-placeholder = Nazwa szablonu…
snippets-body-placeholder = Treść promptu do wstawienia…
snippets-save = Zapisz
snippets-delete = Usuń szablon
toast-preview-opened = Otwarto podgląd w przeglądarce
toast-file-saved = Zapisano do pliku
toast-file-save-failed = Błąd zapisu pliku: { $error }
toast-snippet-saved = Zapisano szablon
toast-snippet-deleted = Usunięto szablon
tray-new-chat = Nowa rozmowa
tray-settings = Ustawienia
notify-done-title = Zadanie zakończone
notify-done-body = { $title } zakończyło odpowiedź.
notify-failed-title = Błąd zadania
notify-failed-body = { $title } zatrzymało się z powodu błędu.
notify-waiting-title = Wymagana decyzja
notify-waiting-body = { $title } czeka na Twoje potwierdzenie.
settings-bg-notify = Powiadomienia o zadaniach w tle
settings-bg-notify-about = Pokazuj powiadomienia Windows i migaj ikoną na pasku zadań po zakończeniu lub gdy wymagana jest zgoda.
settings-autostart = Uruchamiaj przy starcie systemu
settings-autostart-about = Uruchamiaj iqpi automatycznie zminimalizowane do zasobnika po zalogowaniu.
settings-autostart-portable-only = Dostępne tylko w zainstalowanej wersji przenośnej
toast-autostart-enabled = Włączono autostart systemu Windows
toast-autostart-disabled = Wyłączono autostart systemu Windows
toast-autostart-failed = Nie udało się zmienić autostartu: { $error }
settings-wechat-auto-connect = Utrzymuj WeChat połączony z iqpi
settings-wechat-auto-connect-about = Czyść stare blokady przy starcie, blokuj usypianie w tle, wznawiaj po awarii i rozłączaj bezpiecznie przy wyjściu.
hub-wechat-reconnecting = Sesja mostu WeChat zakończyła się nieoczekiwanie; ponowne łączenie…
hub-wechat-taking-over = Przełączanie połączenia WeChat z poprzedniej karty do bieżącej sesji…
weixin-mirror-title = Lustro WeChat
weixin-badge-online = WeChat online
weixin-badge-login = WeChat logowanie
weixin-badge-starting = WeChat uruchamianie
weixin-badge-stopped = WeChat zatrzymany
weixin-status-running = Demon mostu działa
weixin-status-running-pid = Demon mostu działa (PID { $pid })
weixin-status-waiting-login = Oczekiwanie na logowanie WeChat
weixin-status-starting = Demon mostu uruchamia się
weixin-status-stopped = Demon mostu zatrzymany
weixin-mirror-subtitle = Podgląd tylko do odczytu pi-weixin-bridge na żywo
weixin-mirror-synced-at = Zsynchronizowano { $time }
weixin-mirror-truncated = Wyświetlana jest najnowsza część sesji do 64 MiB; starsze wiadomości są ukryte.
weixin-empty-running = Oczekiwanie na nowe wiadomości WeChat…
weixin-empty-stopped = Demon mostu jest zatrzymany. Uruchom go, aby synchronizować nowe wiadomości.
weixin-empty-login = Zeskanuj kod QR w terminalu mostu lub dokończ logowanie w dzienniku.
weixin-action-start = Uruchom
weixin-action-stop = Zatrzymaj
weixin-action-restart = Uruchom ponownie
weixin-action-log = Dziennik
weixin-action-new-session = Nowy czat
weixin-action-new-session-tip = Wyczyść bieżący kontekst i obrazy WeChat, aby zacząć nowy czat
weixin-action-open-live = Otwórz sesję na żywo
weixin-toast-new-session = Rozpoczęto nową sesję WeChat
weixin-toast-model-switched = Zmieniono model WeChat na { $model }
weixin-toast-thinking-switched = Poziom myślenia WeChat: { $level }
weixin-toast-started = Most WeChat uruchomiony
weixin-toast-stopped = Most WeChat zatrzymany
weixin-toast-restarted = Most WeChat uruchomiony ponownie
weixin-toast-failed = Operacja mostu WeChat nie powiodła się: { $error }
weixin-locked-session = Ta karta mostu WeChat nie może utworzyć nowej sesji, rozgałęzić, skopiować, zmienić nazwy ani otworzyć terminala.
weixin-direct-connected = Bezpośrednie połączenie WeChat
weixin-direct-placeholder = Napisz wiadomość (wspólny czat na komputerze i w telefonie WeChat)…
weixin-sync-phone-on = Synchronizuj do WeChat: Wł.
weixin-sync-phone-off = Synchronizuj do WeChat: Wył.
weixin-sync-phone-tip = Przełącz wysyłanie odpowiedzi asystenta z komputera do telefonu WeChat
weixin-badge-busy = WeChat zajęty
weixin-live-sending = Wysyłanie do mostu WeChat…
weixin-live-preparing = Przygotowywanie kontekstu…
weixin-live-thinking = Myślenie…
weixin-live-streaming = Pisanie odpowiedzi…
weixin-live-retrying = Ponawianie żądania…
weixin-live-processing = Przetwarzanie…
weixin-live-tool = Uruchomiono narzędzie: { $tool }
weixin-live-image-sent = [Wysłano obraz]
weixin-toast-sent-failed = Wysłanie nie powiodło się: { $error }
weixin-images-too-many = Załączono za dużo obrazów (maks. { $max })
weixin-payload-too-large = Rozmiar wiadomości przekracza limit { $limit } MiB
weixin-toast-not-ready = Bezpośrednie połączenie WeChat niedostępne; uruchom lub zaktualizuj pi-weixin-bridge
weixin-toast-aborted = Wysłano sygnał zatrzymania do mostu WeChat
weixin-mirror-readonly-hint = Uruchom usługę mostu, aby rozmawiać bezpośrednio na komputerze i w WeChat
settings-weixin-sync-phone = Wysyłaj odpowiedzi z komputera do telefonu WeChat
settings-weixin-sync-phone-about = Po włączeniu odpowiedzi asystenta z karty WeChat na komputerze są przesyłane do telefonu WeChat bez powielania pytań; po wyłączeniu pozostają lokalnie we wspólnej sesji.
settings-weixin-bridge = Demon mostu WeChat
settings-weixin-bridge-mode = Cykl życia mostu
settings-weixin-bridge-mode-about = Wybierz, czy pi-weixin-bridge działa niezależnie, czy startuje i zatrzymuje się razem z iqpi.
settings-weixin-mode-independent = Niezależnie
settings-weixin-mode-follow = Zgodnie z iqpi

chat-export-markdown = Zapisz odpowiedź jako Markdown
chat-retry-turn = Ponów
chat-process-thoughts = Myślenie
chat-process-subagents = Podagenci: { $count }
chat-status-subagent = Podagent { $tool } pracuje
tool-copied = Skopiowano
tool-copy-command = Kopiuj polecenie
tool-copy-output = Kopiuj wynik
tool-copy-result = Kopiuj rezultat
tool-diff-omitted = … jeszcze { $count } linii
tool-tokens = { $tokens } tokenów
dialog-status-pending = Czeka na Ciebie
dialog-status-answered = Odpowiedziano
dialog-status-cancelled = Anulowano
dialog-status-closed = Zamknięto
callout-note = Uwaga
callout-tip = Wskazówka
callout-important = Ważne
callout-warning = Ostrzeżenie
callout-caution = Ryzyko
md-details = Szczegóły
md-copy-latex = Kopiuj LaTeX
toast-latex-copied = Skopiowano LaTeX
find-placeholder = Szukaj w tej rozmowie…
find-no-matches = Brak wyników
find-prev = Poprzedni wynik
find-next = Następny wynik
find-close = Zamknij wyszukiwanie
chat-milestone-label = Postęp etapu
chat-milestone-expand = Pokaż więcej
chat-milestone-collapse = Zwiń
activity-tool-read = Czytanie plików…
activity-tool-edit = Edytowanie plików…
activity-tool-command = Wykonywanie polecenia…
activity-tool-search = Wyszukiwanie…
activity-tool-web = Pobieranie z sieci…
activity-tool-subagent = Uruchamianie podagenta…
activity-tool-mcp = Wywoływanie usługi zewnętrznej…
activity-tool-generic = Uruchamianie narzędzia…
weixin-live-details-open = Szczegóły
weixin-live-details-close = Ukryj
weixin-live-raw-tool = Narzędzie: { $tool }
