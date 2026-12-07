# fs-starter v0.0.13

**Arbeitsversion**

Das ist eine Arbeitsversion von FreeSynergy, gedacht zum Ausprobieren. Sie ist bisher nur oberflächlich getestet; die gründliche Sicherheitsprüfung steht noch aus. Vieles kann sich noch ändern, auch die Art, wie Daten gespeichert werden – Daten aus dieser Version überstehen ein Update möglicherweise nicht. Vertrau ihr deshalb nichts an, was du nicht verlieren darfst. Fällt dir etwas auf, freuen wir uns über deine Rückmeldung.

**Working version**

This is a working version of FreeSynergy, meant for trying things out. So far it has only been tested lightly; the thorough security review is still to come. A lot can still change, including how data is stored – data from this version may not survive an update. Please do not trust it with anything you cannot afford to lose. If you notice something, we are glad to hear from you.

What is new since v0.0.12 (details in CHANGELOG.md, section 0.0.13): when the chosen record is deleted (for example the shown board), the window reads its lists again instead of keeping the old state (shown by automated tests); a failed re-read after a write is no longer silent (line on stderr and, through the newer fs-forms, in the status line); every read of a data source writes one line on stderr; newer libraries (fs-forms, fs-components 0.2.4 with the drawing toolkit Blinc 3.4, fs-rpc 0.4); the new toolkit version has not been checked in a real window.

Honest note: session, help, MCP and the update source are still placeholders (`--check-system` reports them yellow). The host does not find or start a module service on Windows yet; programs with modules do not run there. This is a pre-release, not for production use. Written with AI help (Claude Sonnet 5.5).

Neu seit v0.0.12 (Details im CHANGELOG.md, Abschnitt 0.0.13): wird der gewählte Datensatz gelöscht (zum Beispiel das gezeigte Board), liest das Fenster seine Listen neu, statt den alten Stand zu behalten (durch automatische Tests belegt); ein fehlgeschlagenes Neu-Lesen nach einem Schreiben bleibt nicht mehr stumm (Zeile auf stderr und, durch das neuere fs-forms, in der Statuszeile); jedes Lesen einer Datenquelle schreibt eine Zeile auf stderr; neuere Bibliotheken (fs-forms, fs-components 0.2.4 mit dem Zeichen-Toolkit Blinc 3.4, fs-rpc 0.4); die neue Toolkit-Version ist nicht in einem echten Fenster geprüft.

Ehrlicher Hinweis: Sitzung, Hilfe, MCP und Update-Quelle sind noch Platzhalter (`--check-system` meldet sie gelb). Der Host findet und startet unter Windows noch keinen Modul-Dienst; Programme mit Modulen laufen dort noch nicht. Vorabversion, nicht für den Produktivbetrieb. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).
