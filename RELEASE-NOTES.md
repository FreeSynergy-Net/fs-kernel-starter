# fs-starter v0.0.22

**Arbeitsversion**

Das ist eine Arbeitsversion von FreeSynergy, gedacht zum Ausprobieren. Sie ist bisher nur oberflächlich getestet; die gründliche Sicherheitsprüfung steht noch aus. Vieles kann sich noch ändern, auch die Art, wie Daten gespeichert werden – Daten aus dieser Version überstehen ein Update möglicherweise nicht. Vertrau ihr deshalb nichts an, was du nicht verlieren darfst. Fällt dir etwas auf, freuen wir uns über deine Rückmeldung.

**Working version**

This is a working version of FreeSynergy, meant for trying things out. So far it has only been tested lightly; the thorough security review is still to come. A lot can still change, including how data is stored – data from this version may not survive an update. Please do not trust it with anything you cannot afford to lose. If you notice something, we are glad to hear from you.

What is new since v0.0.17 (details in CHANGELOG.md, sections 0.0.18 to 0.0.22): settings come from the settings module (package `fs-module-settings`, recommended by the RPM); without it the host runs on the defaults. Only the installed settings program may change settings, every other window reads only. The package brings the built-in styles, and the window's style follows the setting `fs.look.style`. Program > Settings (Ctrl+,) inside another program stays locked. Until a later release, the settings module's door accepts global writes from any connection of the same OS user. Only the installed settings program offers changes in its window; that keeps programs honest, it is no wall. A date or time picked in a dialog now shows at once. Internal: newer forms and components libraries.

Honest note: session, help, MCP and the update source are still placeholders (`--check-system` reports them yellow). The host does not find or start a module service on Windows yet; programs with modules do not run there. This is a pre-release, not for production use. Written with AI help (Claude Sonnet 5.5).

Neu seit v0.0.17 (Details im CHANGELOG.md, Abschnitte 0.0.18 bis 0.0.22): Einstellungen kommen vom Einstellungs-module (package `fs-module-settings`, vom RPM empfohlen); ohne es läuft der Host mit den Voreinstellungen. Nur das installierte Einstellungs-Programm darf Einstellungen ändern, jedes andere Fenster liest nur. Das package bringt die eingebauten Stile mit, und der Stil des Fensters folgt der Einstellung `fs.look.style`. Programm > Einstellungen (Strg+,) innerhalb eines anderen Programms bleibt gesperrt. Bis zu einem späteren Release nimmt die Tür des Einstellungs-module globale Änderungen von jeder Verbindung desselben Betriebssystem-Benutzers an. Nur das installierte Einstellungs-Programm bietet in seinem Fenster Änderungen an; das hält Programme ehrlich, es ist keine Mauer. Ein im Dialog gewähltes Datum oder eine Uhrzeit erscheint jetzt sofort. Intern: neuere Forms- und Components-Bibliotheken.

Ehrlicher Hinweis: Sitzung, Hilfe, MCP und Update-Quelle sind noch Platzhalter (`--check-system` meldet sie gelb). Der Host findet und startet unter Windows noch keinen Modul-Dienst; Programme mit Modulen laufen dort noch nicht. Vorabversion, nicht für den Produktivbetrieb. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).
