# RustE

[English](../../README.md) · [Weitere Sprachen](../../README.md#languages)

RustE ist eine in Rust geschriebene Laufzeit für KI-Agenten, die Werkzeuge verwenden. Sie ist auf den lokalen Betrieb ausgelegt. Starte einen Agenten über die Kommandozeile oder binde die Laufzeit über das SDK in deine Rust-Anwendung ein. Dort legst du eigene Werkzeuge und die Speicherung fest.

## Was RustE kann

- In einem Profil legst du Arbeitsverzeichnis, Systemprompt, Modell-Endpunkt und erlaubte Werkzeuge fest. Die wirksamen Berechtigungen prüfst und bestätigst du im Terminal. Danach kannst du das Profil interaktiv oder ohne Terminal verwenden.
- Der Agent kann Projektdateien auflisten, lesen und durchsuchen. Wenn du Schreibzugriff freigibst, lassen sich unterstützte Änderungen über das Journal im Arbeitsverzeichnis rückgängig machen.
- Lokale MCP-Werkzeuge laufen mit isoliertem Dateisystemzugriff. Direkte Netzwerkverbindungen benötigen eine ausdrückliche Freigabe. Die Verbindungsdaten stehen in einem privaten Bericht. Start, Prüfung und Freigabe funktionieren offline.

## Schnellstart unter Linux

Lade das Linux-x86-64-Archiv und `SHA256SUMS` von den [GitHub-Releases](https://github.com/KertarTheDev/RustE/releases) herunter. Die Binärdatei von v0.1.0 setzt glibc ab Version 2.39 und einen Kernel mit `openat2` und procfs voraus. Die integrierten Werkzeuge kommen ohne Bubblewrap und slirp4netns aus.

~~~sh
sha256sum --strict --ignore-missing --check SHA256SUMS &&
  tar -xzf ruste-v0.1.0-linux-x86_64.tar.gz &&
  ./ruste-v0.1.0-linux-x86_64/ruste init my-agent &&
  cd my-agent
~~~

Trage in `ruste.toml` unter `model.base_url` und `model.model` die Adresse deines OpenAI-kompatiblen Inferenzservers und den Modellnamen ein. Ein lokaler Server könnte unter `http://127.0.0.1:8080/v1` erreichbar sein. Falls dein Server einen Schlüssel verlangt, setze die Umgebungsvariable `RUSTE_API_KEY`. Die Anweisungen für den Agenten stehen in `SYSTEM.md`.

~~~sh
../ruste-v0.1.0-linux-x86_64/ruste doctor
../ruste-v0.1.0-linux-x86_64/ruste permissions
../ruste-v0.1.0-linux-x86_64/ruste run
~~~

Prüfe das Profil bei der ersten Abfrage, erteile die Freigabe und gib eine Aufgabe ein. Das [englische Handbuch](../user.md) erklärt den Betrieb ohne Terminal, die Rücknahme von Änderungen und die optionalen Voraussetzungen für MCP.

## In eine Rust-Anwendung einbinden

Das Offline-SDK enthält die Bibliotheken, festgeschriebene Abhängigkeiten und eine eigenständige Beispielanwendung. Entpacke das SDK und starte das Echo-Beispiel mit Rust 1.89 oder neuer. Es braucht keinen Modellserver.

~~~sh
cargo run --locked --offline -p local-agent-core --example echo -- hello
~~~

[Einbindung](../embedding.md) · [Konfiguration](../configuration.md) · [Veröffentlichung](../release.md)

## Projekt und Mitwirkung

RustE steht unter der MIT-Lizenz. Aus Pi übernommene Bestandteile behalten ihre Urheberrechtshinweise und Quellverweise. Für Abhängigkeiten Dritter gelten deren jeweilige Lizenzen.

[Änderungen](../../CHANGELOG.md) · [Mitwirken](../../CONTRIBUTING.md) · [Verhaltenskodex](../../CODE_OF_CONDUCT.md) · [Sicherheitsprobleme melden](../../SECURITY.md) · [Lizenz](../../LICENSE) · [Quellennachweise](../attribution.md)
