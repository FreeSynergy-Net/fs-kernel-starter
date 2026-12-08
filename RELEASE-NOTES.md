# fs-starter v0.0.15

**Arbeitsversion**

Das ist eine Arbeitsversion von FreeSynergy, gedacht zum Ausprobieren. Sie ist bisher nur oberflächlich getestet; die gründliche Sicherheitsprüfung steht noch aus. Vieles kann sich noch ändern, auch die Art, wie Daten gespeichert werden – Daten aus dieser Version überstehen ein Update möglicherweise nicht. Vertrau ihr deshalb nichts an, was du nicht verlieren darfst. Fällt dir etwas auf, freuen wir uns über deine Rückmeldung.

**Working version**

This is a working version of FreeSynergy, meant for trying things out. So far it has only been tested lightly; the thorough security review is still to come. A lot can still change, including how data is stored – data from this version may not survive an update. Please do not trust it with anything you cannot afford to lose. If you notice something, we are glad to hear from you.

What is new since v0.0.14 (details in CHANGELOG.md, section 0.0.15): after a package update, a new start is no longer handed to a window that is still open from before the update (Linux). The window that is already open cannot be repaired by this: please close it. This was tried with a stand-in process, not with a real window or a real package update. A bare word is now the name of an installed program (`fs-starter tasks`); to open a file or folder of that name, write `./NAME` or `--description NAME`. A start that finds a window place held by a process of another user (Linux) is refused (tested with made-up process facts, not with a second user). Settings do not open yet: Program > Settings (Ctrl+,) stays locked, because the UI library draws a second window without its styles.

Honest note: session, help, MCP and the update source are still placeholders (`--check-system` reports them yellow). The host does not find or start a module service on Windows yet; programs with modules do not run there. This is a pre-release, not for production use. Written with AI help (Claude Sonnet 5.5).

Neu seit v0.0.14 (Details im CHANGELOG.md, Abschnitt 0.0.15): nach einem Paket-Update wird ein neuer Start nicht mehr an ein Fenster übergeben, das noch von vor dem Update offen ist (Linux). Das schon offene Fenster lässt sich damit nicht reparieren: bitte schließen. Ausprobiert mit einem Stellvertreter-Prozess, nicht mit einem echten Fenster oder einem echten Paket-Update. Ein bloßes Wort ist jetzt der Name eines installierten Programms (`fs-starter tasks`); für eine gleichnamige Datei oder einen Ordner `./NAME` oder `--description NAME` schreiben. Ein Start, der einen Fensterplatz von einem Prozess eines anderen Nutzers belegt findet (Linux), wird abgelehnt (mit erfundenen Prozess-Angaben getestet, nicht mit einem zweiten Nutzer). Die Einstellungen öffnen noch nicht: Programm > Einstellungen (Strg+,) bleibt gesperrt, weil die UI-Bibliothek ein zweites Fenster ohne seine Stile zeichnet.

Ehrlicher Hinweis: Sitzung, Hilfe, MCP und Update-Quelle sind noch Platzhalter (`--check-system` meldet sie gelb). Der Host findet und startet unter Windows noch keinen Modul-Dienst; Programme mit Modulen laufen dort noch nicht. Vorabversion, nicht für den Produktivbetrieb. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).
