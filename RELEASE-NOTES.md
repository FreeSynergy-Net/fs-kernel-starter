# fs-starter v0.0.12

**Arbeitsversion**

Das ist eine Arbeitsversion von FreeSynergy, gedacht zum Ausprobieren. Sie ist bisher nur oberflächlich getestet; die gründliche Sicherheitsprüfung steht noch aus. Vieles kann sich noch ändern, auch die Art, wie Daten gespeichert werden – Daten aus dieser Version überstehen ein Update möglicherweise nicht. Vertrau ihr deshalb nichts an, was du nicht verlieren darfst. Fällt dir etwas auf, freuen wir uns über deine Rückmeldung.

**Working version**

This is a working version of FreeSynergy, meant for trying things out. So far it has only been tested lightly; the thorough security review is still to come. A lot can still change, including how data is stored – data from this version may not survive an update. Please do not trust it with anything you cannot afford to lose. If you notice something, we are glad to hear from you.

What is new since v0.0.11 (details in CHANGELOG.md, section 0.0.12): the libraries come as versions of the registry `freesynergy` (fs-rpc 0.3, fs-interfaces and fs-module 0.5, fs-types 0.1) and fs-forms e012d710 (empty state "new board", the form `settings`); the groups of the form `settings` show words instead of raw ids; `AppSettings` (the answer of `app.settings`) gathers the settings files of the installed modules and programs through the system places check. It is not wired to a window yet.

Honest note: session, help, MCP and the update source are still placeholders (`--check-system` reports them yellow). The host does not find or start a module service on Windows yet; programs with modules do not run there. This is a pre-release, not for production use.

Neu seit v0.0.11 (Details im CHANGELOG.md, Abschnitt 0.0.12): die Bibliotheken kommen als Versionen des registry `freesynergy` (fs-rpc 0.3, fs-interfaces und fs-module 0.5, fs-types 0.1) und fs-forms e012d710 (Leerzustand "Neues Board", die Form `settings`); die Gruppen der Form `settings` zeigen Woerter statt roher Ids; `AppSettings` (die Antwort von `app.settings`) sammelt die Einstellungsdateien der installierten Module und Programme ueber die Pruefung der Systemorte. Noch an kein Fenster gebunden.

Ehrlicher Hinweis: Sitzung, Hilfe, MCP und Update-Quelle sind noch Platzhalter (`--check-system` meldet sie gelb). Der Host findet und startet unter Windows noch keinen Modul-Dienst; Programme mit Modulen laufen dort noch nicht. Vorabversion, nicht für den Produktivbetrieb.
