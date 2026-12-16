# Unreleased

**Arbeitsversion / Working version** (nur oberflächlich getestet, kann sich ändern / only lightly tested, may change)

- Choosing dark in the settings now has an effect, also for one program only. Written with AI help (Claude Sonnet 5.5).
- Die Wahl „dunkel“ in den Einstellungen wirkt jetzt, auch für nur ein Programm. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).
- A double click on a row no longer empties the table lists. Opening a folder by double click does not work yet. Written with AI help (Claude Sonnet 5.5).
- Ein Doppelklick auf eine Zeile leert die Tabellenlisten nicht mehr. Ein Ordner lässt sich per Doppelklick noch nicht öffnen. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).
- The install buttons exist, but installing has not yet been proven on a real system. Written with AI help (Claude Sonnet 5.5).
- Die Knöpfe zum Installieren sind da, aber das Installieren ist noch auf keinem echten System nachgewiesen. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).
- A program entry in the installer now has buttons: Install, Remove and Open (starts the installed program). Installing does not work yet with the packages module running on its own: it cannot reach the catalog and says so. Written with AI help (Claude Sonnet 5.5).
- Ein Programm im Installer hat jetzt Knöpfe: Installieren, Entfernen und Öffnen (startet das installierte Programm). Das Installieren geht mit dem eigenständig laufenden Paket-Modul noch nicht: es erreicht den Katalog nicht und sagt das auch. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).
- Every button of a program entry now asks before it does anything: Install shows what comes along, Remove asks for a yes. Written with AI help (Claude Sonnet 5.5).
- Jeder Knopf eines Programm-Eintrags fragt jetzt, bevor er etwas tut: Installieren zeigt, was mitkommt, Entfernen verlangt ein Ja. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).

# fs-starter v0.10.0

**Arbeitsversion**

Das ist eine Arbeitsversion von FreeSynergy, gedacht zum Ausprobieren. Sie ist bisher nur oberflächlich getestet; die gründliche Sicherheitsprüfung steht noch aus. Vieles kann sich noch ändern, auch die Art, wie Daten gespeichert werden – Daten aus dieser Version überstehen ein Update möglicherweise nicht. Vertrau ihr deshalb nichts an, was du nicht verlieren darfst. Fällt dir etwas auf, freuen wir uns über deine Rückmeldung.

**Working version**

This is a working version of FreeSynergy, meant for trying things out. So far it has only been tested lightly; the thorough security review is still to come. A lot can still change, including how data is stored – data from this version may not survive an update. Please do not trust it with anything you cannot afford to lose. If you notice something, we are glad to hear from you.

What is new since v0.9.0 (details in CHANGELOG.md, section 0.10.0). Written with AI help (Claude Sonnet 5.5).

- The first start of a new account asks for your name in the window. Tried on Linux with the keyboard only, not with a mouse. The name field has no focus at first: press Tab or click into it.
- Letters no longer vanish in open windows; the program sets BLINC_MOTION_PROMOTION=1 for itself unless you have set it.
- When the graphics card cannot be used (Windows, software renderer only), no window is opened: the program ends with exit code 4 and says what the window needs. To try anyway, set FS_STARTER_TRY_WINDOW=1. Started without a terminal, the sentence appears as a message box (Windows, macOS) or a desktop notification (Linux). The refusal and the notification have not been tried on a real machine yet.
- A frontend or look chosen for one program only is followed when that program starts.
- Known fault: a double click on a row empties the table lists (files, groups, people); reopening the window brings the rows back. The fix follows in the next release.

Honest note: session, help, MCP and the update source are still placeholders (`--check-system` reports them yellow). The host does not find or start a module service on Windows yet. A folder given with `--modules` or `--only-modules` is trusted like an installed one; the ownership check comes before V1. This is a pre-release, not for production use. Written with AI help (Claude Sonnet 5.5).

Neu seit v0.9.0 (Details im CHANGELOG.md, Abschnitt 0.10.0). Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).

- Beim ersten Start eines neuen Kontos fragt das Fenster nach deinem Namen. Ausprobiert unter Linux nur mit der Tastatur, nicht mit der Maus. Das Namensfeld ist am Anfang nicht angewählt: Tab drücken oder hineinklicken.
- In offenen Fenstern verschwinden keine Buchstaben mehr; das Programm setzt BLINC_MOTION_PROMOTION=1 für sich selbst, sofern du die Variable nicht gesetzt hast.
- Kann die Grafikkarte nicht genutzt werden (Windows, nur Software-Renderer), wird kein Fenster geöffnet: das Programm endet mit Exit-Code 4 und sagt, was das Fenster braucht. Zum Trotzdem-Versuchen FS_STARTER_TRY_WINDOW=1 setzen. Ohne Terminal gestartet, erscheint der Satz als Meldungsfenster (Windows, macOS) oder als Desktop-Benachrichtigung (Linux). Ablehnung und Benachrichtigung wurden noch nicht auf einem echten Rechner ausprobiert.
- Ein nur für ein Programm gewähltes Frontend oder Aussehen gilt beim Start dieses Programms.
- Bekannter Fehler: Ein Doppelklick auf eine Zeile leert die Tabellenlisten (Dateien, Gruppen, Personen); nach erneutem Öffnen des Fensters sind die Zeilen wieder da. Die Behebung folgt im nächsten Release.

Ehrlicher Hinweis: Sitzung, Hilfe, MCP und Update-Quelle sind noch Platzhalter (`--check-system` meldet sie gelb). Der Host findet und startet unter Windows noch keinen Modul-Dienst. Ein mit `--modules` oder `--only-modules` angegebener Ordner wird wie ein installierter behandelt; die Besitzer-Prüfung kommt vor V1. Vorabversion, nicht für den Produktivbetrieb. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).
