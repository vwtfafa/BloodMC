# BloodMC — Maximales Audit & priorisierter Umsetzungsplan

**Datum:** 2026-12-30
**Repo:** `G:\BloodMC`, Branch `feat/lifecycle-console-backups` (HEAD `14727dc`)
**Audit-Modus:** nur lesend; diese Datei ist das einzige Schreibziel.
**Blood-Toolchain:** `blood 0.0.28 (#905363dd, store vintage #b6a0044a)` lokal installiert.
**Echt-Server für die Realitätsprüfung:** `G:\mc 26.4.1` (Paper 26.4.1 Build 93, generische `server.jar` 55,8 MB, Java 25, Port 25572, 36 Plugin-JARs, ~0,70 GB).

> **Wichtiger Befund zur Arbeitskopie:** Während des Audits wurde BMC-007 (Backups) von einem parallelen Agenten **in denselben Haupt-Worktree integriert** — zum Audit-Zeitpunkt uncommitted:
> `M src/state.blood`, `M src/update.blood`, `M src/view.blood`, `M src/worker.blood`, `?? src/backups.blood`, `?? src/backups_tests.blood` (Stand ~20:47).
> Die Integration war zum Audit-Zeitpunkt per `blood check` fehlerfrei und wird von `blood test --engine vm` erkannt (4 Backup-Tests). Die Zeilenangaben in diesem Plan beziehen sich auf diesen **aktuellen Arbeitsstand** (BMC-004 committed + BMC-007 uncommitted). Vor allen weiteren Arbeiten muss IMP-00 (Absicherung/Commit der BMC-007-Integration) erledigt werden.

## Aktueller Stand (2027-01-02)

Seit dem historischen und ergänzenden Audit ist BloodMC auf 0.2.0 / Blood 0.0.30 weitergewachsen:
Paper- und App-Downloads melden Fortschritt und unterstützen Abbruch; Content-Downloads tun dies ebenfalls,
mit Vorschau und Auswahl optionaler Abhängigkeiten vor der Installation. Die MCP-Laufzeit-Aktionen
`server.start`, `server.stop` und `backup.create` sind mit expliziter Bestätigung und Laufzeitsperre
implementiert. Das 0.0.30-ZIP-Update sowie die durchsuchbare Serverliste, Detailansicht,
Befehlspalette und Onboarding-/Startskript-Unterstützung sind enthalten. Dieser kurze Status ergänzt
das historische Audit unten; die nachfolgende ursprüngliche Auditierung bleibt unverändert.

---

## Aktueller Stand (2026-12-31, Commit `be6bca7`)

Dieser Abschnitt ergänzt das historische Audit vom 2026-12-30 (HEAD `14727dc`). Der komplette folgende Audit-Text bleibt unverändert als Historie erhalten; die Einordnung unten beruht auf einer Prüfung von `src/` und `.github/workflows/ci.yml` bei `be6bca7`.

### Umgesetzte IMP-Tasks (im Code verifiziert)

- **IMP-00 bis IMP-13:** vollständig umgesetzt. Belege: Exit-Historie/Reap/Neustart in `lifecycle.blood` (IMP-01); `done_is_auxiliary`/`job_is_auxiliary` und Poll-Pumpe in `state.blood`/`main.blood` (IMP-02); `ensure_server_not_live` + `ensure_backup_within_folder` + Restore-Checkbox (IMP-03); `atomic_write_text` + atomare EULA/Marker-Writes + `rollback_summary` (IMP-04); `curl_exit_hint`/`summarize_curl_stderr`/`curl_failure_message` und `--connect-timeout` in `net.blood` (IMP-05); `resolve_data_dir`/`probe_writable`/`choose_data_dir`, `std.sys.temp_dir()` und begrenzte Hilfsprozesse (IMP-06); `canonical_key`/`canonical_existing_key` in `registry.blood` (IMP-07); inkrementeller Log-Cursor/Ring in `lifecycle.blood` mit adaptivem Polling (IMP-08); Cancel-Flag, `ensure_not_cancelled`, Quit-Hinweis und begrenzter Worker-Shutdown (IMP-09); `java.blood` + `settings.blood` (IMP-10); Startup-Diagnose, Port-Preflight, konfigurierbarer Stop-Timeout und Restart-Flow (IMP-11); Console-Filter/Pause/Historie/Echo/Copy/Quick-Befehle (IMP-12); Profil-Rename/Duplikat/Remove inkl. sicherer Dateilöschung (IMP-13).
- **IMP-15, 16, 18, 20, 24, 27, 28 (A+B), 32, 35:** umgesetzt. Belege: `choose_version_file`, `is_newer_release`, `check_error`/`compat_warning` (IMP-15); `ListWorlds`/`default_world` + Welt-Picker (IMP-16); Backup-Profile, Rotation, Delete, Verify, Größenwarnung (IMP-18); `properties.blood` mit Validierung, Backup und Inline-Editor (IMP-20); `metacache.blood` mit Fingerprints, Worker-Integration und Invalidierung (IMP-24); `logview.blood` mit Paper-Log-Quelle und Ordner-Aktionen (IMP-27); `monitor.blood` + `slp.blood` für RAM/Uptime und SLP (IMP-28 Teil A+B; TPS/MSPT als optionaler Teil C bewusst offen); `mcp_server.blood` mit festem stdio-Toolset inkl. Aliase (IMP-32); CI mit `blood pkg fetch`, Linux-Check/Test, advisory Lint, Windows-Native-Tests, Build-Artefakt und Release-Veröffentlichung (IMP-35).
- **IMP-36 und 37:** teilweise umgesetzt. Die Testbasis umfasst inzwischen 11 Testdateien mit 114 Tests (u. a. MemFs-Szenarien für Backups, Profile, Properties und Metacache, Startup-/Monitor-/Hardening-Tests, Navigations-Render-Test); es fehlen weiterhin breite Render-Tests pro Seite mit gefülltem State (IMP-36). Das UI-Redesign hat Theme-Tokens und konsistente Karten/Hierarchie gebracht; Fokus/A11y, schmale Fenster und Feinschliff fehlen (IMP-37).
- **IMP-40:** mit diesem Doku-Update abgeschlossen (README, ROADMAP, ARCHITECTURE und dieser Status an `be6bca7` angeglichen).

### Teilweise umgesetzt

- **IMP-14:** Streaming-Dateihashes in 1-MiB-Chunks (`hash_file_sha256`/`hash_file_sha512`) und dateibasierte `DownloadPlan.staged_download`-Pläne sind vorhanden. Content-Installationen/-Updates zeigen jetzt Live-Bytefortschritt und können den curl-Prozess abbrechen; Paper- und Self-Updater-Downloads bleiben noch blockierend.
- **IMP-17:** Required-Dependencies werden transitive aufgelöst, vor dem Download in einer Install-Vorschau angezeigt und nach Bestätigung transaktional im selben Batch installiert. Optional-Dependencies werden in der Vorschau benannt und können einzeln gewählt werden; der ausgewählte Graph bleibt auf `MAX_DEPENDENCY_PLANS` begrenzt.

### Weiterhin offen

- **IMP-19** (geplante Backups), **IMP-21** (Spieler/Ops/Whitelist/Bans), **IMP-22** (Erststart-Assistent, `start.bat`-Import, automatisches Laden der Versionen), **IMP-23** (Home-Dashboard mit Attention-Items), **IMP-25** (Server-Detailansicht/IA-Rework), **IMP-26** (Befehlspalette/Kürzel), **IMP-29** (Port-/Firewall-/Geyser-/Online-Mode-Hinweise), **IMP-30** (Diagnose-/Support-Paket), **IMP-31** (Update-Signatur + Anti-Rollback + TEMP-Staging), **IMP-33** (MCP-Aktions-Tools + Runtime-Lock), **IMP-34** (MCP Streamable HTTP), **IMP-38** (Modrinth-Icon-Cache), **IMP-39** (i18n-Vorbereitung).

### Verbleibende Verbesserungen mit hohem Wert

1. **Backups streamen statt im RAM bauen:** `create_backup` liest jede Datei komplett (`Fs.read`), baut das gesamte `zip.Archive` im Speicher und schreibt erst am Ende `to_bytes` (`backups.blood:453-473`). Für große Server (>1 GB) ist das die größte verbleibende Speicher-/Stabilitätslast.
2. **JAR-Metadaten begrenzt lesen:** `detect_jar_contents` (`metadata.blood:219-227`) liest das komplette Server-JAR und `zip_text` (`content.blood:327-329`) jedes Plugin-JAR vollständig, nur um Manifest/`plugin.yml` zu lesen. Bounded Reads bzw. ein Inventar-Cache würden Scan und Start deutlich entlasten.
3. **Update-Vertrauenskette (IMP-31):** Ed25519-Signatur des Manifests plus Anti-Rollback/Sequenzprüfung in CI und Updater sowie ein `%TEMP%`-Staging-Fallback, wenn der EXE-Ordner nicht beschreibbar ist (`updater.blood:195-217` staged weiterhin neben der EXE).
4. **Download-Fortschritt und Abbruch (IMP-14-Rest):** Paper- und Self-Updater-Downloads laufen weiterhin blockierend über `Process.run`; die Content-Downloads haben Fortschritt und Prozessabbruch.
5. **Optionaler Dependency-Graph (IMP-17-Rest):** Die UI-Auswahl und der begrenzte Graph sind vorhanden; reale Projekt-Edges und sehr tiefe Zyklen brauchen noch breitere Integrationstests.
6. **Produktlücken:** Onboarding/`start.bat`-Import (IMP-22), Spieler-Verwaltung (IMP-21), Home-Dashboard (IMP-23), Server-Detailansicht (IMP-25), Befehlspalette (IMP-26), Backup-Zeitpläne (IMP-19), Hinweise (IMP-29), Diagnose-Paket (IMP-30), MCP Streamable HTTP (IMP-34), Icon-Cache (IMP-38), i18n (IMP-39).
7. **Modularisierung:** `view.blood` (~101 KB), `update.blood` (~74 KB), `content.blood` (~66 KB) und `worker.blood` (~31 KB) sind die Hotfiles mit den meisten Merge-Konflikten; eine Aufteilung (z. B. Seiten-Views, Content-Core/Dependencies/Updates, Update-Handler) würde parallele Arbeit erleichtern.
8. **Tests/Barrierefreiheit:** Render-Tests pro Seite mit realistisch gefülltem State (IMP-36) und A11y-/Schmal-Fenster-Pass (IMP-37) ergänzen.

---

## 1. Executive Summary

BloodMC 0.2 ist ein erstaunlich sauberes, sicherheitsbewusstes Projekt: Pfad-Containment für Modrinth-Inhalte, SHA-256/SHA-512-Verifikation, atomare Registry-Writes, Zip-Slip-Schutz im neuen Backup-Modul, ein bewusst kleiner Prozess-Footprint (ein Worker-Thread, unbeschränkte Channels) und eine gute Testbasis für reine Logik. Die Architektur (State/Msg/Job/Done + ein Worker + `apply`) ist für die aktuelle Funktionsbreite tragfähig.

Das Audit hat jedoch **drei echte P0-Bugs in der gerade fertigen Lifecycle-/Console-Funktion** gefunden, die im Echtbetrieb sofort treffen:

1. **Nach einem selbst beendeten/abgestürzten Server kann die UI ihn nicht mehr starten** — der tote `RunningServer`-Eintrag bleibt in `ServerManager.running` und `start_server` lehnt jeden Neustart mit *„This server is already running under BloodMC."* ab (`src/lifecycle.blood:49-51`, `101-114`).
2. **Die Poll-/Pending-Buchhaltung ist fehlerhaft:** automatische Console-Polls werden ohne `pending`-Zähler gesendet, aber jede `ConsoleLines`-Antwort dekrementiert `pending` (`src/main.blood:20`, `27-31`). Dadurch kann die Poll-Schleife bei Navigation weg von der Console vor dem Abschluss langer Jobs (Stop bis 20 s, Downloads bis 600 s, Backups) ausgehen; Ergebnisse und `console_busy`-Spinner bleiben hängen.
3. **Restore wird nicht gegen einen laufenden Server erzwungen** — die UI warnt nur als Text (`src/view.blood` Backup-Intro), aber `ConfirmRestore` (`src/update.blood:372`) und `restore_backup` (`src/backups.blood:640`) prüfen den Prozesszustand nicht. Ein Restore über einen laufenden Paper-Server hinweg kann Welt-/Plugin-Dateien teilweise überschreiben (Windows-Sperren) und einen halb restaurierten Stand erzeugen.

Dazu kommen die aus dem früheren Audit bekannten, noch offenen Robustheitspunkte (Quit/Join-Blockaden, `current_exe`-PowerShell ohne Timeout, stillschweigender CWD-Datenordner, nicht-atomare EULA-/Marker-Writes, grobe curl-Fehler, fehlende Download-Fortschritte, Pfad-Kanonisierung) sowie **neue** Befunde:

