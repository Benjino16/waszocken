1. Liste & Zugang
UC-1 Liste anlegen: Man gibt einen Namen ein; die Region kommt aus der Browser-Sprache (sonst US) und ist in den Einstellungen änderbar und bekommt einen dauerhaften Einladungslink. Dazu kommt die Warnung: Jeder mit dem Link hat volle Rechte, der Link kann nicht widerrufen werden, und die Liste wird nach 12 Monaten Inaktivität gelöscht.
UC-2 Liste öffnen: Über den Link kommt man in die Liste. Das Frontend merkt sich den Token im localStorage.
UC-3 Meine Listen: Eine lokale Übersicht der Listen, die man schon geöffnet hat (nur im Browser, es gibt keine Accounts).
UC-4 Einstellungen der Liste: Name und Region bzw. Währung ändern. Wechselt die Region, holt der Hintergrund-Job die Preise neu. Bis dahin zeigt das Frontend „Preis wird geladen“.
2. Mitglieder
UC-5 Mitglied auswählen: Beim Öffnen der Liste wählt man ein bestehendes Mitglied aus. Die Auswahl wird pro Liste lokal gespeichert.
UC-6 Mitglied anlegen: Der Name ist pro Liste eindeutig, ohne Unterscheidung von Groß- und Kleinschreibung. Leerzeichen am Anfang und Ende werden abgeschnitten.
UC-7 Mitglied wechseln: Jederzeit möglich, ohne Prüfung.
UC-8 Mitglied umbenennen: Dabei gilt dieselbe Eindeutigkeitsregel.
UC-9 Mitglied entfernen: Seine Stimmen und Besitz-Markierungen werden gelöscht. Spiele, die es hinzugefügt hat, bleiben und werden als „von ehemaligem Mitglied“ angezeigt.
3. Spiele hinzufügen
UC-10 Spiel suchen: Typeahead-Suche über die Provider-Schnittstelle (zum Start Steam). Es werden nur Spiele angezeigt, keine DLCs oder Bundles. Die Suche ist debounced, Ergebnisse werden zwischengespeichert.
UC-11 Provider-Spiel hinzufügen: Übernimmt ein Suchergebnis in die Liste. Pro Liste kann ein Spiel nur einmal vorkommen, und kein anderer Eintrag darf denselben Titel haben (siehe UC-12). Gespeichert wird auch, wer es wann hinzugefügt hat.
UC-12 Manuellen Eintrag anlegen: Für Spiele, die es nicht beim Provider gibt, oder für Varianten wie „Minecraft mit Modpack X“. Pflicht ist ein Titel, optional sind Cover-URL und Link. Ohne Cover zeigt das Frontend einen Platzhalter mit den Anfangsbuchstaben. Manuelle Einträge haben keinen Preis. Titel sind pro Liste eindeutig, über Provider-Spiele und manuelle Einträge hinweg, auch entfernte Einträge belegen ihren Titel. Verglichen wird ohne Unterscheidung von Groß- und Kleinschreibung, ohne ™/®/© und mit zusammengefassten Leerzeichen. Ein doppelter Titel wird mit 409 abgelehnt.
UC-13 Notiz: Jeder Eintrag, ob vom Provider oder manuell, kann eine Notiz haben, z. B. „nur Koop-Kampagne“.
UC-14 Spieldaten anzeigen: Cover, Titel und Notiz. Bei Provider-Spielen zusätzlich der aktuelle Preis, der Originalpreis und der Rabatt in Prozent, jeweils in der Region der Liste.
UC-15 Preise aktualisieren: Preise werden nur bei Bedarf aktualisiert. Wird eine Liste abgerufen, stößt das Backend für ihre aktiven Provider-Spiele einen Abruf an, wenn der Preis in der Region der Liste fehlt oder älter als 1 Stunde ist. Den Abruf erledigt ein Hintergrund-Worker; die Antwort wartet nicht darauf und liefert den bisherigen Preis bzw. „Preis wird geladen“. Das Frontend fragt nie direkt bei Steam an.
4. Bewerten
UC-16 Abstimmen: Dislike (−1), Like (+1) oder Super Like (+2), ohne Limit für Super Likes. Jedes Mitglied hat eine Stimme pro Spiel, und eine neue Wahl überschreibt die alte.
UC-17 Stimme zurücknehmen: Zurück auf neutral.
UC-18 Besitz markieren: „Habe ich schon“ an- und ausschalten. Das ist unabhängig von der Stimme. Jeder Besitzer zählt +1 zum Score.
UC-19 Übersicht pro Spiel: Gesamtscore, wer wie abgestimmt hat und wer das Spiel besitzt.
5. Liste verwalten
UC-20 Sortierung: Zuerst die aktiven Spiele nach Score absteigend (Summe der Stimmen plus Anzahl der Besitzer). Bei Gleichstand entscheidet der Gruppenpreis aufsteigend: aktueller Preis inklusive Rabatt mal Anzahl der Mitglieder, die das Spiel noch nicht besitzen. Spiele ohne Preis (manuell, „Preis wird geladen“ oder in der Region nicht erhältlich) kommen hinter die mit Preis. Danach entscheidet das Datum des Hinzufügens. Darunter die gespielten Spiele, zuletzt gespielte zuerst. Score und Sortierung berechnet das Backend.
UC-21 Als „kollektiv gespielt“ markieren: Das Spiel rutscht nach unten, und das Datum wird gespeichert. Die Stimmen werden eingefroren: Sie bleiben sichtbar, lassen sich aber nicht mehr ändern (das Backend antwortet mit 409). Der Besitz-Status bleibt änderbar.
UC-22 Markierung „gespielt“ aufheben: Das Spiel kommt zurück in die aktive Liste, und die Stimmen sind wieder bearbeitbar.
UC-23 Spiel entfernen: Weiches Löschen (removed_at).
UC-24 Entfernte Spiele wiederherstellen: Als Schutz gegen Fehlklicks, weil jeder alles darf.
6. System / Betrieb
UC-25 Automatisches Aufräumen: Ein täglicher Job löscht Listen, die seit 12 Monaten inaktiv sind. Außerdem löscht er Preise, die von keinem aktiven Eintrag in einer Liste mit passender Region mehr referenziert werden. Als Aktivität zählt jeder Zugriff mit gültigem Token, last_activity_at wird höchstens einmal pro Tag aktualisiert.
UC-26 Backups: Ein täglicher Job erstellt ein Backup mit VACUUM INTO und behält die letzten N davon.
7. Technisch / nicht-funktional
NF-1 Sicherheit: Der Token hat mindestens 128 Bit Zufall und wird in der DB nur als Hash gespeichert. Token-Lookups und das Anlegen von Listen haben ein Rate-Limit. Header Referrer-Policy: no-referrer.
NF-2 Provider-Abstraktion: Ein Trait GameProvider mit search und details, dazu ein Mock für Tests. Spiele werden intern über provider + external_id identifiziert, Steam-Felder bleiben im Provider.
NF-3 Steam: Requests sind auf etwa 200 pro 5 Minuten gedrosselt, mit Backoff bei 429/403/null. Steam wird nie innerhalb einer DB-Transaktion aufgerufen.
NF-4 Geld: Preise werden als Integer in Cent plus Währung gespeichert.
NF-5 Aktualisierung: Zum Start Polling, später ggf. SSE.
NF-7 Datenbank: SQLite mit WAL, busy_timeout, foreign_keys = ON und synchronous = NORMAL. Die Migrationen sind per sqlx::migrate!() ins Binary eingebettet.
NF-8 Deployment: Ein einziges Binary mit eingebettetem React-Build und SPA-Fallback. Es nutzt rustls und wird statisch gegen musl gelinkt. Docker-Image auf Basis von scratch oder distroless, läuft nicht als root, ein Volume für /data. TLS übernimmt der Reverse Proxy davor.