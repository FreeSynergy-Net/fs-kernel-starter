# fs-starter v0.12.0

**Arbeitsversion**

Das ist eine Arbeitsversion von FreeSynergy, gedacht zum Ausprobieren. Sie ist bisher nur oberflächlich getestet; die gründliche Sicherheitsprüfung steht noch aus. Vieles kann sich noch ändern, auch die Art, wie Daten gespeichert werden – Daten aus dieser Version überstehen ein Update möglicherweise nicht. Vertrau ihr deshalb nichts an, was du nicht verlieren darfst. Fällt dir etwas auf, freuen wir uns über deine Rückmeldung.

**Working version**

This is a working version of FreeSynergy, meant for trying things out. So far it has only been tested lightly; the thorough security review is still to come. A lot can still change, including how data is stored – data from this version may not survive an update. Please do not trust it with anything you cannot afford to lose. If you notice something, we are glad to hear from you.

What is new since v0.11.0 (details in CHANGELOG.md, section 0.12.0). Written with AI help (Claude Sonnet 5.5).

- Install and Remove in the installer now wait until the work has ended, show that they are running, and then say how it ended. This was not yet tried with a real installation.

Neu seit v0.11.0 (Details im CHANGELOG.md, Abschnitt 0.12.0). Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).

- Installieren und Entfernen im Installer warten jetzt, bis die Arbeit zu Ende ist, zeigen, dass sie läuft, und sagen dann, wie sie ausgegangen ist. Mit einer echten Installation ist das noch nicht ausprobiert.

Honest note: session, help, MCP and the update source are still placeholders (`--check-system` reports them yellow). The host does not find or start a module service on Windows yet. A folder given with `--modules` or `--only-modules` is trusted like an installed one; the ownership check comes before V1. This is a pre-release, not for production use. Written with AI help (Claude Sonnet 5.5).

Ehrlicher Hinweis: Sitzung, Hilfe, MCP und Update-Quelle sind noch Platzhalter (`--check-system` meldet sie gelb). Der Host findet und startet unter Windows noch keinen Modul-Dienst. Ein mit `--modules` oder `--only-modules` angegebener Ordner wird wie ein installierter behandelt; die Besitzer-Prüfung kommt vor V1. Vorabversion, nicht für den Produktivbetrieb. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).
