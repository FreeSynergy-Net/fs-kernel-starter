# fs-starter v0.0.14

**Arbeitsversion**

Das ist eine Arbeitsversion von FreeSynergy, gedacht zum Ausprobieren. Sie ist bisher nur oberflächlich getestet; die gründliche Sicherheitsprüfung steht noch aus. Vieles kann sich noch ändern, auch die Art, wie Daten gespeichert werden – Daten aus dieser Version überstehen ein Update möglicherweise nicht. Vertrau ihr deshalb nichts an, was du nicht verlieren darfst. Fällt dir etwas auf, freuen wir uns über deine Rückmeldung.

**Working version**

This is a working version of FreeSynergy, meant for trying things out. So far it has only been tested lightly; the thorough security review is still to come. A lot can still change, including how data is stored – data from this version may not survive an update. Please do not trust it with anything you cannot afford to lose. If you notice something, we are glad to hear from you.

What is new since v0.0.13 (details in CHANGELOG.md, section 0.0.14): a module service that is still running from before a package update is no longer used (Linux): it is asked to save and to stop and the installed one is started; if that fails, the window asks you to log out and in again. This only helps once this version is installed, and it has not been tried in a real window (automated tests only). "+ Add card" on a page with several boards takes the chosen board (shown by a test of fs-forms, not in a real window). The layout of an installed program is also read from the folder where frontend packages put it. Called through a link named `fs-<name>`, the starter starts that program; no package installs such a link yet, and it has not been tried with a real installed link.

Honest note: session, help, MCP and the update source are still placeholders (`--check-system` reports them yellow). The host does not find or start a module service on Windows yet; programs with modules do not run there. This is a pre-release, not for production use. Written with AI help (Claude Sonnet 5.5).

Neu seit v0.0.13 (Details im CHANGELOG.md, Abschnitt 0.0.14): ein Modul-Dienst, der noch von vor einem Paket-Update läuft, wird nicht mehr benutzt (Linux): er wird zum Speichern und Beenden aufgefordert und der installierte gestartet; geht das nicht, bittet das Fenster, sich ab- und wieder anzumelden. Das hilft erst, wenn diese Version installiert ist, und wurde nicht in einem echten Fenster ausprobiert (nur automatische Tests). „+ Karte hinzufügen“ auf einer Seite mit mehreren Boards nimmt das gewählte Board (durch einen Test von fs-forms belegt, nicht in einem echten Fenster). Das Layout eines installierten Programms wird auch aus dem Ordner gelesen, in den frontend packages es legen. Über einen Link namens `fs-<name>` aufgerufen, startet der Starter dieses Programm; noch legt kein package so einen Link an, und mit einem echten installierten Link wurde es nicht ausprobiert.

Ehrlicher Hinweis: Sitzung, Hilfe, MCP und Update-Quelle sind noch Platzhalter (`--check-system` meldet sie gelb). Der Host findet und startet unter Windows noch keinen Modul-Dienst; Programme mit Modulen laufen dort noch nicht. Vorabversion, nicht für den Produktivbetrieb. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).
