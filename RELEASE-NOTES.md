# fs-starter v0.9.0

**Arbeitsversion**

Das ist eine Arbeitsversion von FreeSynergy, gedacht zum Ausprobieren. Sie ist bisher nur oberflächlich getestet; die gründliche Sicherheitsprüfung steht noch aus. Vieles kann sich noch ändern, auch die Art, wie Daten gespeichert werden – Daten aus dieser Version überstehen ein Update möglicherweise nicht. Vertrau ihr deshalb nichts an, was du nicht verlieren darfst. Fällt dir etwas auf, freuen wir uns über deine Rückmeldung.

**Working version**

This is a working version of FreeSynergy, meant for trying things out. So far it has only been tested lightly; the thorough security review is still to come. A lot can still change, including how data is stored – data from this version may not survive an update. Please do not trust it with anything you cannot afford to lose. If you notice something, we are glad to hear from you.

What is new since v0.8.0 (details in CHANGELOG.md, section 0.9.0): when the window cannot use the graphics card (a lost device, no DirectX 12, no adapter), the program now says so in a clear sentence and ends with exit code 4 instead of a Rust panic and 101. Before a window opens, one line per usable graphics adapter is printed on stderr (a warning only, never a refusal). Changed behaviour: a first window start waits up to 30 s for the module service to come up (before 5 s), so the first start no longer shows `data unreachable` while the second works. Internal: tests keep their runtime folders out of /tmp.

No window on unusable graphics (Windows, software-only): the window is not opened and the program ends with exit code 4 and a sentence that says what the window needs (for example DirectX 12 or above) and what the system has; Linux and macOS still open it. To force the window anyway, set the environment variable FS_STARTER_TRY_WINDOW=1 or the data switch `try_when_unusable = true` in `graphics.toml`. Started without a terminal (double click, Start menu, desktop entry), that sentence now appears as a message box (Windows, macOS) or a desktop notification (Linux). Written with AI help (Claude Sonnet 5.5).

Since v0.9.0 (not released yet): letters no longer vanish in open windows; the program sets BLINC_MOTION_PROMOTION=1 for itself unless you have set it. Written with AI help (Claude Sonnet 5.5).

A stored frontend choice of the program is now also a valid value where the starter reads the look; the list the settings page shows still comes from the settings module. Written with AI help (Claude Sonnet 5.5).

A frontend or look chosen for one program only is now followed when that program starts. The starter reads its own two groups of keys (frontend and look) of that one program, read only. Written with AI help (Claude Sonnet 5.5).

The message box and the desktop notification for a refused window have not been tried on a real machine yet. Written with AI help (Claude Sonnet 5.5).

Honest note: session, help, MCP and the update source are still placeholders (`--check-system` reports them yellow). The host does not find or start a module service on Windows yet. A folder given with `--modules` or `--only-modules` is trusted like an installed one; the ownership check comes before V1. This is a pre-release, not for production use. Written with AI help (Claude Sonnet 5.5).

Neu seit v0.8.0 (Details im CHANGELOG.md, Abschnitt 0.9.0): Kann das Fenster die Grafikkarte nicht nutzen (verlorenes Gerät, kein DirectX 12, kein Adapter), sagt das Programm das jetzt in einem klaren Satz und endet mit Exit-Code 4 statt mit einem Rust-Panic und 101. Vor dem Öffnen eines Fensters wird je nutzbarem Grafikadapter eine Zeile auf stderr ausgegeben (nur eine Warnung, nie eine Ablehnung). Geändertes Verhalten: Ein erster Fensterstart wartet bis zu 30 s auf den Modul-Dienst (vorher 5 s), sodass der erste Start nicht mehr `data unreachable` zeigt, während der zweite klappt. Intern: Tests legen ihre Laufzeitordner nicht mehr in /tmp an.

Kein Fenster bei unbrauchbarer Grafik (Windows, nur Software-Renderer): das Fenster wird nicht geöffnet und das Programm endet mit Exit-Code 4 und einem Satz, der sagt, was das Fenster braucht (zum Beispiel DirectX 12 oder höher) und was das System hat; Linux und macOS öffnen es weiter. Um das Fenster trotzdem zu erzwingen, setze die Umgebungsvariable FS_STARTER_TRY_WINDOW=1 oder den Datenschalter `try_when_unusable = true` in `graphics.toml`. Beim Start ohne Terminal (Doppelklick, Startmenü, Desktop-Eintrag) erscheint dieser Satz jetzt als Meldungsfenster (Windows, macOS) oder als Desktop-Benachrichtigung (Linux). Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).

Seit v0.9.0 (noch nicht veröffentlicht): In offenen Fenstern verschwinden keine Buchstaben mehr; das Programm setzt BLINC_MOTION_PROMOTION=1 für sich selbst, sofern du die Variable nicht gesetzt hast. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).

Eine gespeicherte Frontend-Wahl des Programms ist jetzt auch dort ein gültiger Wert, wo der Starter das Aussehen liest; die Liste, die die Einstellungsseite zeigt, kommt weiterhin vom Settings-Module. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).

Ein Frontend oder Aussehen, das nur für ein Programm gewählt wurde, gilt jetzt beim Start dieses Programms. Der Starter liest dafür seine zwei eigenen Gruppen von Schlüsseln (Frontend und Aussehen) dieses einen Programms, nur lesend. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).

Meldungsfenster und Desktop-Benachrichtigung bei einem verweigerten Fenster wurden noch nicht auf einem echten Rechner ausprobiert. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).

Ehrlicher Hinweis: Sitzung, Hilfe, MCP und Update-Quelle sind noch Platzhalter (`--check-system` meldet sie gelb). Der Host findet und startet unter Windows noch keinen Modul-Dienst. Ein mit `--modules` oder `--only-modules` angegebener Ordner wird wie ein installierter behandelt; die Besitzer-Prüfung kommt vor V1. Vorabversion, nicht für den Produktivbetrieb. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).