- **Backup-Speicherrisiko:** `create_backup` liest **jede Datei vollständig in den Speicher**, baut das gesamte ZIP im Speicher (`zip.Archive` + `to_bytes`) und schreibt dann (`src/backups.blood:366-389`). Beim 0,7-GB-Testserver mit 325 MB Plugins, 84 MB Libraries, 61 MB Cache und 66 MB BlueMap bedeutet das >1,5 GB RAM-Spitze; außerdem werden regenerierbare Ordner (`libraries`, `cache`, `versions`, `.paper`) und BlueMap-Kacheldaten jedes Mal mitgesichert.
- **Console-Tail liest alle 350 ms die komplette `console.log`** (`src/lifecycle.blood:168-176`), parst alle Zeilen und schickt die letzten 200 durch den Channel; die Datei rotiert nur beim Start bei >256 KiB (`:63`), kann also während einer langen Session groß werden. Kein Inkremental-Tail, kein Such-/Pause-/Copy-Modus, keine Autoscroll-Kontrolle; bei gestopptem Server wird unverändert weiter gepollt.
- **Stop-Timeout 20 s ist für den realen 35-Plugin-Server zu kurz:** Paper/Moonrise/Chunky/BlueMap brauchen beim Speichern teils deutlich länger (das echte `latest.log` zeigt *„Waiting 60s for chunk system to halt"* pro Dimension). Danach wird per Job-Objekt der ganze Prozessbaum getötet — potenzielle Weltinkonsistenz.
- **Java-Erkennung ist glücksabhängig:** Auf dem Testrechner ist `JAVA_HOME` auf JDK 25 gesetzt (richtig für MC 26.4.1), aber PATH-`java` ist **Java 17**. BloodMC nutzt aktuell nur `JAVA_HOME\bin\java.exe` bzw. PATH (`src/lifecycle.blood:27-31`, `src/main.blood:48-49`); ohne gesetztes `JAVA_HOME` würde der Start mit Java 17 scheitern, ohne dass die App vorher warnt. Der Speicher ist hart auf `-Xmx2048M` gesetzt (`src/worker.blood:77`), obwohl `start.bat` 3 G vorgibt.
- **Content-Update-Logik kann Downgrades als Update anbieten** (`src/content.blood:733`: `installed != id`), bricht die gesamte Update-Prüfung bei einem einzigen Netzfehler ab (`:728` mit `?`), löst keine Abhängigkeiten auf (`:483-493` sammelt nur IDs) und die Welt ist Freitext statt Picker (`src/update.blood:265`, `src/content.blood:515-519`).
- **MCP (BMC-008) ist noch nicht begonnen** (Worktree `G:\BloodMC-mcp` steht sauber auf dem alten Basis-Commit `bb99032`). Blood 0.0.28 trägt aber alles Nötige: `std.os.args`, `std.sys.Stdio` für stdio-JSON-RPC, das offizielle `http`-Paket mit `http.serve` (bindet fest an 127.0.0.1) für Streamable HTTP, `std.crypto` (Ed25519, SHA-256/512, inkrementelle Hasher) und `std.sys.Fs.lock_path` für eine Laufzeitsperre.

**Produktseitig** ist die App für einen technischen Erstnutzer bereits verständlich, aber weit von den Referenzen (Modrinth App, Pterodactyl/Wings, MCSManager) entfernt: kein Erststart-Assistent, keine Java-Hilfe, keine Server-Detailansicht, keine Spieler-/Properties-Verwaltung, keine Backup-Rotation/-Zeitpläne, keine echte Home-Aggregation, keine Befehlspalette, keine Log-Suche. Der Plan enthält **41 Tasks (IMP-00 … IMP-40)**, davon **4 P0, 14 P1, 16 P2, 7 P3**, jeweils mit konkreten Datei:Zeile-Bezügen, Blood-konformer Implementierung, Akzeptanzkriterien, Test-/CI-Weg, Worktree-Eignung und Konflikthinweisen.

### Verifikationsrealität auf diesem Rechner (wichtig für alle Agenten)

- `blood check` läuft lokal und war zum Audit-Zeitpunkt **grün**.
- `blood test --engine vm` führt auf dieser Maschine **nur reine Tests aus**: 10 bestanden, 13 Tests (alle mit `std.sys.Fs`/`ui.Scene`/`Process`-Effekten, inkl. MemFs- und Backup-Tests) werden mit *„host effects require native execution"* **abgelehnt**; der Lauf endet trotzdem mit Exit-Code 1 (`failed=0`, `refused=13`). Die Backup-Testdatei kommentiert das selbst so (`src/backups_tests.blood:3-4`).
- Konsequenz: Neue **reine Parser-/Logiktests** gegen die VM richten und gezielt mit `blood test --engine vm -k <name>` ausführen; alle Fs-/Prozess-/UI-Tests müssen über `blood check` plus **Linux-CI (`blood test`, clang vorhanden)** abgesichert werden. Native Windows-Tests laufen in CI aktuell **nicht** (der Windows-Job baut nur).
- Lokal ist kein clang/Windows-SDK für native Builds verfügbar; das gebaute `BloodMC.exe` gibt es im Repo nicht. E2E-Tests gegen `G:\mc 26.4.1` daher mit dem CI-Artifact oder einer CI-/GitHub-Runner-Windows-Instanz durchführen; **Restore-Tests niemals gegen den echten Server**, sondern mit MemFs/CI oder einer 1:1-Kopie in einem Temp-Ordner.

---

## 2. Top-Risiken und echte Bugs (mit Belegen)

### R-01 [P0] Neustart nach Server-Absturz/-Exit blockiert — toter Manager-Eintrag
`src/lifecycle.blood:49-51`:
```blood
if manager_index(m, directory).is_some() {
    fail failure("This server is already running under BloodMC.")
}
```
`refresh_server` setzt bei gefundenem Exit nur `exited = true` (`src/lifecycle.blood:103-111`), entfernt den Eintrag aber nie und ruft auch kein `close_exit`/`abort` auf. Damit bleibt (a) der Neustart über `start_server` dauerhaft gesperrt, solange nicht manuell „Stop" gedrückt wird (Stop räumt über `Vec.remove` + `abort` auf, `:135-149`), und (b) das lineare `IoChild`-Handle für selbst beendete Prozesse wird bis zum App-Ende nicht gereapt (`shutdown_all` räumt erst beim Beenden, `:154-165`). **E2E:** Server per Task-Manager/`taskkill /F /PID <java>` töten → UI zeigt „Stopped" → Start klicken → Fehler „already running".

### R-02 [P0] Poll-/Pending-Buchhaltung kann Ergebnisse und Spinner hängen lassen
`src/main.blood:17-41`: In der `collect`-Schleife wird **jedes** empfangene `Done` mit `if s.pending > 0 { s.pending -= 1 }` quittiert (`:20`). Automatische Console-Polls werden aber direkt und **ohne** `pending`-Erhöhung gesendet (`:27-31`, `let _ = jobs.try_send(Job.ConsolePoll …)`). Ihre `ConsoleLines`-Antworten können also `pending`-Tokens echter Jobs verbrauchen. Gleichzeitig halten nur `pending > 0` oder `console_active` die Poll-Kette am Leben (`:32-41`). Verlässt der Nutzer die Console-Seite während eines langen Jobs (z. B. `StopServer` mit bis zu 20 s Wartezeit, `src/lifecycle.blood:144`), kann die Kette bei `pending == 0` ausgehen; das späte `ServerStopped`/`Done` wird nicht mehr abgeholt, `console_busy`/`content_loading` bleiben im UI hängen, bis eine neue Aktion einen Poll auslöst. Zusätzlich sind die von `Nav`/`ConsoleSelect` per `submit` gezählten `ConsolePoll`-Jobs (`src/update.blood:43-51`, `189-197`) mit den ungezählten Auto-Polls vermischt — dieselbe Antwortart `ConsoleLines` hat zwei Buchhaltungswege.

### R-03 [P0] Restore ohne erzwungene Laufzeit-Prüfung; Pfad-Containment nur für ZIP-Einträge
Die neue Backup-Seite schreibt zwar als Hinweis *„Stop the Minecraft server before restoring"* (`src/view.blood`, `backups_page` Intro), aber `Msg.ConfirmRestore` (`src/update.blood:372` ff.) prüft keinen Laufzustand, und der Worker-Arm `RestoreBackup` (`src/worker.blood:181-188`) ruft direkt `restore_backup(directory, backup_path)` auf. `restore_backup` (`src/backups.blood:640-698`) merged per `copy_file` über den Live-Server (`merge_tree`, `:594-630`). Auf Windows sind laufende Welt-/Plugin-Dateien teilweise gesperrt; ein Fehler mitten im Merge hinterlässt einen Mischstand. Die ZIP-Eintrags-Pfade sind zwar gut gegen Zip-Slip gesichert (`safe_entry_rel`, `:478-504`), aber der **Archive-Pfad selbst** (`backup_file`) wird nicht auf das konfigurierte Backup-Root begrenzt — ein manipulierter `restore_path` (oder später MCP-Aufruf) kann jede lesbare ZIP als Restore-Quelle nutzen.

### R-04 [P1] Backup baut das gesamte ZIP im RAM und sichert regenerierbare Gigabyte-Ordner
`src/backups.blood:366-389`: für jede Datei `Fs.read(item.abs)` (ganz), `archive.put(...)`, dann `zip.Archive.to_bytes(archive)` (erneut alles) und `Fs.write`. Beim echten Server: 0,70 GB Daten (davon `plugins` 325 MB, `libraries` 84 MB, `cache` 61 MB, `bluemap` 66 MB, `versions` 30 MB, `world` 69 MB). Spitzen-RAM > 2× Archivgröße; dazu kommen keine Ausschlüsse für `libraries/`, `cache/`, `versions/`, `.paper/` (nur `.bloodmc*` und Backup-Artefakte, `:180-193`). Keine Rotation: Jeder Backup-/Pre-Restore-Vorgang erzeugt eine weitere große ZIP; Pre-Restore-Backups landen im selben Ordner wie die gewählten Backups (`:666`).

### R-05 [P1] App-Beenden/Update-Restart blockiert auf langen Jobs; keine Abbruch-Tokens
`src/main.blood:82-83`: `jobs.close(); Task.join_ok(worker)` — der Worker beendet seine aktuelle `run_job`-Ausführung vollständig, bevor die Schleife das geschlossene Channel bemerkt (`src/worker.blood:202-207`). Blockierend sein können: `Process.run` für den Ordnerdialog **ohne Timeout** (`src/worker.blood:49-61`), `current_exe()`-PowerShell ohne Timeout (`src/updater.blood:41-56`), curl mit bis zu 600 s (`src/net.blood:44`), `stop_server` 20 s (`lifecycle.blood:144`), Backup/Restore über GB-Daten. Es gibt kein `CancelToken`/`Atomic<bool>` bis in die Job-Schleifen; `Task.cancel` wird nicht genutzt. Schließt der Nutzer das Fenster während eines Downloads/Backups, bleibt der Prozess sichtbar hängen (bekannt als M-3/M-10).

### R-06 [P1] Datenordner fällt stillschweigend auf CWD-relatives `.bloodmc` zurück
`src/worker.blood:4-13`: schlägt `current_exe()` fehl (PowerShell langsam/fehlt/Ausführungsrichtlinie), wird `".bloodmc"` relativ zum aktuellen Arbeitsverzeichnis verwendet. Fehlt die Registry dort, liefert `load_registry_file` für nicht existente Datei eine **leere** Registry ohne Fehler (`src/registry.blood:25-26`); der Nutzer sieht nach App-Start aus einem anderen CWD heraus eine leere Serverliste („Daten weg"). Es gibt keinen Schreibtest des gewählten Ordners und kein `%LOCALAPPDATA%`-Fallback (bekannt als M-9). Zusätzlich läuft `data_dir()` mit dem PowerShell-`current_exe`-Aufruf bereits **vor dem ersten Fensterframe** (`src/main.blood:46-56`) — ein langsamer PowerShell-Start verzögert den Fensterstart ohne Feedback.

### R-07 [P1] Console-Tail: Gesamt-Datei alle 350 ms, kein Inkremental, kein Backoff, `\r`-Reste
`src/lifecycle.blood:168-176`: `read_optional(path)` liest die ganze Datei, `text.lines()` erzeugt alle Zeilen, dann werden die letzten 200 geklont. Aufruf alle ~350 ms bei geöffneter Console (`src/main.blood:36-38`), auch wenn der Server gestoppt ist. Java/Windows-Logs können `\r\n` enthalten; `lines()` lässt ggf. ein trailing `\r` stehen (Darstellungsartefakte). Die Rotation bei 256 KiB erfolgt nur beim Start (`lifecycle.blood:61-68`), nicht im laufenden Betrieb.

### R-08 [P1] Stopp-Timeout und Speicher/JVM-Argumente passen nicht zum realen Server
`src/lifecycle.blood:144`: fest 20 s bis zum `abort` (Prozessbaum-Kill über Windows Job Object, vgl. std-Doku zu `IoChild.abort`). Der echte Server loggt lange Save-/Chunk-Haltephasen (*„Waiting 60s for chunk system to halt"*). Der Heap ist fest verdrahtet: `-Xms512M` (`lifecycle.blood:72`) und `-Xmx2048M` aus `src/worker.blood:77`; die reale `start.bat` nutzt `-Xms1G -Xmx3G` plus `-Duser.language/en`. Keine Aikar-Flags, keine konfigurierbaren JVM-Argumente, keine Java-Kompatibilitätsprüfung.

### R-09 [P1] Java-Erkennung nur JAVA_HOME/PATH; PATH-Java ist auf dem Testrechner v17
`src/lifecycle.blood:27-31` + `src/main.blood:48-49`: mehr nicht. Realität `G:\mc 26.4.1\start.bat:3-5`: erst `%JAVA_HOME%\bin\java.exe`, dann fest `C:\Program Files\Microsoft\jdk-25.0.5.103-hotspot\...`, dann `java`. Auf dem Audit-Rechner ist `JAVA_HOME` zwar gesetzt (JDK 25, mit trailing `\`), aber PATH `java` = **17.0.12** (Oracle javapath). Ohne JAVA_HOME würde BloodMC Java 17 starten; Paper 26.4.1 benötigt deutlich neueres Java (die `start.bat` erzwingt JDK 25). Der Fehler erscheint erst im Console-Log, weil `ServerStarted` nach erfolgreichem `spawn` optimistisch „running (PID)" meldet (`src/update.blood:440-447`), auch wenn Java sofort mit `UnsupportedClassVersionError`/Portkonflikt exitet.

### R-10 [P1] Content-Update-Logik: Downgrade-Fehlalarm, ein Netzfehler bricht alles ab, keine Datei-/Abhängigkeitsqualität
- `src/content.blood:733`: `items[i].update_available = installed != id` — jede andere neueste kompatible Version (auch älter als die installierte Beta/neuere Version) gilt als Update (M-7).
- `src/content.blood:720-739`: für **jeden** Managed-Plugin-Eintrag ein serieller curl-Aufruf (`:728` mit `?`); ein Einzelfehler verwirft die ganze Liste; bei 36 Plugins sind das bis zu 36 sequenzielle HTTPS-Aufrufe mit je 45 s Timeout (`src/net.blood:28`).
- `find_compatible_version` (`:137-156`) verlangt exakten MC-Versions-String (`:145`) und nur `release` (`:140-143`); bei zukünftigen/Snapshot-Versionen wie 26.4.1 kann das trotz lauffähiger Plugins „keine kompatible Version" bedeuten.
- Dateiauswahl: `primary_file` (`:425-434`) nimmt das als primary markierte oder erste File; Sources/Javadoc/Classifier werden nicht ausgeschlossen (M-5).
- Abhängigkeiten werden zwar gelesen (`:483-493`), aber weder nach `dependency_type` gefiltert noch aufgelöst/installiert (M-6).
- Welt ist Freitext (`src/state.blood:161` `world = "world"`, UI `src/view.blood:390-395`, Übernahme `src/update.blood:265`); `metadata.worlds` und `discover_worlds` (`content.blood:316-323`) werden nicht für einen Picker genutzt (M-8). Auf dem Testserver liegt die Nether/End-Dimension unter `world` (Log: `ServerLevel[world]/minecraft:the_nether`), es gibt kein `world_nether`-Geschwister — der Picker muss `level-name` bevorzugen, nicht nur Ordner mit `level.dat`.

### R-11 [P1] Nicht-atomare EULA- und Marker-Writes; Rollback-Fehler werden verschwiegen
`src/paper.blood:232-234` (`accept_eula` direkt `write_text_file`) und `:224` (`.bloodmc-paper-build` direkt). `write_text_file` (`:154-156`) ist ein einfacher Direkt-Write; ein Abbruch mitten im Schreiben kann eine korrupte `eula.txt` erzeugen (M-11). Die Registry nutzt dagegen vorbildlich `Fs.write_atomic` (`src/registry.blood:37`). Der Content-Rollback schluckt Kopierfehler (`src/content.blood:580`, `:594`) und meldet trotzdem „rolled back" (`:684-686`); die Erfolgs-/Fehleraussage ist dann unehrlich.

### R-12 [P2] curl-Fehlerdetails gehen verloren
`src/net.blood:18-24`: `std.sys.Nonzero { .. } => fail "the server could not be reached or returned an error"`; `output.stderr` wird komplett ignoriert, `--fail-with-body`/`--connect-timeout` fehlen. Damit sind HTTP 429/403/404, TLS-Fehler, Proxy- und Timeout-Ursachen für Nutzer und Support nicht unterscheidbar (M-12).

### R-13 [P2] Duplikatserkennung ohne Pfad-Kanonisierung
`src/registry.blood:19-23` normalisiert nur Slashes, Case und einen trailing Slash. `..`, `.`, doppelte Separatoren, Windows-Trailing-Dots/-Spaces und Symlinks werden nicht aufgelöst (M-16). `G:\BloodMC\..\mc` und `G:\mc` gelten als verschieden. Blood bietet `std.path.resolve` und `std.os.physical_path` (`std/sys/fs/physical_path.blood:150`).

### R-14 [P2] Speicherlast durch Ganz-Datei-Lektüren bei Scan/Hash/Download
- `src/metadata.blood:200`: `detect_jar_contents` liest das komplette Server-JAR (55,8 MB) für Manifest/Paperclip-Erkennung; jeder `ScanServer`/Start/Update-Scan zahlt das.
- `src/content.blood:255` + `:286-291`: `zip_text` liest **jedes Plugin-JAR vollständig** ein, nur um `plugin.yml` zu lesen; beim echten Server 325 MB über 36 JARs.
- `src/content.blood:437-449` (`fetch_bytes`), `src/paper.blood:132-148`, `src/updater.blood:185-192`: Downloads werden komplett in den Speicher gelesen und gehasht (Content bis 256 MiB, Updater bis 300 MiB). Blood hat einen inkrementellen `std.crypto.Sha256` (`new/update/finish`) und `Fs.read_exact_at` (`std/sys/fs.blood:1489`) bzw. `read_regular_bounded` (`:2075`).

### R-15 [P2] Keine Profil-Umbenennung/-Löschung; „Backend"-Begriff in der UI
`ServerProfile`-Registry kennt nur `register_profile` (`src/registry.blood:40-57`); es gibt keine Rename/Remove-Funktion und keine UI (N-14). Die Home-Stat-Card heißt weiterhin „Backend" (`src/view.blood:126`), obwohl es keinen Backend-Prozess mehr gibt (N-11). `page_description(.Console)` ist veraltet („Live process output will arrive with Minecraft Core.", `src/state.blood:29`), obwohl die Console fertig ist; die alte `placeholder_page` ist für Console tot (wird nur noch für nichts verwendet, `src/view.blood:534` alt).

### R-16 [P2] Self-Update: Vertrauenswurzel und Downgrade-Schutz fehlen
`src/updater.blood:70-109`: SHA-256 und Manifest kommen aus demselben GitHub-Release wie die EXE; wer das Release/den Account kompromittiert, liefert ein gültiges Manifest (`:80-86`). Keine Signaturprüfung (M-17), keine monotone Versions-/Sequenzprüfung (`:88` vergleicht nur Commit-Hash). Der Staging-Pfad liegt im EXE-Ordner (`:183`); bei Installation in `Program Files` schlägt der Schreibversuch ohne Admin fehl, ohne TEMP-Fallback. Der Swap-Helper (`:114-142`) erstellt zwar ein Backup, rollt aber bei einem Absturz der neuen Version nicht automatisch zurück.

### R-17 [P2] Console-Bedienungslücken (UX-Redesign-Abweichung)
`src/view.blood:469-532`: Die Ausgabe ist eine neu aufgebaute Liste aus bis zu 200 `v.text`-Zeilen pro Poll (`:517-523`), ohne Suche/Filters, Pause, Autoscroll-Schalter, Copy oder Zeilenauswahl; beim Nachrücken des Tail-Fensters ändern sich die Zeilen unter einer Scroll-Position — Hochscrollen zum Lesen ist im laufenden Betrieb zwecklos. Der Befehl wird beim Absenden sofort aus dem Feld gelöscht (`src/update.blood:218`); schlägt das Schreiben fehl, ist die Eingabe verloren. Keine Befehlshistorie, kein Echo des gesendeten Befehls, keine Schnellbefehle.

### R-18 [P3] CI-Lücken für Windows-spezifischen Code
`.github/workflows/ci.yml`: Linux-Job macht `blood check` + `blood test` (`:27-30`); der Windows-Job installiert Blood, prüft clang und baut nur die EXE (`:38-69`) — **kein `blood test`/`blood check`** auf Windows, obwohl Lifecycle/Prozess/Pfade Windows-spezifisch sind. Der Linux-Test-Job führt kein `blood pkg fetch` aus (nur der Windows-Build, `:62`); ein neues `http`-Dependency (MCP) muss dort explizit geholt werden. Kein UI-Render-Test mit reich gefülltem State (der einzige Navigations-Test `src/tests.blood:256-283` rendert fast leere Seiten und klickt nur durch).

### R-19 [P3] Kleinere, aber echte Befunde
- `src/main.blood:4`: `try_send`-Fehler (Channel geschlossen) wird ignoriert, aber der Aufrufer hat ggf. schon `loading=true` gesetzt — im Shutdown-Fall unkritisch, aber kein sauberer Pfad.
- `src/worker.blood:148`: für Datapacks wird auch ein leerer String zu `Some("")`; die Folgeprüfung fängt es mit „Invalid world name" ab (`content.blood:515-517`), aber der Pfad ist unnötig.
- `src/content.blood:523-524`: `relative_to(root, real)` nach `path.resolve(parent)` — `std.path.resolve` ist lexikalisch; Case-/Symlink-Kanonisierung erfolgt nicht (siehe R-13).
- `src/backups.blood:17-18`: ZIP-Limits auf 8 TB gesetzt — effektiv keine Schranke mehr; ein beschädigtes/riesiges Archiv kann den Prozess speicherseitig töten, bevor die Limits greifen (das ZIP wird ohnehin ganz gelesen, `:509-513`).
- `src/metadata.blood:252-254`: `level_name` akzeptiert nur Namen ohne `/`/`\\`; das ist korrekt für `level-name`, aber die Welt-Suche (`:255-260`) doppelt Ordner mit `level.dat`; auf dem echten Server gibt es Dimensionen ohne eigenes `level.dat`-Geschwister — für Datapacks ist trotzdem der `level-name`-Ordner der richtige.
- `README.md:9` und `docs/ROADMAP.md:9` nennen Console/Backups noch „placeholders" — nach diesem Branch überholt.

---

## 3. Blood-0.0.28-API-Realitätscheck (keine erfundenen APIs)

Quellen: `blood show`, `blood map`, Guides in `G:\Blood\share\blood\guide\`, Blood-Monorepo im Cache (`...\pkgs\git\a948e0a4….git`, per `git --git-dir … show HEAD:<pfad>`).

| Bedarf | Verifizierte API / Befund | Quelle |
|---|---|---|
| Prozess-Timeouts | `std.sys.Command.timeout_ns: u64` (Feld, `0` = kein Budget); bei Ablauf wird die Gruppe gekillt und `Process.run` scheitert mit `IoError(TimedOut)`. Setzen: `cmd.timeout_ns = 10_000_000_000`. | `std/sys/process.blood:2-26`, `process/spawn.blood:14,198` |
| Child-Steuerung | `IoChild.try_wait`, `wait_within(ns) -> Option<Exit>`, `write_all`, `close_exit(move)`, `abort(move)` (killt Gruppe/Baum; Windows: `own_group=true, detached=false` → Job Object mit Kill-on-close), `detach`, `read_stdout_within`. | `std/sys/process/capture.blood:493-820` |
| Spawn-Optionen | Felder exakt: `stdin, stdout, stderr, own_group, reset_sigpipe, detached`. **Kein** Fenster-Hide-Flag; `Process.run` kapselt die Streams (Windows-Fensterflackern im E2E prüfen). | `capture.blood` / `blood show std.sys.SpawnOptions` |
| Atomare Dateischreibs | `std.sys.Fs.write_atomic(path, [u8])` wird bereits genutzt. | `std/sys/fs.blood:1455` |
| Dateisperren | `Fs.lock_path(path, kind=.Exclusive) -> Fs.Lock`, `try_lock_path`, `lock_path_within`, `Fs.Lock.release(move)`. | `std/sys/fs/lock.blood:129-206` |
| Bounded/Range-Read | `Fs.read_regular_bounded(path, max) -> Bytes`; `Fs.open_os(OsPath, OpenHow) -> Fd` + `Fs.read_exact_at(fd, at, len) -> Vec<u8>`. | `fs.blood:1489,2075,1108` |
| Physischer Pfad | `std.os.physical_path(path) -> str needs { std.os.Libc }` (Windows-Implementierung vorhanden). | `std/sys/fs/physical_path.blood:150` |
| Streaming-Hash | `std.crypto.Sha256.new()`, `.update(data)`, `.finish() -> [u8;32]`; ebenso sha512. | `std/crypto/sha256.blood:39-165` |
| CLI-Argumente | `std.os.args() -> Vec<str> needs { std.sys.Env }` (für `BloodMC.exe mcp`/`mcp-http`). | `std/os.blood:512` |
| stdio (MCP) | `std.sys.Stdio` Service: `read_in(mut Bytes) -> u64`, `read_all_bytes(cap)`, `write_out([u8])`, `eprintln(str)`. | `std/sys/host.blood:484`, `sys/host` Stdio-Trait |
| HTTP-Server (MCP) | Offizielles Paket `http` (`blood pkg add http`): `http.serve(port)` bindet **nur 127.0.0.1**; manueller `layer App.X: http.App` mit `routes`/`handle`; `@derive(http.Api)`; Tests mit `http.Call.Loopback`; `http.ServeOptions`, Body-/Head-Limits. **Warnung:** Blood-TLS ist unaudited — für Loopback-HTTP ohne TLS unkritisch. | `pkg/http/README.md`, `pkg/http/server/app_service.blood:845` |
| JSON-RPC | `std.json.Value.parse`, `get_view`, `at_view`, `as_str/as_u64/as_bool`; ein Streaming-`Framer` existiert (für newline-JSON nicht nötig). | `std/json/framer.blood` |
| Timer/Poll | `ui.Cmds.after(Duration, Msg)`; für permanente Timer: `ui.app.Runner` + `Shell.every(name, Duration, Msg)`. | `pkg/ui/app.blood:97`, `pkg/ui/app/sinks.blood:218` |
| Tasks/Cancel | `std.tasks.CancelSource`/`CancelToken`, `with_timeout(d){…}`, `Task.cancel(move t)` (cancelt+joint), `Task.is_finished`; `Channel.close` weckt `recv`. | Guide `concurrency.md:17-48` |
| ZIP | `zip.Archive.new/put/to_bytes`, `from_bytes(_with)`, `entries()`, `bytes_at(i, opts)`, `zip.Options` (Caps), `zip.Method.{Stored,Deflated}`. | genutzt in `src/backups.blood`, `src/content.blood` |
| UI | `v.field` (einzeilig), `v.text_field` (voll), `v.editor` (mehrzeilig mit `SharedDocument`), `v.scroll`, `v.image(key, size, ImageId)` — letzteres braucht hochgeladene `ImageId`; **kein einfacher Dateipfad-Image-Loader** und **keine öffentliche Text-Clipboard-API** (nur `ui.desktop.clipboard_write_files/png`). Copy-Text daher über `Set-Clipboard`-Prozess oder ein `editor`-Feld. | `pkg/ui/view.blood:2749,2846,3178`; `pkg/ui/desktop/desktop.blood:160-171` |
| Zeit | `std.time.millis/seconds(n)`, `Timer`, `Timestamp`, `format_rfc3339` (schon in `view.blood` Backup-Zeit genutzt). | `std/time.blood` |
| Tests | Reine Tests ohne Effekte laufen VM; `provide { std.sys.MemFs, std.sys.Clock.Test, std.sys.Process.Test }` für Fs/Prozess-Szenarien (nativ); `ui.Scene.open<Msg>` + `ui.FakeShell` für Render-Tests (nativ). | `src/backups_tests.blood:100-120`, Guide `testing.md` |

**Nicht verfügbar / bewusst vermeiden:** beliebige Shell-Ausführung als MCP-Tool; erfundene HTTP-/Clipboard-/Image-Pfad-APIs; direkte `kill(pid)`-Annahmen auf Windows (stattdessen `IoChild`/Job Object oder best-effort Port-Prüfung).

---

## 4. Task-Tabelle (Priorität, Aufwand, Welle, Worktree)

Aufwand: S ≤ ~0,5 Tag, M ~1–2 Tage, L ≥ 3 Tage (inkl. Tests/CI/E2E). „WT" = eigener Worktree sinnvoll? „ja (neue Datei)" bedeutet: Modul + reine Tests können isoliert entstehen; die gemeinsame State/Worker/Update/View-Integration danach sequenziell.

| ID | Titel | Kat. | Prio | Aufwand | Welle | WT |
|---|---|---|---|---|---|---|
| IMP-00 | BMC-007-Integration sichern (Commit, Check, CI, E2E-Backup) | Infra | P0 | S | W0 | nein (im aktuellen WT) |
| IMP-01 | Neustart nach Exit/Absturz + Reap toter Child-Handles | Bug | P0 | S | W1 | ja (lifecycle.blood) |
| IMP-02 | Poll-/Pending-Buchhaltung, Poll-Kick, Busy-Keepalive | Bug | P0 | M | W1 | nein (main/update) |
| IMP-03 | Restore-Laufzeit-Guard, Pfad-Containment, ehrliche Fehler | Sicherheit/Bug | P0 | S | W1 | teilweise (backups/worker/update/view) |
| IMP-04 | Atomare EULA-/Marker-Writes + ehrliche Rollback-Fehler | Bug/Sicherheit | P1 | S | W1 | ja (paper/util/content) |
| IMP-05 | curl-Fehlerdetails, Connect-Timeout, Exit-Codes | Bug | P1 | S | W1 | ja (net.blood) |
| IMP-06 | Datenordner-Schreibtest + LOCALAPPDATA-Fallback + PS-Timeouts | Bug/UX | P1 | M | W1 | teilweise |
| IMP-07 | Pfad-Kanonisierung für Duplikatserkennung (M-16) | Bug/Sicherheit | P1 | S | W1 | ja (registry/util) |
| IMP-08 | Inkrementeller Console-Tail/Ring, CRLF, adaptives Polling | Bug/Performance | P1 | M | W1 | teilweise (lifecycle/worker/main) |
| IMP-09 | Quit/Join entschärfen, Cancel-Flag, Timeout-Budgets (M-3) | Bug/Infra | P1 | L | W2 | nein (main/worker) |
| IMP-10 | Java-Erkennung/-Empfehlung + Runtime-/Speicher-Einstellungen | Feature | P1 | M | W2 | ja (java.blood + settings) |
| IMP-11 | Startup-Diagnose, konfigurierbarer Stop-Timeout, Port-Preflight | Feature/Bug | P1 | M | W2 | teilweise (lifecycle) |
| IMP-12 | Console-UX: Historie, Echo, Filter, Pause, Copy, Schnellbefehle | UX/Feature | P2 | M | W3 | nein (view/update/state) |
| IMP-13 | Serverprofile umbenennen/löschen/duplizieren (N-14) | Feature/UX | P1 | M | W2 | nein (registry + 4 Hotfiles) |
| IMP-14 | Download-Härtung: Streaming-Hash, Datei-Pläne, Fortschritt/Abbruch (M-15) | Feature/Infra | P1 | L | W3 | teilweise (net/content/paper/updater) |
| IMP-15 | Content-Korrektheit: M-5 Dateiwahl, M-7 Downgrade, Fehler-Toleranz | Bug/Feature | P1 | M | W2 | ja (content.blood) |
| IMP-16 | Welt-Picker aus `level-name`/Metadaten (M-8) | UX/Feature | P2 | S | W2 | teilweise |
| IMP-17 | Plugin-Abhängigkeiten auflösen/installieren (M-6) | Feature | P2 | L | W3 | ja (content/deps) |
| IMP-18 | Backup-Härtung: Profile/Ausschlüsse, Rotation, Löschen, Verify | Feature/Bug | P1 | M | W2 | ja (backups.blood) |
| IMP-19 | Geplante Backups + Aufbewahrungsregeln | Feature | P3 | M | W3 | nein (Timer/State) |
| IMP-20 | server.properties-Editor mit Validierung | Feature | P2 | M | W3 | ja (properties.blood) |
| IMP-21 | Spieler/Ops/Whitelist/Ban-Verwaltung | Feature | P2 | L | W3 | ja (players.blood) |
| IMP-22 | Erststart-Assistent + start.bat-Import + Auto-Versionen | UX/Feature | P2 | M | W2 | ja (startscript.blood) |
| IMP-23 | Home-Dashboard: Attention-Items, Server-Karten, letzte Backups | UX/Feature | P2 | M | W3 | nein (view/update/state) |
| IMP-24 | Metadaten-Cache + Fingerprint-Invalidierung (BMC-002) | Infra/Feature | P2 | M | W2 | ja (metacache.blood) |
| IMP-25 | Server-Detailansicht / IA-Rework (Karten → Detail-Tabs) | UX | P2 | L | W3 | nein (view/state) |
| IMP-26 | Befehlspalette + Tastaturkürzel | Feature/UX | P3 | M | W3 | teilweise |
| IMP-27 | Log-Viewer für `logs/latest.log` + Ordner öffnen | Feature | P2 | S | W2 | ja (logview in lifecycle) |
| IMP-28 | Monitoring: RAM/Uptime/Port/SLP, optional TPS/MSPT | Feature | P3 | L | W3 | ja (monitor.blood) |
| IMP-29 | Port-/Firewall-/Geyser-/Online-Mode-Hinweise | Feature/UX | P3 | S | W3 | ja (hints.blood) |
| IMP-30 | Diagnose-/Support-Paket (redigiertes ZIP) | Feature/Infra | P2 | M | W3 | ja (diagnostics.blood) |
| IMP-31 | Update-Signatur (Ed25519) + Anti-Rollback + TEMP-Staging | Sicherheit/Infra | P1 | L | W3 | teilweise (updater/CI) |
| IMP-32 | MCP stdio: Skeleton, JSON-RPC, read-only Tools (BMC-008) | Feature/Sicherheit | P1 | L | W3 | ja (mcp*.blood + main) |
| IMP-33 | MCP-Aktions-Tools + Confirmation-Gates + Runtime-Lock | Feature/Sicherheit | P2 | L | W3 | ja (mcp_tools + lifecycle lock) |
| IMP-34 | MCP Streamable HTTP (127.0.0.1, Bearer-Token, Origin) | Feature/Sicherheit | P2 | L | W3 | ja (mcp_http.blood) |
| IMP-35 | CI: Windows-Tests, `pkg fetch`, Lint, Artefakte | Infra | P2 | S | W2 | ja (ci.yml) |
| IMP-36 | Testausbau: UI-Render pro Seite, Lifecycle-Pure, Backup-E2E | Test/Infra | P1 | M | W1/W2 | ja (tests) |
| IMP-37 | Theme-Tokens, Fokus/Schwelle, schmale Fenster, A11y | UX | P3 | M | W3 | nein (view) |
| IMP-38 | Modrinth-Icon-Caching/-Anzeige | Feature/UX | P3 | M | W3 | ja (iconcache) |
| IMP-39 | i18n-Fähigkeit prüfen/vorbereiten (kein Vollausbau) | Forschung/Infra | P3 | S | W3 | ja |
| IMP-40 | Doku/COPY: README, ARCHITECTURE, ROADMAP, veraltete Texte (N-11) | Docs | P2 | S | W2 | ja (docs) |

**Hot-File-Konfliktkarte (für die Agenten-Einsatzplanung):**

- `src/state.blood`: jede neue Job-/Done-/Msg-/State-Variante.
- `src/worker.blood`: jeder neue Job-Arm in `run_job` (ab `:71`) und ggf. `work`-Signatur (`:194`).
- `src/update.blood`: jeder neue `handle`-Arm (ab `:38`) und `apply`-Arm (ab `:337`; Backup-Arme ab `:318`/`:669`).
- `src/view.blood`: jede neue Seite/Karte/Dialog; Navigation `:92-113`, Draw-Match `:563-571`.
- `src/main.blood`: Poll-Schleife (`:11-42`) und Start/Args (`:44-89`).

**Faustregel:** Nur ein Agent gleichzeitig an diesen fünf Dateien (sequenzielle Integration). Parallel-Agenten liefern **neue, eigenständige Module** (`java.blood`, `properties.blood`, `players.blood`, `startscript.blood`, `metacache.blood`, `diagnostics.blood`, `monitor.blood`, `hints.blood`, `mcp*.blood`, `iconcache.blood`) inklusive reiner VM-Tests; die Verkabelung übernimmt ein Integrations-Agent pro Welle.

---

## 5. Tasks im Detail

> Umsetzungshinweise gelten für Blood 0.0.28. Jeder Task endet mit `blood check` (lokal), gezielten VM-Tests (`blood test --engine vm -k <name>`) und — wo Fs/Prozess/UI betroffen — CI-Linux (`blood test`) plus Windows-Build. Agenten dürfen **keine** neuen APIs erfinden: Im Zweifel `blood show <symbol>` / `blood map <modul>` oder die per `git --git-dir=C:\Users\Fabrice\AppData\Local\blood\cache\v1\pkgs\git\a948e0a4….git show HEAD:<pfad>` lesbaren Quellen prüfen.

### IMP-00 — BMC-007-Integration absichern und als eigenen Commit fixieren
- **Kategorie:** Infra/Prozess · **P0** · **S** · **Welle W0** · **Worktree:** nein (aktueller Worktree)
- **Ist:** BMC-007 liegt uncommitted im Haupt-Worktree (`backups.blood`, `backups_tests.blood` neu; `state/update/view/worker` modifiziert). Der alte Worktree `G:\BloodMC-backups` (Branch `feat/backup-module`, Basis `bb99032`) enthält dieselbe `backups.blood`-Version (698 Zeilen), aber keine Integration.
- **Änderungen:**
  1. Arbeitsstand prüfen: `blood check`, `blood test --engine vm` (erwartet: 10 pure bestanden, Backup-/Fs-Tests „refused"), `git diff` lesen.
  2. Offensichtliche Integrationsfehler sofort beheben (falls `blood check` im Laufe der parallelen Edits rot wird: zuerst mit dem Backup-Agenten abstimmen, nicht dessen Arbeit überschreiben).
  3. BMC-007 als **einen** Commit auf `feat/lifecycle-console-backups` fixieren (oder vom Integrations-Agenten einen Folge-Commit), damit alle späteren Tasks eine stabile Basis und klare Diff-Grenzen haben.
  4. `G:\BloodMC-backups` danach als erledigt markieren; Worktree/ Branch erst entfernen, wenn der Commit im Haupt-Branch ist (`git worktree remove`).
  5. CI auf den Branch pushen und bestätigen, dass Linux-`blood test` die 4 Backup-Tests (MemFs/Process.Test) besteht und der Windows-Build grün ist.
- **Akzeptanz:** sauberer `git status` (oder nur noch dokumentierte Folgeänderungen), grüne CI; Backup-Seite rendert im CI-Artifact; ein manueller Backup-/List-/Restore-Durchlauf auf einer **Kopie** des echten Servers (Temp-Ordner, nicht `G:\mc 26.4.1`) ist dokumentiert.
- **Konflikt:** keine Code-Änderung über die Integration hinaus.

### IMP-01 — Neustart nach Exit/Absturz ermöglichen; tote Child-Handles reap en
- **Kategorie:** Bug · **P0** · **S** · **Welle W1** · **Worktree:** ja, nur `lifecycle.blood` (+ Tests)
- **Ist:** `start_server` blockiert jeden Directory-Treffer (`lifecycle.blood:49-51`); `refresh_server` markiert Exits nur (`:101-114`); keine Entfernung/`close_exit` für selbst beendete Kinder.
- **Änderungen (konkret):**
  1. In `ServerManager` ein Feld `last_exits: Vec<ExitRecord>` mit `struct ExitRecord { directory: str, code: u64 }` ergänzen (pro Directory ersetzen, max. ein Eintrag pro Directory; vor dem Push alten entfernen).
  2. `refresh_server`: bei `try_wait`-Fund den Exit-Code wie bisher ermitteln, dann den Eintrag per `std.Vec.remove(mut m.running, i)` entfernen und das Kind mit `let _ = std.sys.IoChild.close_exit(move rs.child)?` reap en (Fehler ignorieren); Exit in `last_exits` speichern. Rückgabe `(false, code)`.
  3. `start_server`: vor dem „already running"-Fehler unterscheiden: Live-Eintrag (`!exited`) → Fehler wie bisher; verbliebener `exited`-Eintrag → entfernen und Kind per `abort`/`close_exit` konsumieren; außerdem `last_exits`-Eintrag für das Directory entfernen, bevor der neue Start erfolgt.
  4. `stop_server` bleibt der saubere Pfad (remove + graceful/abort, `:130-150`); sicherstellen, dass ein bereits entfernter/exit-ter Eintrag nicht doppelt konsumiert wird.
  5. `shutdown_all` (`:154-165`) muss mit der neuen Struktur weiter kompilieren; `last_exits` braucht keine Linearen Handles.
- **Blood-Hinweise:** `Vec.remove(mut v, i)` wird bereits in `stop_server` genutzt (`:135`); `IoChild.close_exit(move child) -> Exit` (`capture.blood:661`), `abort(move)` (`:745`).
- **Tests:** reine Hilfsfunktion für Exit-Historie (z. B. `record_exit(mut vec, dir, code)` und `take_exit(mut vec, dir) -> Option<u64>`) extrahieren und VM-testen (Ersetzen statt Duplizieren, neuestes gewinnt). Prozesspfad per CI + manuellem E2E (Task-Kill-Szenario) absichern.
- **Akzeptanz E2E:** Server starten → `taskkill /F /PID <java-pid>` (oder `stop` von extern) → UI zeigt Exit-Code → **Start ist ohne App-Neustart möglich**; mehrfache Start/Kill-Zyklen hinterlassen keine wachsende Handle-/Eintragsliste (Code-Review + Verhalten).
- **Konflikt:** nur `lifecycle.blood`; IMP-08 arbeitet ebenfalls dort (Cursor) → **sequenziell** im selben Branch, IMP-01 zuerst.

### IMP-02 — Poll-/Pending-Buchhaltung korrigieren; hängende Busy-Zustände verhindern
- **Kategorie:** Bug · **P0** · **M** · **Welle W1** · **Worktree:** nein (`main.blood`, `update.blood`, ggf. `state.blood`)
- **Ist:** siehe R-02. Zählung in `main.blood:20`; ungezählte Auto-Polls `:27-31`; Poll-Kette `:32-41`; `Nav`/`ConsoleSelect` liefern gezählte `ConsolePoll`-Jobs (`update.blood:43-51`, `189-197`).
- **Änderungen:**
  1. Klassifikator ergänzen (z. B. in `state.blood` neben `Done`):
     ```blood
     pub fn done_is_console_lines(d: Done) -> bool { match d { .ConsoleLines {..} => true, _ => false } }
     ```
  2. `collect` (`main.blood:17-42`): dekrementiere `pending` nur für **nicht-ConsoleLines**-Antworten:
     `if !done_is_console_lines(&done) && s.pending > 0 { s.pending -= 1 }` (genaue Borrow-Syntax per `blood check`; ggf. über `match move done` vor `apply` lösen).
  3. **Einheitlichen Console-Poll-Pfad:** `Nav { page: Console }` und `ConsoleSelect` in `update.blood` liefern **keinen Job mehr**, sondern setzen nur State (`console_directory`, `console_lines=[]`, `console_poll_inflight=false`, Meldung). Damit alle `ConsoleLines`-Antworten ungezählte Auto-Polls sind und Schritt 2 aufgeht.
  4. Damit die erste Poll-Phase nach Navigation sofort startet, im Nachrichten-Dispatch (`main.blood:73-79`) nach `handle`: wenn kein Job zurückkam, aber `s.page == Console && !s.console_directory.is_empty() && !s.polling`, dann `s.polling = true` und `cmds.after(std.time.millis(50), Msg.Poll)`. (Alternativ: `Nav`/`ConsoleSelect` liefern weiter einen Job, dann muss dessen Antwort aber als gezählt gelten — die hier gewählte Lösung ist die mit weniger Sonderfällen.)
  5. Keep-Alive-Bedingung in `collect` erweitern: Poll weiter bei `pending > 0 || s.console_busy` (60-ms-Takt), sonst Console-seitig adaptiv: `console_running` → 350 ms, gestoppt → 1200 ms (Vorbereitung IMP-08). Beim Verlassen der Console und `pending==0 && !console_busy` wie bisher `polling=false`.
  6. `submit` (`main.blood:3-9`): bei `try_send`-Fehler nicht `pending` erhöhen (schon so); zusätzlich `s.polling` unverändert lassen. Kein neuer Sonderweg.
- **Tests:** VM-Test für `done_is_console_lines` (alle `Done`-Varianten kurz konstruieren? Falls zu aufwändig: nur die Funktion an einem `ConsoleLines`-Wert und einem anderen Wert testen). Manuelles Szenario: schnell 10× `list` senden, während ein Stop läuft; sofort die Seite wechseln; nach 30 s zurück — kein dauerhafter „Working…“-Zustand, keine verlorenen `Done`s (Ergebnisse werden bei nächstem Poll abgeholt).
- **Akzeptanz:** `blood check` grün; kein `pending`-Drift mehr (gedanklich + Test); E2E Stop mit Seitenwechsel schließt den Spinner sauber ab.
- **Konflikt:** `main.blood` fasst sonst niemand in W1 außer IMP-09 (später); `update.blood`-Änderungen mit IMP-03/IMP-13/IMP-15 koordinieren → diese Tasks sequenziell im Integrations-Branch.

### IMP-03 — Restore nur gegen gestoppten Server; Archiv-Pfad begrenzen; Fehler ehrlich machen
- **Kategorie:** Sicherheit/Datenverlust · **P0** · **S** · **Welle W1** · **Worktree:** teilweise (`worker.blood`, `backups.blood`, `update.blood`, `view.blood`)
- **Ist:** `ConfirmRestore` ohne Laufzeitprüfung (`update.blood:372` ff.); Worker `RestoreBackup` (`worker.blood:181-188`) ohne Manager-Check; `restore_backup` (`backups.blood:640`) akzeptiert beliebige `backup_file`; nur ZIP-Einträge sind containment-geprüft.
- **Änderungen:**
  1. **Worker-seitiges Laufzeit-Gate (maßgeblich, weil der Manager die Prozesse besitzt):** im Arm `.RestoreBackup` (`worker.blood:181`) vor `restore_backup`:
     - `if manager_index(mut manager, directory).is_some()` und der Eintrag nicht `exited` ist → `Done.BackupRestored { …, error: "Stop the server from the Console page before restoring a backup." }` (analog für einen neuen `BackupRestoreBlocked`-Fall; bestehende Struktur wiederverwenden).
     - Da `run_job` den Manager als `mut manager` hat, eine kleine Hilfsfunktion `ensure_stopped_for_restore(m, dir) -> Result<(),Fail>` in `lifecycle.blood` oder `backups.blood` ergänzen.
  2. **Archiv-Pfad-Containment:** neue Funktion `ensure_within(root: str, candidate: str) -> str` (in `backups.blood`, nutzt `path_cmp_key`/`path_within` aus derselben Datei; beide sind aktuell `priv` — Sichtbarkeit auf `pub(crate)`? Blood kennt `pub`; einfach `pub fn`). Im `RestoreBackup`-Arm zuerst den erwarteten Ordner `folder = backups_root(dir)/backup_folder_name(id,name)` bilden (wird schon in `worker.blood:182` berechnet) und prüfen, dass `backup_path` genau in `folder` liegt (`path_within(folder, backup_path)`), sonst Fail „Backup path is outside the managed backup folder". Zusätzlich in `restore_backup` selbst prüfen, dass `parent_of(archive_path)` als Backup-Ordner plausibel ist (die Funktion nutzt den Parent bereits für die Pre-Restore-ZIP, `:660-666`).
  3. **Best-effort Fremdprozess-Erkennung:** wenn kein Manager-Eintrag existiert, aber der konfigurierte `server-port` (aus `server.properties`, Parser aus IMP-20 vorziehen oder minimal in `metadata`/neuer `properties.blood`: `read_property(text,"server-port")`) lokal connectbar ist, Restore ablehnen mit Hinweis, der Server scheine extern zu laufen. TCP-Connect mit `std.sys.Net`/`std.sys` Dial-API gegen `127.0.0.1:port`; falls die API zu sperrig ist, diesen Schritt als eigenen Folge-Task markieren — **Gate 1 (Manager) und Gate 2 (Pfad) müssen rein.**
  4. **UI:** Restore-Bestätigungsdialog (`view.blood`, `restore-confirm`-Block) zeigt den erkannten Laufzustand (`s.console_running` nur für die aktuell geöffnete Console — daher primär der Worker-Fehler) und eine zweite Checkbox „I confirm the server is stopped" (neues State-Feld `restore_stopped_confirmed: bool`), ohne die `ConfirmRestore` keinen Job sendet (`update.blood`). Nach Fehler bleibt der Dialog/ die Meldung stehen.
  5. **Ehrliche Restore-Fehler:** in `restore_backup` den Merge-Fehlerpfad (`:688-695`) um die Anzahl kopierter Dateien und den Hinweis auf die Pre-Restore-ZIP anreichern (Text existiert teilweise); sicherstellen, dass `discard_tree(staging)` auch im Fehlerfall läuft (aktuell ja, `:693`).
- **Tests:** VM-Test für `ensure_within` (innerhalb OK, `../` und anderer Laufwerks-/Ordnerpfad abgelehnt) und für die Bestätigungs-Logik in `handle` (`ConfirmRestore` ohne Checkbox liefert `None` und setzt Meldung). Native Backup-Tests ergänzen: Restore in ein Ziel mit „gesperrter"/schreibgeschützter Datei simulieren (MemFs-Fehler? falls nicht simulierbar: nur Code-Pfad-Review).
- **Akzeptanz:** Restore eines BloodMC-gestarteten laufenden Servers wird mit klarer Meldung abgelehnt; Restore-Pfad außerhalb des Backup-Ordners wird abgelehnt; bestehende Zip-Slip-Tests bleiben grün; CI Linux.
- **Konflikt:** `worker.blood`-Backup-Arme fasst auch IMP-18 an → IMP-03 zuerst, IMP-18 danach im selben Branch.

### IMP-04 — EULA und Build-Marker atomar schreiben; Rollback-Fehler melden
- **Kategorie:** Bug/Sicherheit · **P1** · **S** · **Welle W1** · **Worktree:** ja (`paper.blood`, `util.blood`, `content.blood`)
- **Ist:** `accept_eula` Direkt-Write (`paper.blood:232-234`); Marker Direkt-Write (`:224`); `write_text_file` (`:154-156`); Rollback schluckt Fehler (`content.blood:574-597`).
- **Änderungen:**
  1. In `util.blood` ergänzen:
     ```blood
     pub fn atomic_write_text(path: str, text: str) needs { std.sys.Fs } fails { Fail } {
         let bytes: [u8] = text
         try { std.sys.Fs.write_atomic(path, bytes)? } catch { e => fail failure("Could not atomically write $path: $e") }
     }
     ```
     (`write_atomic` existiert, `fs.blood:1455`; Registry nutzt es.)
  2. `accept_eula` auf `atomic_write_text` umstellen; ebenso den Marker-Write in `update_server_jar` (`paper.blood:224`). Der EULA-Write im Create-Pfad (`:179-188`) nutzt bereits Temp+Move — auf `atomic_write_text` vereinheitlichen (optional).
  3. `rollback_files` (`content.blood:574-597`): statt Fehler still zu schlucken, eine `Vec<str>` mit fehlgeschlagenen Wiederherstellungen sammeln; `apply_batch`-Fehlertext (`:683-687`) um die konkreten Pfade und den Hinweis auf die `.bloodmc-backup-*`-Kopien erweitern. Signatur ggf. `-> Vec<str>` (Fehlerliste) statt `()`.
- **Tests:** VM-Test für den Text-Builder der Rollback-Meldung (reine Funktion `rollback_summary(failures, backup_count) -> str`); MemFs-Test: atomarer EULA-Write erzeugt lesbare Datei und lässt keine `.tmp`-Reste (write_atomic räumt selbst auf).
- **Akzeptanz:** `blood check`; CI; manueller EULA-Flow gegen eine Kopie; kein Direkt-Write mehr für `eula.txt`/Marker (Grep).
- **Konflikt:** `content.blood` fasst IMP-15/17 später an — dieser Task ändert nur `rollback_files`/`apply_batch`-Fehlertext; klein halten.

### IMP-05 — curl-Fehlerdetails und Verbindungs-Timeout
- **Kategorie:** Bug · **P1** · **S** · **Welle W1** · **Worktree:** ja, nur `net.blood` (+ Tests für Fehlertext-Builder)
- **Ist:** `run_curl` verwirft `output.stderr` (`net.blood:18-24`); feste Args `:9`; nur `--max-time` (`:13-14`).
- **Änderungen:**
  1. In `curl_command` `--connect-timeout` `15` ergänzen (nach den bestehenden Timeout-Args).
  2. `run_curl`: im `Nonzero`-Arm Exit-Code und stderr einbeziehen. Bloods `std.sys.Output` hat `stdout`/`stderr` (Typ im Compiler per `blood show std.sys.Output` prüfen). Fehlertext begrenzen (letzte ~400 Zeichen, Zeilen umbrechen):
     `fail failure("Network request failed (curl exit ${...}): ${last_lines(output.stderr)}")`.
     Falls der `catch` die `Output`-Werte nicht trägt (der aktuelle Code matched nur den Fehler-Typ), den `Process.run`-Aufruf so umbauen, dass bei `Nonzero { code }` der Output aus dem Fehlerwert gelesen wird — per `blood show std.sys.Nonzero`/Quelle `std/sys/process.blood` prüfen; zur Not `try { run } catch { Nonzero => … }` mit einem zweiten `try`? **Nicht raten:** Signatur von `Process.run` und `Nonzero`-Payload vorher ansehen. Fallback: bei Nonzero generische Meldung plus „(details unavailable)" — aber `--show-error` läuft bereits; stderr wird von `Process.run` bei Nonzero typischerweise im Fehlerobjekt oder im verworfenen Output gehalten.
  3. Optional `--fail-with-body` ergänzen **nur wenn** die auf GitHub-CI (ubuntu-latest) und Windows-latest vorhandene curl-Version es unterstützt (seit curl 7.76; Windows-latest ist aktuell genug). Zur Sicherheit weglassen und stattdessen stderr nutzen.
  4. Reine Funktion `summarize_curl_stderr(stderr: str) -> str` (letzte 5 Zeilen, max. 400 Bytes, `\r` entfernen) extrahieren und VM-testen.
- **Akzeptanz:** `blood check`; VM-Test der Zusammenfassung; CI grün; manueller Test gegen eine ungültige Version/geblockte URL zeigt konkrete Ursache (z. B. 404/Timeout/DNS).
- **Konflikt:** keine (nur `net.blood`).

### IMP-06 — Datenordner: Schreibtest, LOCALAPPDATA-Fallback, Timeouts für Hilfs-PowerShell
- **Kategorie:** Bug/UX · **P1** · **M** · **Welle W1** · **Worktree:** teilweise (`worker.blood`, `updater.blood`, `main.blood`, neue `paths.blood` möglich)
- **Ist:** `data_dir` CWD-Fallback (`worker.blood:4-13`); `current_exe` PS ohne Timeout (`updater.blood:41-56`); `pick_folder` ohne Timeout (`worker.blood:49-61`); `TEMP`-Fallback `.` (`main.blood:47`).
- **Änderungen:**
  1. Neue reine Funktion in `util.blood` oder `paths.blood`:
     ```blood
     pub fn choose_data_dir(env_override: Option<str>, exe_dir: Option<str>, local_appdata: Option<str>, writable: bool) -> str
     ```
     Reihenfolge: `BLOODMC_DATA_DIR` (wenn nicht leer) → `<exe_dir>/.bloodmc` (wenn `writable`) → `%LOCALAPPDATA%\BloodMC` (bzw. `$XDG_DATA_HOME/BloodMC` auf Linux/macOS; `std.sys.host.dirs` per `blood map std.sys.host` prüfen) → erst als letzte Notlösung `./.bloodmc` mit **deutlichem** Hinweis im State (`detail`).
  2. Schreibtest: `probe_writable(dir)`: `make_dir_all(dir)`, temporäre Datei `.write-test-<nanos>` schreiben, lesen, löschen; bei jedem Fehler `false`. Im `main` vor `load_servers` für den bevorzugten Ordner ausführen; bei Fehlschlag den Fallback wählen und den Grund in `State.detail`/`connection` anzeigen (nicht still).
  3. `current_exe` (`updater.blood:41-56`): `cmd.timeout_ns = 8_000_000_000` setzen; bei Timeout/Fehler sauber scheitern (bestehende Fehlermeldung). Zusätzlich prüfen, ob Blood eine native Exe-Pfad-API bietet (`blood map std.sys.host` nach `current_exe`/`exe_path`; `std.os`?); wenn ja, PowerShell-Pfad komplett ersetzen (besser: kein Prozess vor dem Fenster).
  4. `pick_folder` (`worker.blood:49-61`): `cmd.timeout_ns = 300_000_000_000` (5 min; ein abgebrochener Dialog darf den Worker nicht ewig blockieren). Timeout-Fehler wird wie „nicht verfügbar" behandelt; `choosing_folder` wird über das `Folder`-Done zurückgesetzt (`update.blood:339-346`).
  5. `TEMP` (`main.blood:47`): wenn `TEMP` leer, `LOCALAPPDATA\Temp` bzw. `std.sys.host`-Temp nutzen, nicht `"."`.
  6. **Migrationshinweis:** wenn im alten `<exe>/.bloodmc/servers.json` Profile liegen, der Ordner aber nicht beschreibbar ist, dem Nutzer in der Fehlermeldung den alten Pfad nennen (keine automatische Kopie ohne Zustimmung; Kopie kann IMP-13/Setup übernehmen).
- **Tests:** VM-Tests für `choose_data_dir` (Override gewinnt; nicht beschreibbar → LOCALAPPDATA; alles None → CWD-Hinweis); `probe_writable` MemFs-Test.
- **Akzeptanz:** `blood check`; CI; manueller Test mit `BLOODMC_DATA_DIR` auf schreibgeschütztem Pfad zeigt Fallback + Meldung; App startet auch mit blockierter PowerShell (Timeout 8 s statt ewigem Hänger).
- **Konflikt:** `main.blood`-Startteil fasst nur dieser Task in W1 an; IMP-02 am Poll-Teil — andere Zeilen, aber gleiche Datei → sequenziell.

### IMP-07 — Pfad-Kanonisierung für die Duplikatserkennung (M-16)
- **Kategorie:** Bug/Sicherheit · **P1** · **S** · **Welle W1** · **Worktree:** ja (`registry.blood`/`util.blood`)
- **Ist:** `same_directory` nur String-Normalisierung (`registry.blood:19-23`).
- **Änderungen:**
  1. `canonical_key(path)` in `registry.blood` oder `util.blood`: trim, `\`→`/`, `std.path.resolve` (lexikalisch), doppelte `/` kollabieren, `.`/`..` über resolve auflösen, trailing `/` entfernen, Windows-Laufwerksbuchstaben groß schreiben; optional `std.os.physical_path` in einem `try` (benötigt Libc-Host; wenn im Test/VM nicht verfügbar, still auf lexikalisch zurückfallen).
  2. `same_directory` vergleicht `canonical_key(a) == canonical_key(b)`; die alte Trailing-Slash-Sonderlogik entfällt.
  3. `register_profile` (`registry.blood:44-48`) nutzt dieselbe Funktion — damit werden auch `G:\mc\..\mc`-Duplikate erkannt.
  4. Optional: beim Registrieren den gespeicherten Pfad als `std.path.resolve`-Ergebnis normalisieren (nur wenn existierend; Import/Create prüfen Existenz bereits).
- **Tests (VM, rein lexikalisch):** `G:\mc`, `G:/mc/`, `G:\mc\.`, `G:\mc\sub\..`, `g:\Mc` (Case) liefern denselben Key; unterschiedliche Ordner bleiben unterschiedlich. Achtung: `std.path.resolve` könnte das aktuelle Laufwerk/CWD einbeziehen — Tests mit absoluten Pfaden bauen und das erwartete Verhalten vorher per kleinem `blood run`/Test feststellen (nicht raten).
- **Akzeptanz:** bestehender Registry-Test (`tests.blood:55-70`) bleibt grün; neue Fälle bestehen; CI.
- **Konflikt:** keine außer `registry.blood`; IMP-13 baut darauf auf.

### IMP-08 — Inkrementeller Console-Tail mit Ringpuffer, CRLF und adaptivem Takt
- **Kategorie:** Performance/Bug · **P1** · **M** · **Welle W1** · **Worktree:** teilweise (`lifecycle.blood`, `worker.blood`, `main.blood`)
- **Ist:** siehe R-07; `console_log_tail` (`lifecycle.blood:168-176`); Poll-Aufruf `worker.blood:88-92`; Takt `main.blood:36-38`.
- **Änderungen:**
  1. In `lifecycle.blood` einen `LogCursor`-Typ einführen:
     ```blood
     pub struct LogCursor { pub key: str, pub path: str, pub position: u64, pub pending: str, pub ring: Vec<str> }
     ```
     plus `ServerManager.logs: Vec<LogCursor>` (oder eigener `LogTailer`, der dem `ServerManager` beiliegt).
  2. Reine Ring-Funktion testbar machen: `push_chunk(mut ring: Vec<str>, mut pending: str, chunk: str, max_lines: u64)` — splittet auf `\n`, entfernt ein trailing `\r` jeder Zeile, hält das letzte unvollständige Fragment in `pending`, capped den Ring (z. B. 500 Zeilen).
  3. `poll_console(mut manager, directory) -> (Vec<str>, bool, u64)`: erst `refresh_server`; dann Cursor zu `console_log_path(directory)` holen/neu anlegen; Dateigröße per `Fs.stat`; bei `size < position` (Rotation/Trunkat) Cursor zurücksetzen; neue Bytes bevorzugt per `Fs.open_os` + `read_exact_at(fd, position, size-position)` lesen (Signaturen per `blood show` prüfen; falls der FD-Weg im Code zu aufwändig ist, für Dateien < 2 MiB bei der bestehenden Volllektüre bleiben und nur den Ring/die CRLF-Korrektur übernehmen — **Teillieferung ist ok**, aber das Problem der Dauer-Volllektüre muss für große Logs gelöst werden).
  4. Rückgabe der letzten 200 Ring-Zeilen (UI-Vertrag bleibt `Vec<str>` in `Done.ConsoleLines`).
  5. Adaptive Poll-Intervalle aus IMP-02 übernehmen (running 350 ms, stopped 1200 ms); zusätzlich: wenn zwei Polls hintereinander keine neuen Zeilen und `!running`, auf 2500 ms gehen (Backoff), bei neuem Inhalt wieder 350 ms. Zustand dafür im Cursor (`idle_ticks`) oder in `State`.
  6. Externe Server (nicht von BloodMC gestartet): derselbe Cursor funktioniert für `.bloodmc/console.log`; für `logs/latest.log` siehe IMP-27.
- **Tests:** VM-Tests für `push_chunk` (CRLF, fragmentierte Zeilen über mehrere Chunks, Ring-Cap, Rotation-Reset-Entscheidung `reset_position(position, size)`). Fs-Tail-Test unter MemFs nativ (falls `open_os`/`read_exact_at` auf MemFs nicht gehen: mit `Fs.read`-Fallback testen).
- **Akzeptanz:** bei erzeugten 10000 Logzeilen bleibt der Poll-Aufwand unabhängig von der Gesamtdateigröße (Code-Review: nur neue Bytes werden gelesen); keine `\r`-Zeilen; CI grün; E2E mit `dir`-Flut oder Plugin-Ausgabe.
- **Konflikt:** `lifecycle.blood` nach IMP-01; `main.blood`-Takt nach IMP-02 → **Reihenfolge IMP-01 → IMP-02 → IMP-08** im selben Branch.

### IMP-09 — Beenden/Update-Restart nicht blockieren: Cancel-Flag, gebundene Wartezeiten, Worker-Shutdown
- **Kategorie:** Bug/Infra · **P1** · **L** · **Welle W2** · **Worktree:** nein (`main.blood`, `worker.blood`, `lifecycle.blood`, `backups.blood`, `content.blood`)
- **Ist:** R-05; `join_ok` ohne Limit (`main.blood:83`); keine Abbruchprüfung in Backup-/Content-Schleifen.
- **Änderungen (inkrementell, damit der Task nicht zu groß wird):**
  1. **Teil A — harte Timeouts überall:** alle `std.sys.Command`-Aufrufe bekommen `timeout_ns` (IMP-05/06; Paper-/Modrinth-curl bereits 45/600 s — für interaktive Suchen 45 s ok, Downloads 600 s). Backup/Restore/Inventory sind reine Fs-CPU-Arbeit ohne Prozess-Timeout; dafür Teil B.
  2. **Teil B — kooperatives Cancel-Flag:** im Worker einen `std.sync.Atomic<bool>` (`std.sync.Atomic.new(false)`) halten; `work(...)` bekommt das Flag (oder ein `Shared<Atomic<bool>>`). `run_job` erhält es als Parameter und reicht es an die großen Schleifen: `create_backup`/`collect_backup_files` (zwischen Dateien), `extract_archive`/`merge_tree` (zwischen Einträgen), `apply_batch`/`update_many` (zwischen Plänen). Prüffunktion `cancelled(flag) -> bool`; bei Abbruch sauber `Fail { msg: "Operation cancelled." }` werfen und bereits erzeugte Temp-/Staging-Ordner aufräumen (bestehende `discard_tree`-Pfade nutzen).
  3. **Teil C — Shutdown-Sequenz in `main`:** nach `ui.app.run`: Flag setzen, `jobs.close()`, dann den Worker-Join in `std.tasks.with_timeout(std.time.seconds(8)) { Task.join_ok(move worker) }` versuchen. Achtung: `join_ok` konsumiert den Task; bei Timeout liefert `with_timeout` einen Timeout-Fehler und der Task lebt weiter — dann `Task.cancel(move worker)` (cancelt + joint; Guide `concurrency.md:17-20`). Vor dem harten Abbruch versucht `shutdown_all` bereits `stop` mit 3 s/Server (`lifecycle.blood:154-165`); diese Zeit auf zusammen max. ~6 s deckeln (z. B. nur der erste/die ersten zwei Server graceful, Rest `abort`), damit das Fenster-Beenden nicht Minuten dauert.
  4. **Teil D — Quit-Feedback:** wenn `s.quit` gesetzt ist (`AppLaunched`, `update.blood:584`), sofort einen nicht blockierenden Hinweis „Stopping jobs and servers…" rendern (State-Feld `quitting: bool`), damit der Nutzer weiß, warum das Fenster noch steht. `cmds.quit()` erst nach erfolgreichem Join aufrufen (aktuell sofort in `collect`, `main.blood:32-33` — das beendet die UI-Schleife; das ist ok, aber der nachfolgende Join blockiert den Prozess ohne Fenster; Hinweis ist dann nicht mehr sichtbar. Daher: `quitting=true` → nächsten Frame rendern → erst per `cmds.after(150ms, Msg.QuitNow)` das eigentliche Quit/Join auslösen; neuen `Msg.QuitNow` einführen, der die alte `s.quit`-Logik übernimmt).
- **Tests:** VM-Test der Cancel-Prüfhilfe; native Tests: Backup-Abbruch zwischen Dateien (viele kleine Dateien, Flag nach erster gesetzt — mit `Atomic` im Test? `std.sync.Atomic` ist ohne Host nutzbar) hinterlässt keinen Ziel-ZIP und kein Staging.
- **Akzeptanz:** Fenster schließt innerhalb ≤ ~10 s auch während eines großen Backups/Downloads (Download-Curl-Kill über Timeout/Cancel des Worker-Tasks; falls `Process.run` nicht auf Task-Cancel reagiert, greift das curl-`--max-time`); keine verwaisten `.bloodmc-restore-*`/`staging-*`-Ordner; CI grün.
- **Risiko:** Linearitäts-/Ownership-Fehler beim Bewegen des `Atomic`/Tasks — kleine PR-Schritte, `blood check` nach jedem Schritt.
- **Konflikt:** berührt alle Hotfiles; **alleiniger Task in W2-Phase**, nachdem W1 gemergt ist.

### IMP-10 — Java-Erkennung, Kompatibilitätshinweis und Runtime-/Speicher-Einstellungen
- **Kategorie:** Feature · **P1** · **M** · **Welle W2** · **Worktree:** ja, neues `src/java.blood` (+ `settings.blood`)
- **Ist:** nur `JAVA_HOME`/PATH (`lifecycle.blood:27-31`, `main.blood:48-49`); harter Heap (`worker.blood:77`, `lifecycle.blood:72-73`); keine Einstellungsdatei.
- **Änderungen:**
  1. `java.blood` mit reinen Funktionen:
     - `parse_java_version(stderr_or_line: str) -> Option<u64>`: erkennt `version "25.0.5"` und alt `1.8.0_...` → Major (8 für 1.8).
     - `required_java_for_mc(mc_version: str) -> u64`: kleine, explizite Tabelle (z. B. `>= 1.20.5 → 21`, `>= 1.21.?? → 21`; für die hier genutzte Zukunft `26.x → 25` per Präfix/Compare; unbekannte Version → konservativ `21`? **Besser:** unbekannt → `0` = „unbekannt, bitte selbst prüfen", keine falsche Blockade). Die Tabelle als Daten mit Kommentar/Paper-Doku-Link; Werte zur Implementierungszeit gegen die Paper-Doku prüfen (Context7/web).
     - `java_compatibility(mc: Option<str>, major: u64) -> Compat { Ok, TooOld, Unknown }`.
     - `build_java_args(memory_mb: u64, extra: str, jar: str) -> Vec<str>`: `-Xms<min(512,mem/2)>M`, `-Xmx<mem>M`, optional Aikar-Flags als feste Liste (nur wenn Einstellung aktiv), `-jar`, jar, `nogui`, plus validierte Extra-Args (Extra-Args werden **als einzelne Args** per Whitelist/Trennung übernommen — keine Shell; einfach per Whitespace-Split? Das kann Argumente mit Leerzeichen zerstören. Sicherer: Extra-JVM-Args als **eine Zeile**, per einfachem Split auf Leerzeichen ohne Quotes-Support, und nur `-D`, `-X`, `-XX:` Präfixe zulassen; alles andere ablehnen).
  2. Erkennung (Worker-Job `DetectJava`): Kandidaten: `JAVA_HOME`, PATH (`java -version` mit `timeout_ns=8s`), `C:\Program Files\Microsoft\jdk-*`, `C:\Program Files\Java\jdk*`, `C:\Program Files\Eclipse Adoptium\*`, `%LOCALAPPDATA%\Programs\...`; auf POSIX `/usr/lib/jvm/*`. Jeden Kandidaten per `<path>/bin/java(.exe) -version` prüfen (stderr lesen — Blood `Output.stderr`), höchste passende Version wählen; Ergebnis + Quelle + Kompatibilität als `Done.JavaDetected`.
  3. Einstellungen: `settings.blood` mit `AppSettings { java_exe_override: Option<str>, memory_mb: u64 = 2048, aikar_flags: bool = true, stop_timeout_s: u64 = 60, backup_keep: u64 = 10, ... }`, gespeichert als `settings.json` im Datenordner (atomar über `write_atomic`; laden mit Defaults bei Fehlen/Fehler). Worker erhält die Settings (oder lädt sie pro Job aus `dir` — `run_job` kennt `dir`; einfach `load_settings(dir)` in den Lifecycle-Jobs, damit keine Signaturänderung von `work` nötig ist).
  4. `StartServer`-Arm (`worker.blood:72-79`) nutzt `settings.java_exe_override`/Erkennung statt des übergebenen `java_exe` (Parameter kann als Default bleiben), `memory_mb` aus Settings; `start_server`-Signatur bekommt die fertigen Args oder Memory + Flags.
  5. UI: Settings-Seite bekommt „Java runtime"-Karte (erkannter Pfad, Version, Kompatibilität zum zuletzt gescannten/ausgewählten Server, „Erneut prüfen", manueller Pfad + „Übernehmen"); Console-Start nutzt ebenfalls die Settings; Memory-Preset-Auswahl (1/2/3/4/6 G) + eigenes Feld mit Validierung (512–32768).
  6. **Keine Java-Installation in diesem Task** (nur Erkennung/Empfehlung/Link); automatischer Download eines JDK ist ein eigener großer Task (später, P3) und bräuchte eine vertrauenswürdige Quelle (Adoptium API + Signaturen).
- **Tests:** VM: `parse_java_version` (17.0.12, 25.0.5.103, 1.8.0_402), `required_java_for_mc`/`java_compatibility`, `build_java_args` (Xmx/Xms, Aikar an/aus, ungültige Extra-Args abgelehnt), Settings-Decode mit fehlenden Feldern (falls `std.Json` Defaults nicht trägt: explizite `settings_or_default`-Merge-Logik mit `Value`-Parsing).
- **E2E:** auf dem Testrechner muss JDK 25 aus `JAVA_HOME` erkannt werden; simuliertes PATH-only-Java-17 wird als „zu alt für 26.4.1" markiert; Start mit 3 G erzeugt die richtige Kommandozeile (per Console/Log oder Code-Review).
- **Konflikt:** neue Datei + Settings-Seite (`view.blood` Settings-Bereich) + `worker`-Startarm + `state`-Varianten → Modul/Tests parallel, Integration sequenziell in W2.

### IMP-11 — Startup-Diagnose, konfigurierbarer Stop-Timeout, Port-/Doppelstart-Preflight
- **Kategorie:** Feature/Bug · **P1** · **M** · **Welle W2** · **Worktree:** teilweise (`lifecycle.blood`, `worker.blood`, `update.blood`, `view.blood`)
- **Ist:** optimistisches „running" nach Spawn (`update.blood:440-447`); feste 20 s (`lifecycle.blood:144`); keine Frühdiagnose.
- **Änderungen:**
  1. Stop-Timeout aus Settings (`stop_timeout_s`, Default 60; IMP-10) in `stop_server` übergeben; `shutdown_all` nutzt 3 s/Server wie bisher (App-Shutdown).
  2. Reine Diagnosefunktion `diagnose_console(text: str) -> Option<StartupProblem>` mit Mustern (case-insensitive):
     - `UnsupportedClassVersionError` → „Java is too old for this Minecraft version."
     - `Address already in use` / `Port ... already in use` → „The server port is already in use (another server instance?)."
     - `EULA` / `eula.txt` → „EULA not accepted."
     - `Unable to access jarfile` / `Invalid or corrupt jarfile` → „The server JAR is missing or corrupt."
     - `OutOfMemoryError` / `Could not reserve enough space` → „Not enough memory; lower -Xmx or free RAM."
     - `Failed to bind to port` / `Perhaps a server is already running` (Paper session lock) → Doppelinstanz-Hinweis.
     Rückgabe als strukturierter Text; Test mit echten Logzeilen aus `G:\mc 26.4.1\logs` (anonymisierte Kopien in Tests).
  3. Nach `ServerStarted` im UI den ersten Console-Poll abwarten (bestehender Weg); wenn `ConsoleLines.running == false` und Exit-Code != 0 **innerhalb der ersten ~20 s** (State-Feld `console_started_at`? Uhrzeit via `unix_nanos` beim Start setzen), die Diagnose aus den letzten Logzeilen in `console_message` anzeigen (zusätzlich zum Exit-Code). Dafür muss `ConsoleLines` ggf. die letzten Fehlerzeilen enthalten — die hat die UI bereits in `console_lines`; Diagnose in `apply` oder View aus `console_lines` berechnen (reine Funktion, besser testbar: `diagnose_lines(lines: Vec<str>)`).
  4. Preflight vor Start (Worker `StartServer`): `server.properties`-Port lesen (kleiner Parser oder IMP-20 vorziehen) und per TCP-Dial gegen 127.0.0.1 prüfen, ob der Port belegt ist; wenn belegt, **Warnung**, aber Start nicht blockieren (Paper gibt die klare Fehlermeldung; BloodMC soll nicht besserwisserisch blockieren, wenn die Dial-API unsicher ist). Zusätzlich: wenn `manager_index` einen **live** Eintrag hat, bleibt der bestehende Fehler.
  5. UI: „Restart" -Button auf der Console (neue Msg `ConsoleRestart`: sende `StopServer{force:false}` und merke `console_restart_pending=true`; beim `ServerStopped`-Done automatisch `StartServer` senden — die Verkettung in `apply`/`update` ist wegen Job-Folge etwas aufwändig; einfacher: Restart-Button sendet nur Stop, und nach Stopped zeigt die UI einen hervorgehobenen „Start again" -Button. **Empfehlung:** letzteres (keine versteckte Job-Kette).
- **Tests:** VM-Tests für `diagnose_lines` mit Beispielzeilen; Timeout-Arg-Build-Test.
- **Akzeptanz:** absichtlicher Start mit Java 17 gegen den 26.4.1-Server (oder Test-Fixture) zeigt konkreten Java-Hinweis statt nur Exit-Code; Stop eines laufenden 35-Plugin-Servers bekommt 60 s; CI.
- **Konflikt:** `lifecycle.blood` nach IMP-08; `update/view` nach IMP-02.

### IMP-12 — Console-Bedienbarkeit: Historie, Echo, Filter, Pause, Autoscroll, Copy, Schnellbefehle
- **Kategorie:** UX/Feature · **P2** · **M** · **Welle W3** · **Worktree:** nein (`state.blood`, `update.blood`, `view.blood`; baut auf IMP-08-Ring auf)
- **Ist:** R-17.
- **Änderungen:**
  1. State-Felder: `console_filter: str`, `console_paused: bool` (Pause = kein UI-Ersetzen der Zeilen? Daten kommen weiter; einfacher: Pause friert die **Anzeige** ein, indem `apply` neue Zeilen puffert? Das erzeugt State-Komplexität. Besser: Pause stoppt das Senden neuer Polls (`collect`-Bedingung `!console_paused`), der Worker-Cursor läuft serverseitig weiter und liefert beim Fortsetzen den Ring — kein Datenverlust), `console_autoscroll: bool = true`, `console_history: Vec<str>`, `console_history_pos: Option<u64>`, `console_echo: Vec<str>` (lokale Befehlszeilen, die der Worker-Ring in IMP-08 idealerweise selbst führt; falls IMP-08 das Echo nicht löst, UI-seitig).
  2. Msgs: `ConsoleFilter { value }`, `ConsoleTogglePause`, `ConsoleToggleAutoscroll`, `ConsoleHistoryUp`, `ConsoleHistoryDown`, `ConsoleCopyAll`, `ConsoleQuick { command: str }`.
  3. Reine Filterfunktion `filter_console(lines: Vec<str>, query: str) -> Vec<str>` (case-insensitive Substring; leere Query = alle) + VM-Tests.
  4. View (`console_page`, `view.blood:469-532`): Werkzeugleiste über dem Ausgabefeld: Filter-`input`, Pause/Resume, Autoscroll-Schalter, „Copy all", „Open log" (IMP-27), Schnellchips (`list`, `save-all`, `whitelist on`, `whitelist off`, `tps`? `tps` ist kein Vanilla-Befehl — Paper hat `tps`; Chips nur sichere Lese-/Standardbefehle: `list`, `save-all`, `seed`, `whitelist list`). Gefilterte Zeilen im `v.scroll` rendern; Autoscroll: Blood-`v.scroll` hat aktuell keine programmgesteuerte Scroll-Position in der geprüften API (`View.scroll` nur Container) — **nicht erfinden**: Autoscroll-Schalter ist dann ein reines Anzeige-/Poll-Verhalten (neue Zeilen werden angehängt; ob der Scroll-Container unten bleibt, prüfen; falls das Framework die Position ohnehin hält, Schalter als „Follow tail" mit Poll-Pause-Logik). Copy: `ConsoleCopyAll` erzeugt einen temporären Text aus den aktuell gefilterten Zeilen und ruft einen neuen Worker-Job `CopyText { text }`? Text kann groß sein (200 Zeilen ok) — Job-Variante mit `text: str`, Worker startet PowerShell `Set-Clipboard -Value` über **stdin?** `Process.run` hat kein stdin-Input. Daher: Text in eine Temp-Datei `<temp>/bloodmc-console-copy.txt` schreiben (Fs) und `powershell -NoProfile -Command "Set-Clipboard -Value ([IO.File]::ReadAllText('<path>'))"` mit `ps_quote`-Pfad (`updater.blood:112`) und `timeout_ns=8s`; Temp-Datei danach löschen. Alternativ `clip.exe` mit Datei-Umleitung per `cmd /c` — vermeiden (Shell). PowerShell-Weg ist konsistent zum Rest.
  5. Befehlshistorie: bei erfolgreichem `ConsoleSend` den Befehl in `console_history` schieben (max. 50, Duplikate ans Ende verschieben); Up/Down-Buttons neben dem Eingabefeld setzen `console_input`; die bestehende `ConsoleInput`-Msg bleibt fürs Tippen.
  6. Lokales Echo: beim Senden `> <command>` als Echo-Zeile in den Ring/die Anzeige aufnehmen (wenn IMP-08 Worker-Ring: `send_command` pushed Echo in den Cursor-Ring; sonst `console_echo` in State und View rendert sie am Ende — mit dem Nachteil, dass sie beim nächsten Poll nicht verschwindet; daher Worker-Ring bevorzugt).
- **Akzeptanz:** Filter findet Zeilen; Pause lässt den Output sichtbar einfrieren und beim Resume ohne Lücken weiterlaufen (Ring); Copy liefert den gefilterten Text in die Zwischenablage (manuell prüfen); Historie per Buttons navigierbar; VM-Tests grün; CI.
- **Konflikt:** ausschließlich Console-Bereich, aber in allen vier Hotfiles → nach IMP-08/02 sequenziell; IMP-27 ergänzt dieselbe Werkzeugleiste → direkt danach oder gemeinsam.

### IMP-13 — Serverprofile umbenennen, löschen, duplizieren (N-14)
- **Kategorie:** Feature · **P1** · **M** · **Welle W2** · **Worktree:** nein (`registry.blood`, `state/update/view/worker`)
- **Ist:** nur Registrieren (`registry.blood:60-65`); Karten ohne Profilaktionen (`view.blood:331-350`).
- **Änderungen:**
  1. Registry-Funktionen:
     - `rename_profile(path, id, new_name) -> Registry` (Name trim/nicht leer; ID finden; sonst Fail).
     - `remove_profile(path, id) -> Registry` (nur Registry-Eintrag; **keine** Dateien löschen).
     - `duplicate_profile(path, id, new_name) -> Registry` (neue ID via `next_id`, gleiches Directory — Duplikat mit gleichem Ordner ist für „Profil-Klon" (andere Einstellungen) sinnvoll; die Duplikatsprüfung in `register_profile` würde gleichen Ordner ablehnen, daher eigener Weg mit explizitem Hinweis „shares the same server folder").
  2. Jobs/Msgs/Dones: `RenameServer { id, name }`, `DeleteServer { id, delete_files: bool, confirm_name: str }`, `DuplicateServer { id }`; Antworten liefern neue `Vec<ServerProfile>` wie `Registered`.
  3. Worker-Arme: Rename/Remove/Duplicate nur Registry. **`delete_files=true`:** zuerst `manager_index` prüfen — laufenden Server ablehnen („stop it first"); dann zusätzliche Bestätigung: `confirm_name` muss exakt dem Profilnamen oder dem Ordner-Blatt entsprechen; dann `discard_tree(directory)` (gefährlich!) und Registry-Eintrag entfernen. Standard-UI bietet **nur „Profil entfernen (Dateien behalten)"**; die Datei-Löschoption in einem roten Bestätigungs-Dialog mit Typ-Bestätigung.
  4. UI auf jeder Serverkarte (`view.blood:331-350`): „Rename" (kleines Inline-Feld oder Dialog-Panel), „Duplicate", „Remove" mit Bestätigungs-Panel (analog `restore-confirm`). Nach Entfernen eines Servers, der gerade in Console/Content/Backups selektiert war, die zugehörigen State-Felder zurücksetzen (`console_directory`, `content_directory`, `backups_*`, `metadata*`), damit keine verwaisten Selektionen bleiben.
  5. Tests: Registry-Rename/Remove/Duplicate mit MemFs; `delete_files`-Sicherheitslogik (falscher Bestätigungsname → Fehler, keine Löschung) als reine Vorprüfungsfunktion `delete_confirms(name, typed) -> bool` VM-testen.
- **Akzeptanz:** Umbenennung spiegelt sich überall (Sidebar-Auswahl, Console/Backups/Content-Selector nutzen Namen aus `servers`); Remove lässt Dateien standardmäßig unberührt; Datei-Löschung nur mit Typ-Bestätigung und gestopptem Server; CI.
- **Konflikt:** alle Hotfiles; mit IMP-16/18/22 koordiniert in W2 sequenziell abarbeiten.

### IMP-14 — Download-Härtung: Streaming-Hash, dateibasierte Pläne, Fortschritt/Abbruch (M-15)
- **Kategorie:** Infra/Feature · **P1** · **L** · **Welle W3** · **Worktree:** teilweise (`net.blood`, `util.blood`, `paper.blood`, `updater.blood`, `content.blood`, `state/update/view/worker`)
- **Ist:** Ganz-Datei-Lektüren zum Hashen (`paper.blood:134`, `updater.blood:185`, `content.blood:442`); `http_download` blockiert bis 600 s ohne Fortschritt (`net.blood:43-56`); `DownloadPlan.bytes` hält alles im Speicher (`content.blood:62-78`).
- **Teil A (S/M, sofort): Streaming-Hash für Dateien.**
  1. `util.blood`: `hash_file_sha256(path) -> str` und `hash_file_sha512(path) -> str` mit `std.crypto.Sha256/Sha512`-Hasher (`new/update/finish`), chunkweises Lesen über `Fs.open_os` + `read_exact_at` (oder `read_regular_bounded_fd`; Signatur per `blood show` prüfen), 1 MiB Chunks.
  2. `paper.download_verified` (`:132-148`): nach `http_download` Größe per `Fs.stat` prüfen und `hash_file_sha256(temp)` statt `Fs.read` + `sha256_hex`.
  3. `updater.download_and_launch` (`:184-193`): Größe per Stat, `hash_file_sha256(staged)`; kein `Fs.read` der EXE.
  4. `content.fetch_bytes` (`:437-449`): nach dem Download erst `hash_file_sha512(temp)` gegen den erwarteten Wert prüfen, dann erst `Fs.read` (oder Teil B).
- **Teil B (M): Content-Pläne dateibasiert.** `DownloadPlan.bytes: Vec<u8>` durch `staged_download: str` (Pfad zur verifizierten Temp-Datei) ersetzen; `stage` (`content.blood:599-614`) kopiert/hasht die Datei statt `plans[i].bytes` zu schreiben; `apply_batch` bleibt transaktional. Damit sinkt der Batch-Speicher von bis zu 1 GiB (`MAX_BATCH_BYTES`, `:5`) auf Chunk-Größen.
- **Teil C (L): Fortschritt + Abbruch.**
  1. Download per `spawn_io` statt `Process.run` starten (curl mit `--output <tmp>`), Kind-Handle im Worker halten; während `try_wait` noch nicht beendet ist, per `Fs.stat(tmp).len` die heruntergeladene Größe ermitteln und neue `Done.DownloadProgress { token, received, total }` (total aus `--max-filesize`? Besser: curl schreibt Header? Einfach `total=0` = unbestimmt, oder Content-Length per erstem HEAD/`curl -sI` — vermeiden: unbestimmter Fortschritt mit empfangenen MB) über `results` senden.
  2. **Wichtig:** Progress-Dones dürfen `pending` nicht dekrementieren (wie ConsoleLines behandeln: Klassifikator in IMP-02 erweitern, z. B. `done_is_auxiliary`).
  3. Abbruch: neue `Msg.CancelDownload`/`Job.CancelActive`; der Worker hält das aktive Download-Kind in einem Option-Feld des `ServerManager`-ähnlichen `JobRuntime`; Cancel ruft `IoChild.abort` und löscht die Temp-Datei. Da der Worker aktuell Jobs seriell abarbeitet, kann eine Cancel-Msg den laufenden Job nicht unterbrechen (kein zweiter Job wird angenommen, solange der alte läuft — der Channel puffert die Cancel-Job aber; sie wird nach dem Download abgearbeitet, zu spät). Daher: Cancel über das `Atomic<bool>` aus IMP-09, das der Download-Loop zwischen Stat-Abfragen prüft und dann das Kind abortet; UI setzt das Flag über einen neuen leichten Weg (das Flag liegt im Worker — Zugriff aus dem UI-Thread? `Shared<Atomic<bool>>` wird an Worker **und** UI-Callback gegeben; `Atomic` ist `Shareable` laut Guide).
  4. UI: Fortschrittsbalken/Text im Create-/Content-/Update-Flow; „Cancel" -Button aktiv während Download.
- **Tests:** VM-Test `hash_file_*`? Braucht Fs → nativ; dafür den reinen Chunk-Hash-Vergleich testen: `Sha256` über chunked updates ergibt denselben Wert wie `sha256(all)` (reine VM-Test mit mehreren Chunks). Progress-Glättung/Formatierung (`format_mb`) rein testen.
- **Akzeptanz:** keine Ganz-Datei-`Fs.read` mehr für JAR/EXE/Download-Hash (Grep-Nachweis); CI; manueller Download mit sichtbarem Fortschritt und erfolgreichem Abbruch (Temp-Datei weg, kein Ersatz passiert).
- **Konflikt:** `content.blood` mit IMP-15/17 → nach diesen oder gemeinsam im Content-Refactor-Branch; `net.blood` nach IMP-05.

### IMP-15 — Content-Update-Korrektheit: Dateiwahl (M-5), Downgrade-Schutz (M-7), Fehler-Toleranz
- **Kategorie:** Bug/Feature · **P1** · **M** · **Welle W2** · **Worktree:** ja, überwiegend `content.blood` (+ kleine State/View-Anzeige)
- **Ist:** R-10.
- **Änderungen:**
  1. **Dateiauswahl härten:** in `resolve_download` (`content.blood:476-481`) statt `primary_file`-Index direkt eine neue Funktion `choose_version_file(files: Value) -> Option<u64>` nutzen:
     - Kandidaten nach Name ausschließen: `-sources.jar`, `-javadoc.jar`, `-tests.jar`, `-sources.zip`, `-dev.jar`; bei Datapacks nur `.zip`.
     - Bevorzugen: `primary==true` unter den verbleibenden; sonst erstes „release-ish" File; bei mehreren JARs das mit dem kürzesten/kein Classifier? Einfache Heuristik: primary → erstes nicht ausgeschlossenes `.jar`/`.zip`.
     - Reine Funktion mit JSON-Value oder extrahierten `(filename, primary)`-Paaren testen.
  2. **Downgrade-Schutz:** `ContentRecord` um `published_at: Option<i64> = .None` erweitern (JSON-Decode optionaler Felder; alte Dateien ohne Feld müssen laden — mit `Option` und Default; per MemFs-Test absichern). Beim Installieren das `date_published` des gewählten Modrinth-Version-Objekts parsen (RFC3339 → Sekunden; es gibt `std.time`-Parser? Falls kein Parse verfügbar, das Rohdatum als String speichern und für den Vergleich die **Version-IDs/`date_published`-Strings lexikalisch** vergleichen — RFC3339 UTC ist lexikalisch sortierbar; einfacher: `published: Option<str>` ISO-String). In `check_updates` (`:720-739`) ein Update nur markieren, wenn die gefundene Version **neuere** `date_published` hat als der gespeicherte Wert **oder** (bei fehlendem Datum) die Versionsnummer per `compare_versions` neuer ist als `record.version_number`; bei älter/gleich → `update_available=false`. Zusätzlich: nur weil `version_id` anders ist, nicht mehr automatisch Update.
  3. **Fehler-Toleranz pro Eintrag:** `check_updates` fängt pro Plugin Fehler ab und sammelt sie in einem neuen `InstalledContent.check_error: str` (Runtime-Feld mit Default, **nicht** im JSON-Record); ein einzelner Netz-/Parsefehler markiert nur diese Zeile („update check failed: …"), die anderen werden aktualisiert. Am Ende kein `?` mehr in der Schleife.
  4. **Kompatibilitäts-Fallback:** wenn `find_compatible_version` mit exaktem MC-Version-Treffer nichts findet, einen zweiten Durchlauf ohne `game_versions`-Filter (nur Loader + Release + Files) machen und das Ergebnis als „latest loader-compatible (not explicitly marked for MC <v>)" kennzeichnen — dafür braucht `InstalledContent`/UI einen Hinweis `compat_warning: str`; Installation bleibt Nutzerentscheidung (Bestätigungstext). So funktioniert der echte 26.4.1-Server mit Plugins, die noch keine 26.4.1-Tags haben.
  5. UI: Update-Liste zeigt bei `check_error` eine gelbe Zeile; bei `compat_warning` einen Hinweis im Install-Bestätigungsbereich; „Update selected" bleibt nur für echte Updates aktiv.
- **Tests:** VM: `choose_version_file` mit Beispiel-File-Arrays (sources/javadoc/primary); `is_newer_release`/Datumsvergleich; `find_compatible_version`-Fallback; MemFs: alte `managed-content.json` ohne `published_at` lädt.
- **Akzeptanz:** `blood test` (CI) grün; `blood check`; manueller Check gegen den echten Server: kein Downgrade-Hinweis für aktuellere manuelle Plugins; ein gekappter Netzaufruf bei einem Plugin lässt die anderen Ergebnisse stehen.
- **Konflikt:** `content.blood`; IMP-14 (Pläne) und IMP-17 (Deps) bauen auf denselben Funktionen auf → Reihenfolge IMP-15 → IMP-17 → IMP-14 oder gemeinsamer Content-Branch mit einem Agenten.

### IMP-16 — Welt-Picker aus `level-name` und erkannten Welten (M-8)
- **Kategorie:** UX/Feature · **P2** · **S** · **Welle W2** · **Worktree:** teilweise (`content.blood`, `state/update/view/worker`)
- **Ist:** Freitext `world` (`state.blood:161`, `view.blood:390-395`); `metadata.worlds` vorhanden, aber auf der Content-Seite nicht befüllt; `discover_worlds` (`content.blood:316-323`).
- **Änderungen:**
  1. Neuer Job `ListWorlds { directory }` → `Done.Worlds { directory, level_name: str, worlds: Vec<str>, error: str }`; Worker nutzt `scan_server(directory)` (liefert `worlds` + `server.properties`-`level-name`; `metadata.blood:252-261`).
  2. Beim Auswählen eines Content-Servers (`SelectServer`, `update.blood:178-188`) automatisch `ListWorlds` senden (neben dem Setzen von `content_directory`); State `content_worlds: Vec<str>`, `content_level_name: str`.
  3. UI ersetzt das Freitextfeld durch ein Dropdown (gleiches Muster wie `version_picker`, `view.blood:195-224`) mit: primär `level_name` (als „Primary world (level-name)"), danach alle `metadata.worlds`; plus „Custom folder…" das das alte Textfeld einblendet. Standardwert = `level_name` (nicht hart „world").
  4. Install-Job bekommt den gewählten Wert; bestehende Validierung (`content.blood:515-519`) bleibt.
  5. Hinweis im UI: Datapacks werden immer in `<level-name>/datapacks` installiert; Dimensionen (nether/end) brauchen keine eigene Auswahl (Erkenntnis vom echten Server).
- **Tests:** VM: Auswahl-Logik `default_world(level_name, worlds) -> str` (level-name gewinnt; sonst erster Ordner; sonst „world"); Handle-Test: `SelectServer` erzeugt `ListWorlds`.
- **Akzeptanz:** auf dem echten Server ist „world" vorausgewählt; keine Freitext-Tippfehler mehr; CI.
- **Konflikt:** kleine Ergänzung in allen Hotfiles; mit IMP-13/15 im selben W2-Integrationsschritt.

### IMP-17 — Plugin-Abhängigkeiten erkennen, vorschauen und installieren (M-6)
- **Kategorie:** Feature · **P2** · **L** · **Welle W3** · **Worktree:** ja, `content.blood`-Erweiterung + neue `deps.blood`
- **Ist:** Abhängigkeiten werden nur als IDs gesammelt (`content.blood:483-493`), nicht aufgelöst; keine Vorschau.
- **Änderungen:**
  1. `deps.blood`: `parse_dependencies(version_json) -> Vec<Dep { project_id: Option<str>, version_id: Option<str>, dependency_type: str }>` — nur `required` (und optional `optional` markieren; `incompatible`/`embedded` nicht installieren). Reine Parser-Tests mit echten Modrinth-Beispiel-JSONs.
  2. Auflösung: für jede required-Dependency mit `project_id` (oder `version_id` → erst Version→Projekt) dieselbe `resolve_download`-Logik anwenden (kompatible Version zum gleichen MC/Loader); bereits installierte Managed-Records und vorhandene Plugin-JAR-Namen (plugin.yml-Name) als „erfüllt" erkennen (einfach: `plugins/`-JARs + Managed-Records nach Projekt-ID/Name).
  3. Install-Flow mit Vorschau: neuer Job `PreviewInstall { directory, project_id, kind, world }` → `Done.InstallPreview { root: DownloadPlan-ähnliche Zusammenfassung, deps: Vec<DepPlan>, missing: Vec<str>, error }`; UI zeigt Haupt-Plugin + fehlende Required-Deps mit Checkbox „Dependencies install (N)" (Default an) und Hinweis auf optionale.
  4. Installation: `install_content` erweitern zu `install_with_dependencies` — alle Pläne (Haupt + Deps) in **einem** `apply_batch` (`content.blood:667-689`) transaktional installieren; Records bekommen `dependencies`-Felder (schon im Schema, `ContentRecord.dependencies: Vec<str>`).
  5. Zirkuläre/fehlgeschlagene Deps: klarer Fehler vor jeder Dateiänderung (Auflösung passiert vor `apply_batch`).
- **Tests:** Parser-Tests VM; Auflösungs-/Erfüllungslogik mit injizierten Daten (reine Funktionen) VM; Batch-Transaktion bleibt durch bestehende Tests abgedeckt; CI.
- **Akzeptanz:** Installation eines Plugins mit bekannter Required-Dependency (z. B. ein Addon, das Vault/PlaceholderAPI braucht — auf dem Testserver sind diese bereits vorhanden → Fall „erfüllt"; für den Neu-Fall eine Test-Plugin-Wahl in der CI-Doku) zeigt Vorschau und installiert Deps bei Bestätigung; bei Dep-Fehler wird nichts verändert.
- **Konflikt:** stark in `content.blood`; nach IMP-15; UI/State/Worker-Integration im W3-Content-Block.

### IMP-18 — Backup-Härtung: Ausschlussprofile, Rotation, Löschen, Integritätsprüfung
- **Kategorie:** Feature/Bug · **P1** · **M** · **Welle W2** · **Worktree:** ja, `backups.blood` (+ Worker/State/View)
- **Ist:** R-04; keine Rotation/Löschung/Verify; keine Ausschlussprofile.
- **Änderungen:**
  1. **Ausschlussprofile** in `collect_backup_files` (`backups.blood:220-264`): Parameter `profile: BackupProfile { slim: bool }`; `slim` schließt zusätzlich aus: `libraries/`, `cache/`, `versions/`, `.paper/`, `logs/*.gz` (aktuelle `latest.log` optional behalten), `bluemap/web`? (Vorsicht: BlueMap-Daten sind wertvoll, aber Kacheln regenerierbar — **nicht** automatisch ausschließen; nur die klar regenerierbaren Ordner). Default im UI: „Standard (world + config + plugins + data)" mit den vier regenerierbaren Ordnern ausgeschlossen; „Full (everything)" als Option. Die Ausschlussliste als reine Funktion `is_excluded_rel(rel, slim) -> bool` testen.
  2. **Rotation:** nach erfolgreichem Create die ältesten ZIPs im selben Ordner über `list_backups` löschen, bis `keep` (Settings `backup_keep`, Default 10; Pre-Restore-Backups zählen mit, aber die **jüngste Pre-Restore** darf nicht automatisch gelöscht werden? Einfach: Rotation löscht nur Dateien, deren Name nicht `pre-restore` enthält, bis das Limit für manuelle/planned Backups erreicht ist; Pre-Restore unbegrenzt? Besser: Pre-Restore ebenfalls rotieren mit höherem Limit (keep*2). Reine Funktion `rotation_deletions(infos, keep) -> Vec<path>` testen (neueste behalten).
  3. **Backup löschen:** `Msg.DeleteBackup { path }` + `Job.DeleteBackup { path }` (nur Dateien innerhalb des gelisteten Backup-Ordners; `ensure_within` aus IMP-03); UI-Button mit Bestätigung.
  4. **Verify:** `verify_backup(path) -> BackupVerify { entries: u64, uncompressed: u64 }` öffnet das ZIP mit den relaxierten Optionen und iteriert `entries()` + `bytes_at` (wie `extract_archive`, `:508-563`, aber ohne Schreiben); UI-Aktion „Verify" zeigt Anzahl Einträge/Größe oder den korrekten Fehler. Reine Zähl-Logik testen.
  5. **Speicherschutz:** vor dem Backup die Summe der zu sichernden Dateigrößen über Stat summieren; wenn > z. B. 4 GiB oder der Backup-Ziel-Datenträger erkennbar zu voll ist (Freispeicher-API? `Fs.stat` liefert ggf. nur Datei-Stat; Freiraum per `std.sys`? Falls nicht verfügbar: nur Größenwarnung im UI vor dem Start: „About to archive ~X GB; this may use >2× RAM" — die Summe ist ohne neue API möglich).
  6. **Backup-Ordner-Anzeige:** „Open backup folder" per Explorer (`spawn_io`/`Process.run("explorer.exe", [folder])`; Exit-Code von Explorer ist oft 1 → Fehler ignorieren; oder `ui.desktop`? Keine File-Open-API gesehen; Explorer-Weg mit `try/catch`).
- **Tests:** VM: `is_excluded_rel`, `rotation_deletions`, Größenformatierung (bestehende `backup_size_text` testen); native: Create mit slim-Profil lässt `libraries/` weg, Rotation löscht die ältesten, Delete verlässt den Root nicht.
- **E2E:** einmal Slim-Backup des echten Servers erzeugen (erwartet deutlich < 700 MB), Dauer/RAM beobachten; **nicht** auf den echten Server restoren.
- **Konflikt:** `backups.blood` + Worker-Backup-Arme nach IMP-03; View-Backup-Seite gemeinsam mit IMP-19.

### IMP-19 — Geplante Backups und Aufbewahrungspläne
- **Kategorie:** Feature · **P3** · **M** · **Welle W3** · **Worktree:** nein (braucht Timer-Infra IMP-26/Runner)
- **Ist:** keine Planung; Settings haben noch kein Schedule-Feld.
- **Änderungen:**
  1. Pro Server Einstellung in `server-settings.json` (IMP-20/IMP-13): `backup_interval_h: u64 = 0` (0 = aus), `backup_keep: u64`, `backup_slim: bool`.
  2. Ausführung: nach IMP-26 (permanenter `Shell.every`-Tick oder bestehender Poll-Kette mit Zeitstempel-Prüfung) stündlich prüfen, ob für einen Server mit aktiviertem Plan die letzte Backup-Zeit (`mtime` des neuesten ZIPs oder Settings-Feld `last_backup_at`) älter als das Intervall ist und der Server **nicht** läuft? Backup eines laufenden Servers ist erlaubt, aber mit Warnung; für konsistente Welt-Backups optional vorher `save-off` + `save-all flush` + kurze Wartezeit über die Console-Schiene (nur wenn BloodMC der Prozess-Besitzer ist; die Save-Bestätigung aus dem Log zu parsen ist aufwändig — v1: Hinweis „best-effort while running", keine Save-Koordination).
  3. Geplante Backups erzeugen normale `CreateBackup`-Jobs (Label `scheduled`), damit alle bestehenden Pfade/Rotation/UI greifen; nur ein geplanter Job zur Zeit (bestehender Worker-Serialisierer).
  4. UI auf der Backup-Seite: Interval-Auswahl (Aus/6 h/12 h/täglich), „Keep last N", Slim/Full; nächste geplante Zeit/letzter Lauf anzeigen.
- **Tests:** reine Entscheidung `schedule_due(last_epoch_s, now_s, interval_h) -> bool` + Rotation aus IMP-18 VM-testen.
- **Akzeptanz:** per manipuliertem `last_backup_at`/Clock.Test wird ein fälliges Backup automatisch erzeugt; bei ausgeschaltetem Plan keine Jobs; CI.
- **Konflikt:** State/Worker/View; nach IMP-18 und IMP-26.

### IMP-20 — server.properties-Editor mit Validierung
- **Kategorie:** Feature · **P2** · **M** · **Welle W3** · **Worktree:** ja, neues `properties.blood` (+ UI-Panel)
- **Ist:** `level_name`-Parser existiert (`metadata.blood:100-114`); kein Edit/Write.
- **Änderungen:**
  1. `properties.blood`: `parse_properties(text) -> Vec<PropLine { key, value, raw }>` bzw. Erhalt der Zeilen; `get_property(text,key) -> Option<str>`; `set_property(text,key,value) -> str` (bestehende Zeile ersetzen, sonst anhängen; Kommentare/Reihenfolge erhalten; keine Properties-Escape-Orgien — Werte werden so geschrieben, wie sie für die jeweiligen Keys gültig sind).
  2. Validierungsregeln (reine Funktion `validate_property(key,value) -> Result<(),str>`): `server-port`/`query.port`/`rcon.port` 1–65535; `max-players`/`view-distance`/`simulation-distance`/`spawn-protection` nichtnegative Ints; `difficulty` ∈ peaceful/easy/normal/hard; `gamemode` ∈ survival/creative/adventure/spectator; Booleans (`online-mode`, `white-list`, `enable-query`, `enable-rcon`, `enable-status`, `allow-flight`, `hardcore`, `pvp`) ∈ true/false; `motd` Länge ≤ 256 und kein Zeilenumbruch; `level-name` ohne Pfadtrenner (wie `metadata.level_name`); leere Werte für optionale Keys erlauben.
  3. Jobs `LoadProperties { directory }` / `SaveProperties { directory, text }` (oder strukturierte Key-Values); Worker liest/schreibt atomar (`atomic_write_text`, IMP-04) und erstellt vorher eine `.bloodmc-properties-backup-<nanos>`-Kopie (oder nutzt denselben Backup-Mechanismus wie Content).
  4. UI: auf der Serverkarte ein aufklappbarer „server.properties" -Editor mit den ~12 wichtigsten Feldern (Port, Max-Player, MOTD, Difficulty, Gamemode, Online-Mode, Whitelist, View/Sim Distance, Spawn Protection, Query/Rcon) **plus** einem erweiterten Raw-Editor? Ein `v.editor` (`ui.md:40-41`, `SharedDocument`) ist komplex; v1: nur strukturierte Felder + „Open in external editor" (Datei per Explorer/`notepad.exe` öffnen — `Process.run("notepad.exe", [path])`? Notepad blockiert bis geschlossen → `spawn_io`+detach wie Updater oder `explorer.exe <file>`; besser: „Reveal file" über Explorer und Nutzer öffnet selbst). Speichern-Button mit Validierungsfehlern; Hinweis „Restart the server for changes to apply"; wenn der Server läuft, Button „Restart via Console" (Wechsel zur Console).
  5. Sicherheit: `rcon.password`/`management-server-secret` im UI als Passwort-Feld (nicht im Klartext vorlesen? Blood-Felder haben kein Password-Flag in `FieldSpec`? Prüfen; zur Not nur Warnung und im Diagnose-Bundle redigieren).
- **Tests:** VM: Parse/Set-Roundtrip, Kommentare bleiben, Validierungsregeln mit guten/schlechten Werten; MemFs: Save erzeugt Backup und atomare Datei.
- **Akzeptanz:** Änderung von `motd`/`max-players` übersteht Server-Neustart (E2E auf Kopie); ungültiger Port wird clientseitig abgelehnt; CI.
- **Konflikt:** neues Modul + Panel in `servers_page` (`view.blood:312-353`) → nach IMP-13/25, um Karten-Konflikte zu minimieren.

### IMP-21 — Spieler: Ops, Whitelist, Bans anzeigen und verwalten
- **Kategorie:** Feature · **P2** · **L** · **Welle W3** · **Worktree:** ja, neues `players.blood` (+ Panel)
- **Ist:** echte Dateien vorhanden: `ops.json` (2 Einträge), `whitelist.json` (`[]`), `banned-players.json` (`[]`), `banned-ips.json` (`[]`), `usercache.json`; keine Blood-Logik dafür.
- **Änderungen:**
  1. `players.blood` mit `@derive(std.Json)` Structs: `OpEntry { uuid, name, level: u64, bypassesPlayerLimit: bool }`, `NameUuid { uuid, name }`, `BanEntry { uuid?, name?, created?, source?, expires?, reason? }` (fehlende Felder optional). Lese-Funktionen `read_ops(root)` etc. mit `read_optional` + tolerantem Parse (leere/`[]`-Dateien ok; kaputte Datei → Warnung, kein Totalausfall).
  2. **Bevorzugter Weg bei laufendem Server:** Console-Befehle über die bestehende `send_command`-Schiene: `op <name>`, `deop <name>`, `whitelist add/remove <name>`, `whitelist on/off`, `ban <name> [reason]`, `pardon <name>`, `ban-ip`, `pardon-ip`. Das ist sicherer als Dateiedits (Paper schreibt die JSONs selbst und überschreibt externe Änderungen). UI-Aktionen erzeugen dieselben `ConsoleCommand`-Jobs (kein neuer Prozessweg) mit Bestätigung bei Ban/Op.
  3. **Datei-Weg bei gestopptem Server:** Ops/Whitelist direkt in die JSONs schreiben (atomar + Backup); UUID-Auflösung: erst `usercache.json` nach Name durchsuchen; sonst Offline-UUID berechnen: `UUID.nameUUIDFromBytes(("OfflinePlayer:"+name).getBytes(UTF_8))` = MD5 der Bytes mit Version-/Variant-Bits. Blood hat `std.crypto.md5` (`std/crypto/md5.blood`) — reine Funktion `offline_uuid(name) -> str` mit bekanntem Vektor testen (z. B. `OfflinePlayer:Notch` → `75936d8e-...`; den exakten Sollwert zur Implementierung per bekanntem Java-Vektor prüfen). **Achtung Floodgate/Geyser:** Bedrock-Spieler haben abweichende UUIDs (Präfix `00000000-0000-...` im echten `ops.json` ist so ein Fall!); diese nicht neu berechnen, sondern nur aus `usercache`/bestehenden Dateien übernehmen und im UI kennzeichnen.
  4. UI: Panel „Players" auf der Server-Detail-/Kartenansicht mit vier Abschnitten (Ops, Whitelist, Bans, Online? Online-Spieler nur über `list`-Befehl + Log-Parsing — optional in IMP-28); Listen mit Entfernen-Buttons und Hinzufügen-Feldern; Aktionen zeigen den ausgeführten Befehl/die geschriebene Datei.
  5. Tests: JSON-Roundtrip Ops/Whitelist/Bans; `offline_uuid`-Vektor; `usercache`-Suche; Befehlsbuilder (keine Injektion: Name wird als ein Argument in den Befehlsstring eingefügt — Console-Befehle sind kein Shell, aber Newlines im Namen müssen abgelehnt werden: `validate_player_name` erlaubt `[A-Za-z0-9_. ]`? MC-Namen: `[A-Za-z0-9_]{3,16}`, Floodgate-Namen können Leerzeichen/Punkte haben (siehe `.vwtFafaYT` und Floodgate-Präfix) → Newlines/`\r` generell verbieten, Länge ≤ 32).
- **Akzeptanz:** auf einer Server-Kopie: Op/Whitelist-Eintrag per Datei-Weg erzeugt gültiges JSON; Befehls-Weg wird gegen den echten laufenden Server nur mit einem Test-Account oder als Code-Review getestet (keine echten Spieler sperren); CI.
- **Konflikt:** neues Modul; UI-Panel in `servers_page`/Detail (IMP-25) → nach IMP-25 oder als eigenes Panel an bestehender Karte.

### IMP-22 — Erststart-Assistent, start.bat-Import, automatisches Laden der Versionen
- **Kategorie:** UX/Feature · **P2** · **M** · **Welle W2** · **Worktree:** ja, `startscript.blood` (+ Servers-Seite/State)
- **Ist:** Versionen müssen manuell geladen werden (`view.blood:238`); kein Java-Check im Create-Flow; `start.bat` des echten Servers enthält wertvolle Vorgaben, wird aber nicht gelesen.
- **Änderungen:**
  1. `startscript.blood` (rein): `parse_start_bat(text) -> StartScript { java_exe: Option<str>, xms_mb: Option<u64>, xmx_mb: Option<u64>, jar: Option<str>, extra_args: Vec<str> }`; erkenne `set "JAVA_EXE=..."`, `if not exist ... set JAVA_EXE=...` (den letzten/fest codierten Pfad als Kandidat), `-Xms1G/-Xmx3G` (G/M), `-jar <name>.jar`, `nogui` ignorieren, `-D...` sammeln. Tests mit dem **echten** `G:\mc 26.4.1\start.bat`-Inhalt als Fixture (Pfad im Test als Text einbetten, nicht zur Laufzeit lesen).
  2. Import-Flow: nach Ordnerauswahl/Import zusätzlich `start.bat`/`start.sh` lesen (Worker im `Import`-Arm oder neuer `Job.InspectStartScript`); gefundene Werte im Import-Ergebnis mitliefern und als Vorschlag für Runtime-Einstellungen (IMP-10) und Memory übernehmen; Hinweis „We found start.bat with -Xmx3G and a JDK 25 path; use these?".
  3. Create-Flow: beim ersten Öffnen des Create-Formulars automatisch `LoadVersions` auslösen (einmalig pro State: `versions_auto_loaded`); der „Load Paper versions"-Button bleibt für manuelles Neuladen. Nach Version-Wahl den Build-Dropdown automatisch fokussieren/aufklappen? Nur State: `version_menu_open` nach erfolgreichem Versions-Load auf `true`? Besser nicht automatisch aufklappen, aber neueste stabile Version vorauswählen? Paper-Versionsliste ist absteigend sortiert (`paper.blood:63`); die erste ist die neueste MC-Version — vorauswählen und Builds laden, aber **Build-Auswahl bleibt Nutzerentscheidung** (PAPER_API.md: STABLE bevorzugen): nach dem Laden der Builds den ersten `stable`-Build vorselektieren (nicht den ersten Beta).
  4. Erststart-Assistent: wenn `servers.is_empty()`, auf Home **und** Servers-Seite einen 3-Schritte-Card-Flow anbieten: (1) Java-Status (IMP-10), (2) „Create new" vs „Import existing" (bestehende Formulare in einem Schritt-Container mit `wizard_step` State), (3) EULA + Start. Kein neues Seiten-Pflichtmodell — nur progressive Offenlegung der bestehenden Formulare (weniger Code, weniger Konflikte).
  5. Leerzustände auf jeder Seite prüfen und mit genau einer Primäraktion versehen (UX_REDESIGN Zeile 11): Content ohne Server, Console ohne Server (schon gut), Backups ohne Server (schon), Settings.
- **Tests:** VM: `parse_start_bat` mit dem echten Fixture (erwartet: xmx 3072, xms 1024, jar `server.jar`, JDK-Pfad erkannt); `mb_from_java_size`; Auto-Vorauswahl stabiler Build (reine Funktion `preferred_build(builds) -> Option<u64>`).
- **Akzeptanz:** neuer Nutzer sieht beim ersten Start Java-Status und einen klaren Pfad; Import des echten Servers übernimmt 3 G/JDK-Hinweis; Versionen sind ohne Button-Klick verfügbar; CI.
- **Konflikt:** `view.blood` Servers-Formulare + `update.blood` Nav/Import; nach IMP-10 (Java-Karte) und IMP-13 (Kartenaktionen) sinnvoll.

### IMP-23 — Home-Dashboard mit echten Attention-Items und Server-Zusammenfassung
- **Kategorie:** UX/Feature · **P2** · **M** · **Welle W3** · **Worktree:** nein (`view.blood`, `state/update`, ggf. `metacache`)
- **Ist:** Home zeigt nur zwei Stat-Cards, eine generische Setup-Card und reine Registrierungszeilen (`view.blood:123-182`); „Backend" -Begriff (`:126`).
- **Änderungen:**
  1. Home-Karten pro Server: Name, Ordner (gekürzt), Version/Build/Typ aus dem Metadaten-Cache (IMP-24; ohne Cache: „Not scanned"), Plugin-Anzahl, EULA-Status, letzter Backup-Zeitpunkt (Backup-Ordner mtime/list), Laufzustand (nur für BloodMC-gestartete Server aus einer neuen globalen `running_directories: Vec<str>` im State, die über ConsoleLines/Start/Stop gepflegt wird — siehe IMP-11/02; ohne echten Zustand **nicht** „Running" behaupten, UX_REDESIGN Zeile 55).
  2. „Needs attention"-Liste (nur echte, ableitbare Punkte): EULA nicht akzeptiert; Metadaten unbekannt (noch nie gescannt); Paper-Update verfügbar? (braucht Cache/letzte Prüfung — IMP-24); Backup älter als 7 Tage oder nie (nur wenn Backup-Ordner bekannt); Server aktuell von BloodMC gestartet (Info). Jeder Eintrag hat eine Aktion (Scannen, EULA öffnen, Backups öffnen, Console öffnen).
  3. Stat-Card „Backend" in „Server registry"/"Local data" umbenennen (N-11); Online-Status bezieht sich nur noch auf das Laden der `servers.json` (Text „Registry ready"/"Registry unavailable").
  4. Quick Actions bleiben, werden aber an den echten Zustand angepasst (z. B. „Import your first server" nur bei leerer Liste).
  5. Letzte Aktivität: ohne Event-History **keine** erfundene Aktivität (UX_REDESIGN Zeile 43); stattdessen die letzten Backups (echte Daten) als „Recent backups".
- **Tests:** reine View-Model-Funktion `build_attention(servers, meta_cache, backups, running) -> Vec<AttentionItem>` mit VM-Tests (EULA-Fall, altes Backup, unbekannte Metadaten).
- **Akzeptanz:** Home beantwortet die drei Fragen aus UX_REDESIGN ohne Scrollen; keine falschen Running-Angaben; CI-Render-Test (IMP-36).
- **Konflikt:** `view.blood` Home + State; nach IMP-24 und IMP-18, damit echte Daten verfügbar sind.

### IMP-24 — Metadaten-Cache mit Fingerprint und gezielter Invalidierung (BMC-002-Rest)
- **Kategorie:** Infra/Feature · **P2** · **M** · **Welle W2** · **Worktree:** ja, neues `metacache.blood`
- **Ist:** `scan_server` läuft bei jedem Scan/Start/Content-Check neu und liest u. a. das ganze Server-JAR (`metadata.blood:197-229`) und alle Plugin-JARs (Inventory); keine Persistenz außer der Registry.
- **Änderungen:**
  1. `metacache.blood`: Datei `<data_dir>/meta-cache.json` mit `Vec<CachedMeta { directory_key: str (canonical), metadata: ServerMetadata, scanned_at: i64, fingerprint: ServerFingerprint }>`; Fingerprint: `server.jar` (oder gewähltes JAR) `size+mtime`, `server.properties` `size+mtime`, `eula.txt` mtime, `plugins/` Anzahl + Summe der mtimes/Größen (oder max mtime), `logs/latest.log` Größe/mtime. Reine Fingerprint-Vergleichsfunktion testen.
  2. `scan_server_cached(directory, force) -> ServerMetadata`: Fingerprint berechnen (nur `stat`/`list`, keine JAR-Lektüre); bei Treffer und `!force` Cache liefern; sonst `scan_server` (bestehend) und Cache aktualisieren/atomar speichern.
  3. Invalidierung nach Aktionen: Create/Import/Scan/UpdatePaper/Install/UpdateContent/Restore/Backup? (Backup ändert keine Serverdateien außer lesend; Restore schon) setzen den Eintrag für das Directory auf „dirty" oder aktualisieren ihn direkt mit dem bereits gescannten Ergebnis (die Jobs liefern teilweise schon Metadata mit, z. B. `PaperUpdated`).
  4. Worker: `ScanServer` nutzt Cache (force über Msg? „Rescan" -Button erzwingt); `StartServer`/Content-Jobs nutzen ebenfalls `scan_server_cached`; die teure JAR-Manifest-Lektüre passiert so nur bei Änderung.
  5. Cache-Datei ist reine BloodMC-Daten (kann jederzeit gelöscht werden); unbekannte Felder/Versionen tolerant behandeln (Schema-Version).
- **Tests:** VM: Fingerprint-Equality/Change-Erkennung mit einfachen Structs; MemFs: erster Scan füllt Cache, zweiter Scan ohne Änderung liest keine JAR (wie beobachten? über einen Zähler/Test-Fs schwierig — alternativ testen, dass Cache-Treffer das gespeicherte Metadata zurückgibt und eine veränderte mtime neu scannt; die „keine JAR-Lektüre"-Eigenschaft per Code-Review).
- **Akzeptanz:** wiederholtes Öffnen/Scannen des echten Servers ist spürbar schneller (Plugin-Inventory aus Cache? Achtung: `inventory` liest Plugin-Metadaten selbst — der Cache deckt nur `ServerMetadata`; für Plugin-Inventory einen zweiten Cache `content-cache.json` mit `ContentRecord`-ähnlichen `UnmanagedInfo { path, size, mtime, name, version }` ergänzen, damit `inventory` die ZIP-Lektüre überspringen kann. Das ist größer — als optionalen Teil 2 markieren).
- **Konflikt:** neues Modul + Worker-Aufrufe; State/UI fast nicht; gut parallel baubar, Integration nur Worker.

### IMP-25 — Server-Detailansicht / IA-Rework (schrittweise, kein Big Bang)
- **Kategorie:** UX · **P2** · **L** · **Welle W3** · **Worktree:** nein (`view.blood`, `state/update`)
- **Ist:** Servers-Seite ist ein langer Scroll mit Create-Formular, Import-Formular und allen Karten (`view.blood:312-353`); UX_REDESIGN will durchsuchbare Liste + Detail.
- **Änderungen (inkrementell, damit kein riesiger Rewrite):**
  1. State: `servers_query: str`, `selected_server: Option<str>` (Directory) für die Detailansicht; Msg `ServersQuery`, `OpenServerDetail { directory }`, `CloseServerDetail`.
  2. Servers-Seite oben: Suchfeld + kompakte Serverzeilen (Name, Version aus Cache, Status-Badge, „Manage" -Button); Create/Import in zwei aufklappbaren Panels (Standard: zugeklappt, wenn Server existieren; leer: offen wie heute).
  3. Detail-Panel (ersetzt die heutige Inline-Metadaten-Karte): Header mit Name/Ordner/Aktionen (Console, Backups, Content, Rename, Delete, Ordner öffnen), darunter Tabs/Abschnitte: Overview (Metadaten/EULA/Paper-Update), Properties (IMP-20), Players (IMP-21), Files/Logs (IMP-27), Danger Zone (Delete/Restore-Hinweise). Tabs als State `server_tab: ServerTab` + Msg.
  4. Bestehende Funktionen werden **nicht** umgeschrieben, nur in das Detail-Layout verschoben (Metadaten-Panel `metadata_panel`, EULA-Card, Scan-Button).
  5. Schmale Breite: Detail bricht unter 900 px unter die Liste (einfaches bedingtes Layout; Blood hat keine Media-Queries — Breite liegt dem Draw nicht direkt vor? `ui.View` könnte Breite über Layout-Messung haben; zur Not feste Schwellen über `Scene`-Größe im State? **Nicht erfinden:** zunächst nur sicherstellen, dass feste Breiten (236 Sidebar + 340/320 Felder) bei 1120 min passen und Scrollen bleibt; responsive Feinarbeit ist IMP-37).
- **Tests:** Render-Test (IMP-36) öffnet jedes Detail-Tab mit gefülltem State und rendert ohne Trap; Handle-Tests für Suche/Filter und Tab-Wechsel.
- **Akzeptanz:** alle heutigen Funktionen sind noch erreichbar (Checkliste aus IMP-36); keine doppelte State-Quelle; CI.
- **Konflikt:** größte View-Änderung; **erst nach** IMP-13/16/20/21, damit deren Panels gleich einsortiert werden; ein Agent, ein Branch.

### IMP-26 — Befehlspalette und Tastaturkürzel
- **Kategorie:** Feature/UX · **P3** · **M** · **Welle W3** · **Worktree:** teilweise (`state/update/view`, neue `commands.blood`)
- **Ist:** keine globalen Kürzel; alle Aktionen nur per Maus.
- **Änderungen:**
  1. `commands.blood`: statische Liste `Command { id, title, keywords, page?, run: Msg }` für Navigation (Home/Servers/Content/Console/Backups/Settings), serverbezogene Aktionen (erster/ausgewählter Server: Start/Stop/Backup/Scan/Content), App-Aktionen (Check updates, Refresh). Reine Filterfunktion `filter_commands(query) -> Vec<Command>` (Titel/Keywords/Id, case-insensitive) + VM-Tests.
  2. Overlay in `draw` (über `v.stack`/`zstack` — per `blood show ui.View.stack`/Beispiele prüfen; falls kein Overlay-Container sauber nutzbar, als ersetzender oberer Bereich im Main-Column rendern): Suchfeld, Ergebnisliste, Enter führt ersten Treffer aus, Escape schließt.
  3. Tastatur: `v.key("k", mods, Msg.TogglePalette)`? Die genaue Modifier-Signatur per `blood show ui.View.key` prüfen (Guide ui.md:18: `v.key(key, mods, msg)`); Strg+K / Cmd+K; Escape; zusätzlich Strg+1..6 für Navigation. Achtung: Tastatur-Events aus Textfeldern dürfen nicht doppeln — das Framework routet `v.key` ggf. global; im Test/Manuell prüfen, dass Tippen im Suchfeld kein Kürzel auslöst (ggf. nur wenn Palette offen oder Fokus nicht im Feld).
  4. State: `palette_open: bool`, `palette_query: str`, `palette_index: u64`.
- **Akzeptanz:** Strg+K öffnet; Tippen filtert; Enter navigiert/löst Aktion aus; Escape schließt; keine Trap bei leerem State; CI-Render-Test.
- **Konflikt:** `view.blood`/`update.blood`/`state.blood`; nach IMP-25, um Navigations-Msgs nicht doppelt zu bauen.

### IMP-27 — Log-Viewer für `logs/latest.log` und archivierte Logs; Ordner öffnen
- **Kategorie:** Feature · **P2** · **S** · **Welle W2** · **Worktree:** ja, Erweiterung von `lifecycle.blood`/neue `logview.blood`
- **Ist:** Console zeigt nur `.bloodmc/console.log`; für extern gestartete Server (z. B. über `start.bat`) existiert diese nicht, obwohl Paper `logs/latest.log` schreibt (54 KB auf dem Testserver).
- **Änderungen:**
  1. `logview.blood`: `paper_log_path(dir) = dir/logs/latest.log`; wiederverwendbarer Tail-Cursor aus IMP-08 auf beliebige Pfade anwenden (Cursor-Struktur ist pfadbasiert — einfach zweiten Cursor-Typ/Key nutzen).
  2. Console-Seite bekommt eine Quellen-Umschaltung: „BloodMC console" vs „Paper log (latest.log)"; für letztere funktionieren Tail/Filter/Copy (IMP-12) ohne Prozessbesitz.
  3. Zusätzlich „Open logs folder" (Explorer, wie IMP-18) und „Open console.log location".
  4. Archivierte `.log.gz` in v1 **nicht** lesen (Blood `zip` kann kein gzip; kein `gz`-Paket gesehen) — nur auflisten und im Explorer zeigen; keine erfundene API.
  5. Tests: Pfad-/Quellenauswahl rein; Tail-Cursor-Tests aus IMP-08 wiederverwenden.
- **Akzeptanz:** für einen per `start.bat` gestarteten Server zeigt die Paper-log-Quelle live `latest.log`-Zeilen; CI.
- **Konflikt:** Console-View mit IMP-12 → gemeinsam/kurz danach; Worker bekommt einen `ConsolePoll`-Parameter `source` (State `console_source: LogSource`).

### IMP-28 — System-/Server-Monitoring: RAM/Uptime/Port, optional TPS/MSPT
- **Kategorie:** Feature · **P3** · **L** · **Welle W3** · **Worktree:** ja, neues `monitor.blood`
- **Ist:** keine Ressourcenanzeige; `spark` ist auf dem echten Server installiert (könnte später Daten liefern).
- **Änderungen (inkrementell):**
  1. **Teil A (S/M): Prozess-Metriken für BloodMC-gestartete Server.** Neuer Job `ProcessStats { directory, pid }` (oder an ConsoleLines anhängen): Windows `tasklist /FI "PID eq <pid>" /FO CSV /NH` per `Process.run` mit `timeout_ns=5s`; CSV-Zeile parsen (Working Set-Spalte, Speicher in KB); Uptime aus `RunningServer.started_at` (neues Feld mit `unix_nanos` beim Start). Reine Parser-Funktion `parse_tasklist_csv(text, pid) -> Option<u64 ram_kb>` testen. POSIX: `ps -o rss= -p <pid>` (später). Anzeige in der Console-Statuszeile (RAM MB, Uptime hh:mm:ss).
  2. **Teil B (M): Server-Ping (SLP).** Minecraft Server List Ping über TCP mit `std.sys.Net` (Handshake + Status Request, JSON-Response mit `version.name`, `players.online/max`, `description`); eigenes kleines Protokoll-Modul `slp.blood` mit VarInt-Encode/Decode (reine Funktionen + Tests mit aufgezeichneten Bytes). Damit auch extern laufende Server Status/Spielerzahl zeigen. Nur wenn die `std.sys.Net`-Client-API (`blood map std.sys.Net`/`std.sys.dial`?) einen TCP-Connect ohne eigenen Reactor erlaubt; sonst auf Teil A beschränken und B zurückstellen.
  3. **Teil C (L, optional): TPS/MSPT.** Paper antwortet auf den Console-Befehl `tps` mit einer formatierten Zeile; Korrelation über den Console-Ring (Befehl senden, nächste passende Zeile innerhalb 2 s parsen) — asynchron und brüchig. Besser: spark-API/`/health`? spark exposes einen lokalen HTTP-Port nur bei Konfiguration. **Empfehlung:** v1 nur RAM/Uptime + SLP-Spielerzahl; TPS erst mit einer sauberen Request/Response-Korrelation (eigener Job mit Warte-Schleife im Worker und Timeout), wenn Teil A/B stabil sind.
- **Tests:** tasklist-CSV-Parser, VarInt-Codec, SLP-JSON-Parser mit Fixture; keine Live-Netz-Tests in CI.
- **Akzeptanz:** Console zeigt RAM/Uptime des eigenen Java-Prozesses; SLP zeigt Spielerzahl für `127.0.0.1:25572` (manuell); CI.
- **Konflikt:** neues Modul; kleine Console-Status-Erweiterung nach IMP-12.
