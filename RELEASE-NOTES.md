# fs-starter v0.0.17

**Arbeitsversion**

Das ist eine Arbeitsversion von FreeSynergy, gedacht zum Ausprobieren. Sie ist bisher nur oberflächlich getestet; die gründliche Sicherheitsprüfung steht noch aus. Vieles kann sich noch ändern, auch die Art, wie Daten gespeichert werden – Daten aus dieser Version überstehen ein Update möglicherweise nicht. Vertrau ihr deshalb nichts an, was du nicht verlieren darfst. Fällt dir etwas auf, freuen wir uns über deine Rückmeldung.

**Working version**

This is a working version of FreeSynergy, meant for trying things out. So far it has only been tested lightly; the thorough security review is still to come. A lot can still change, including how data is stored – data from this version may not survive an update. Please do not trust it with anything you cannot afford to lose. If you notice something, we are glad to hear from you.

What is new since v0.0.16 (details in CHANGELOG.md, section 0.0.17): command dialogs have inputs for date, date with time and time. One window can show several modules; a recommended module that is not installed is said openly. This host is on the new module contract and needs modules built on it (planning 0.6.0 or later). Settings do not open yet: Program > Settings (Ctrl+,) stays locked, because the UI library draws a second window without its styles.

Honest note: session, help, MCP and the update source are still placeholders (`--check-system` reports them yellow). The host does not find or start a module service on Windows yet; programs with modules do not run there. This is a pre-release, not for production use. Written with AI help (Claude Sonnet 5.5).

Neu seit v0.0.16 (Details im CHANGELOG.md, Abschnitt 0.0.17): Befehlsdialoge haben Eingaben für Datum, Datum mit Uhrzeit und Uhrzeit. Ein Fenster kann mehrere module zeigen; ein empfohlenes, aber nicht installiertes module wird offen genannt. Dieser Host ist auf dem neuen module-Vertrag und braucht module darauf (planning 0.6.0 oder neuer). Die Einstellungen öffnen noch nicht: Programm > Einstellungen (Strg+,) bleibt gesperrt, weil die UI-Bibliothek ein zweites Fenster ohne seine Stile zeichnet.

Ehrlicher Hinweis: Sitzung, Hilfe, MCP und Update-Quelle sind noch Platzhalter (`--check-system` meldet sie gelb). Der Host findet und startet unter Windows noch keinen Modul-Dienst; Programme mit Modulen laufen dort noch nicht. Vorabversion, nicht für den Produktivbetrieb. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).

---

For the next release (move up when it is written) / Für das nächste Release:

Until a later release, the settings module's door accepts global writes from any connection of the same OS user. Only the installed settings program offers changes in its window; that keeps programs honest, it is no wall.

Bis zu einem späteren Release nimmt die Tür des Einstellungs-module globale Änderungen von jeder Verbindung desselben Betriebssystem-Benutzers an. Nur das installierte Einstellungs-Programm bietet in seinem Fenster Änderungen an; das hält Programme ehrlich, es ist keine Mauer.
