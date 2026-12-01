# fs-starter v0.0.11

**Arbeitsversion**

Das ist eine Arbeitsversion von FreeSynergy, gedacht zum Ausprobieren. Sie ist bisher nur oberflächlich getestet; die gründliche Sicherheitsprüfung steht noch aus. Vieles kann sich noch ändern, auch die Art, wie Daten gespeichert werden – Daten aus dieser Version überstehen ein Update möglicherweise nicht. Vertrau ihr deshalb nichts an, was du nicht verlieren darfst. Fällt dir etwas auf, freuen wir uns über deine Rückmeldung.

**Working version**

This is a working version of FreeSynergy, meant for trying things out. So far it has only been tested lightly; the thorough security review is still to come. A lot can still change, including how data is stored – data from this version may not survive an update. Please do not trust it with anything you cannot afford to lose. If you notice something, we are glad to hear from you.

What is new since v0.0.10 (details in CHANGELOG.md, section 0.0.11): the host reads `[[frontend]]` (the list) of a program's `scaffold.toml` and also the old single table `[frontend]`; v0.0.10 read only the old table, so a package with the list gave `layout none named`. Measured in a clean Fedora 45 container with the binary built from head 7e66a1bc: fs-tasks 0.0.13 (list) and fs-tasks 0.0.12 (old table) both open the layout `forms/board.toml`. Also in this version: calendar names in the window, the settings of the look (`fs.look.*`), the window starts the modules a module requires, fixes for dialogs and the tasks board, Windows tests and update hook, and pins moved up the FreeSynergy-Net chain. Written with the help of Claude (Anthropic).

Honest note: session, help, MCP and the update source are still placeholders (`--check-system` reports them yellow). The host does not find or start a module service on Windows yet; programs with modules do not run there. This is a pre-release, not for production use.

Neu seit v0.0.10 (Details im CHANGELOG.md, Abschnitt 0.0.11): der Host liest `[[frontend]]` (die Liste) der `scaffold.toml` eines Programms und auch die alte einzelne Tabelle `[frontend]`; v0.0.10 las nur die alte Tabelle, ein Paket mit der Liste gab `layout none named`. Gemessen in einem sauberen Fedora-45-Container mit dem Binary aus dem head 7e66a1bc: fs-tasks 0.0.13 (Liste) und fs-tasks 0.0.12 (alte Tabelle) öffnen beide das Layout `forms/board.toml`. Außerdem in dieser Version: Kalendernamen im Fenster, die Einstellungen des Aussehens (`fs.look.*`), das Fenster startet die Module, die ein Modul braucht, Korrekturen an Dialogen und am Aufgaben-Board, Windows-Tests und Update-Hook, und Pins in der FreeSynergy-Net-Kette angehoben. Der Code wurde mit Hilfe von Claude (Anthropic) geschrieben.

Ehrlicher Hinweis: Sitzung, Hilfe, MCP und Update-Quelle sind noch Platzhalter (`--check-system` meldet sie gelb). Der Host findet und startet unter Windows noch keinen Modul-Dienst; Programme mit Modulen laufen dort noch nicht. Vorabversion, nicht für den Produktivbetrieb.
