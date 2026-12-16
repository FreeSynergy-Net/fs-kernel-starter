# fs-starter v0.11.0

**Arbeitsversion**

Das ist eine Arbeitsversion von FreeSynergy, gedacht zum Ausprobieren. Sie ist bisher nur oberflächlich getestet; die gründliche Sicherheitsprüfung steht noch aus. Vieles kann sich noch ändern, auch die Art, wie Daten gespeichert werden – Daten aus dieser Version überstehen ein Update möglicherweise nicht. Vertrau ihr deshalb nichts an, was du nicht verlieren darfst. Fällt dir etwas auf, freuen wir uns über deine Rückmeldung.

**Working version**

This is a working version of FreeSynergy, meant for trying things out. So far it has only been tested lightly; the thorough security review is still to come. A lot can still change, including how data is stored – data from this version may not survive an update. Please do not trust it with anything you cannot afford to lose. If you notice something, we are glad to hear from you.

What is new since v0.10.0 (details in CHANGELOG.md, section 0.11.0). Written with AI help (Claude Sonnet 5.5).

- A package in the installer has buttons: Install, Remove and Open (starts the installed program). Every one asks before it does anything. Installing needs a newer package module than 0.2.0, which is not released yet; with 0.2.0 Install stays greyed. Remove is shown, but every removal is refused for now. In the test run a rule allowed the install without asking, so the system's real password question has not been tried yet. A cancelled question shows no sentence yet.
- A double click on a row no longer empties the table lists. Opening a folder by double click does not work yet.
- Choosing dark in the settings now has an effect, also for one program only.
- Releases are signed with a named purpose.

Neu seit v0.10.0 (Details im CHANGELOG.md, Abschnitt 0.11.0). Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).

- Ein Paket im Installer hat Knöpfe: Installieren, Entfernen und Öffnen (startet das installierte Programm). Jeder fragt, bevor er etwas tut. Zum Installieren braucht es ein neueres Paket-Modul als 0.2.0, das noch nicht veröffentlicht ist; mit 0.2.0 bleibt Installieren ausgegraut. Entfernen wird angezeigt, aber jedes Entfernen wird zurzeit abgelehnt. Im Testlauf hat eine Regel das Installieren ohne Rückfrage erlaubt, die echte Kennwortfrage des Systems ist also noch nicht ausprobiert. Eine abgebrochene Frage zeigt noch keinen Satz.
- Ein Doppelklick auf eine Zeile leert die Tabellenlisten nicht mehr. Ein Ordner lässt sich per Doppelklick noch nicht öffnen.
- Die Wahl „dunkel“ in den Einstellungen wirkt jetzt, auch für nur ein Programm.
- Releases werden mit einem genannten Zweck signiert.

Honest note: session, help, MCP and the update source are still placeholders (`--check-system` reports them yellow). The host does not find or start a module service on Windows yet. A folder given with `--modules` or `--only-modules` is trusted like an installed one; the ownership check comes before V1. This is a pre-release, not for production use. Written with AI help (Claude Sonnet 5.5).

Ehrlicher Hinweis: Sitzung, Hilfe, MCP und Update-Quelle sind noch Platzhalter (`--check-system` meldet sie gelb). Der Host findet und startet unter Windows noch keinen Modul-Dienst. Ein mit `--modules` oder `--only-modules` angegebener Ordner wird wie ein installierter behandelt; die Besitzer-Prüfung kommt vor V1. Vorabversion, nicht für den Produktivbetrieb. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).
