# Offene Punkte Backend

Stand: 16.12.2026. Ergänzt [requirements.md](requirements.md).

## Noch umzusetzen

- **NF-8 Deployment**
  - React-Build ins Binary einbetten (z. B. `rust-embed`), dazu ein SPA-Fallback auf `index.html` für alle Pfade außerhalb von `/api`.
  - Statisches musl-Binary.
  - Docker-Image auf Basis von `scratch`, läuft nicht als root, Volume für `/data`.
  - `BACKUP_DIR=/data/backups` setzen, damit die Backups im Volume liegen.
  - `cargo sqlx prepare` ausführen und `.sqlx/` einchecken. Ohne das braucht der Docker-Build eine Datenbank, weil die `query!`-Makros SQL beim Kompilieren prüfen.
- **NF-5 SSE:** Vorerst reicht Polling, SSE kommt eventuell später.

## Zu klären

- **TLS unter musl:** reqwest nutzt `aws-lc-rs`, und das ist C-Code, der für musl cross-kompiliert werden muss. Macht das Probleme, wechseln wir auf `rustls-no-provider` mit `ring`.
- **Backups außerhalb des Servers:** Das Backend behält die letzten 7 täglichen Backups in `BACKUP_DIR` (Standard `data/backups`, im Container `/data/backups` setzen). Offen ist, ob sie zusätzlich außerhalb des Servers landen sollen.
- **Reverse Proxy:** Dort muss `CLIENT_IP_HEADER` gesetzt werden, z. B. auf `X-Real-IP`, und der Proxy muss diesen Header immer selbst überschreiben. Sonst teilen sich alle Nutzer ein Rate-Limit, oder Clients können ihre IP fälschen.
- **Rate-Limits mit echter Nutzung prüfen:**
  - Endpunkte mit Token: 5 Anfragen pro Sekunde, Puffer 50.
  - Listen anlegen: 5 am Stück, danach eine pro Minute.
  - Steam: einer alle 1,5 Sekunden, Puffer 10.
  - Wie oft das Frontend pollt, beeinflusst die Werte.
- **Initial-Migration einfrieren:** Bis zum ersten Deployment darf sie noch geändert werden (danach `sqlx database reset -y`). Ab dann nur noch neue Migrationen.
- **Steam-APIs ohne offizielle Dokumentation:** `SearchSuggestions` und `GetItems` sind nicht offiziell dokumentiert und können sich ändern. Mit `cargo test steam_live -- --ignored` lässt sich prüfen, ob sie noch funktionieren.
- **Steam-Sprache ist fest `english`:** Titel und Suche sind dadurch englisch, passend zur englischen Oberfläche und unabhängig von der Region der Liste.
- **Bewusst in Kauf genommen, bei Bedarf ändern:**
  - `PATCH` auf Einträge liest erst und schreibt dann. Ändern zwei Leute gleichzeitig verschiedene Felder, kann eine Änderung verloren gehen.
  - Steams Suche liefert manchmal Treffer, die nicht wirklich passen.
  - `service::entries` hängt an `worker::price_queue`. Die Queue könnte in ein neutrales Modul wandern.
