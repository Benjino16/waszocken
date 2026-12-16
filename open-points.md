# Offene Punkte Backend

Stand: 16.12.2026. Ergänzt [requirements.md](requirements.md).

## Noch umzusetzen

- **NF-5 SSE:** Vorerst reicht Polling, SSE kommt eventuell später.

## Zu klären

- **Backups außerhalb des Servers:** Das Backend behält die letzten 7 täglichen Backups in `BACKUP_DIR` (Standard `data/backups`, im Container `/data/backups` setzen). Offen ist, ob sie zusätzlich außerhalb des Servers landen sollen.
- **Reverse Proxy:** Dort muss `CLIENT_IP_HEADER` gesetzt werden, z. B. auf `X-Real-IP`, und der Proxy muss diesen Header immer selbst überschreiben. Sonst teilen sich alle Nutzer ein Rate-Limit, oder Clients können ihre IP fälschen.
- **Rate-Limits mit echter Nutzung prüfen:**
  - Endpunkte mit Token: 5 Anfragen pro Sekunde, Puffer 50.
  - Listen anlegen: 5 am Stück, danach eine pro Minute.
  - Steam: einer alle 1,5 Sekunden, Puffer 10.
  - Wie oft das Frontend pollt, beeinflusst die Werte.
- **`.sqlx/` aktuell halten:** Der Docker-Build prüft SQL gegen `backend/.sqlx/` statt gegen eine Datenbank. Nach jeder Änderung an einer `query!`-Abfrage oder am Schema `cargo sqlx prepare` in `backend/` ausführen und das Ergebnis mit committen, sonst schlägt der Build fehl.
- **Initial-Migration einfrieren:** Bis zum ersten Deployment darf sie noch geändert werden (danach `sqlx database reset -y`). Ab dann nur noch neue Migrationen.
- **Steam-APIs ohne offizielle Dokumentation:** `SearchSuggestions` und `GetItems` sind nicht offiziell dokumentiert und können sich ändern. Mit `cargo test steam_live -- --ignored` lässt sich prüfen, ob sie noch funktionieren.
- **Steam-Sprache ist fest `english`:** Titel und Suche sind dadurch englisch, passend zur englischen Oberfläche und unabhängig von der Region der Liste.
- **Bewusst in Kauf genommen, bei Bedarf ändern:**
  - `PATCH` auf Einträge liest erst und schreibt dann. Ändern zwei Leute gleichzeitig verschiedene Felder, kann eine Änderung verloren gehen.
  - Steams Suche liefert manchmal Treffer, die nicht wirklich passen.
  - `service::entries` hängt an `worker::price_queue`. Die Queue könnte in ein neutrales Modul wandern.
