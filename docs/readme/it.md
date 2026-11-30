# RustE

[English](../../README.md) · [Altre lingue](../../README.md#languages)

RustE è un runtime scritto in Rust per agenti di IA che usano strumenti. È pensato per funzionare in locale. Puoi avviare un agente da riga di comando, oppure integrare il runtime nella tua applicazione Rust usando l’SDK e fornendo gli strumenti e lo spazio di archiviazione che ti servono.

## Cosa puoi fare

- Scegli in un profilo la cartella di lavoro, le istruzioni di sistema, il server del modello e gli strumenti consentiti. Controlla i permessi nel terminale e approvali. Potrai poi riusare lo stesso profilo in una sessione interattiva o in uno script senza terminale.
- Consenti all’agente di elencare, leggere e cercare i file di progetto. Se abiliti la scrittura, il registro dell’area di lavoro permette di annullare le modifiche supportate.
- Aggiungi strumenti MCP locali con accesso isolato al file system. Per le connessioni dirette alla rete serve un’autorizzazione esplicita. I metadati delle connessioni finiscono in un rapporto privato. Avvio, consultazione e approvazione funzionano offline.

## Per iniziare su Linux

Scarica l’archivio Linux x86-64 e il file `SHA256SUMS` dalle [release su GitHub](https://github.com/KertarTheDev/RustE/releases). L’eseguibile della v0.1.0 richiede glibc 2.39 o successiva e un kernel che supporti `openat2` e procfs. Gli strumenti integrati funzionano senza Bubblewrap e slirp4netns.

~~~sh
sha256sum --strict --ignore-missing --check SHA256SUMS &&
  tar -xzf ruste-v0.1.0-linux-x86_64.tar.gz &&
  ./ruste-v0.1.0-linux-x86_64/ruste init my-agent &&
  cd my-agent
~~~

In `ruste.toml` imposta `model.base_url` con l’indirizzo del tuo server di inferenza compatibile con OpenAI e `model.model` con il nome del modello. Se il server gira sulla tua macchina, l’indirizzo può essere, per esempio, `http://127.0.0.1:8080/v1`. Imposta la variabile d’ambiente `RUSTE_API_KEY` se il server richiede una chiave. Scrivi le istruzioni per l’agente in `SYSTEM.md`.

~~~sh
../ruste-v0.1.0-linux-x86_64/ruste doctor
../ruste-v0.1.0-linux-x86_64/ruste permissions
../ruste-v0.1.0-linux-x86_64/ruste run
~~~

Quando richiesto, controlla e approva il profilo, poi inserisci un compito. La [guida utente in inglese](../user.md) spiega come avviare RustE senza terminale, annullare modifiche e configurare le estensioni MCP.

## Integra RustE nella tua applicazione

L’SDK offline include le librerie, le versioni fissate delle dipendenze e un’applicazione di esempio indipendente. Dopo averlo estratto, esegui l’esempio echo con Rust 1.89 o successivo. Puoi provarlo anche senza un server per il modello.

~~~sh
cargo run --locked --offline -p local-agent-core --example echo -- hello
~~~

[Guida all’integrazione](../embedding.md) · [Configurazione](../configuration.md) · [Procedura di rilascio](../release.md)

## Progetto e supporto

RustE è distribuito con licenza MIT. Le parti derivate da Pi conservano le note di copyright e i riferimenti alle fonti. Le dipendenze di terze parti mantengono le rispettive licenze.

[Cronologia delle modifiche](../../CHANGELOG.md) · [Contribuire](../../CONTRIBUTING.md) · [Codice di condotta](../../CODE_OF_CONDUCT.md) · [Segnalare una vulnerabilità](../../SECURITY.md) · [Licenza](../../LICENSE) · [Attribuzioni](../attribution.md)
