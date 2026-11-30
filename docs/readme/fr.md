# RustE

[English](../../README.md) · [Autres langues](../../README.md#languages)

RustE est un moteur d’exécution écrit en Rust pour les agents d’IA qui utilisent des outils. Il privilégie le fonctionnement en local. Lancez un agent en ligne de commande ou intégrez le moteur à votre application Rust avec le SDK, en fournissant vos propres outils et votre mode de stockage.

## Ce que RustE permet

- Choisissez le répertoire de travail, les instructions système, le serveur de modèles et les outils autorisés dans un profil. Vérifiez les permissions et validez-les dans un terminal. Vous pourrez ensuite réutiliser le même profil en mode interactif ou automatisé.
- Autorisez l’agent à lister les fichiers du projet, à les lire et à y faire des recherches. Si vous activez l’écriture, le journal de l’espace de travail permet d’annuler les modifications prises en charge.
- Ajoutez des outils MCP locaux avec un accès isolé au système de fichiers. Les connexions réseau directes demandent une autorisation explicite et leurs métadonnées figurent dans un rapport privé. Le démarrage, la consultation du profil et son approbation se font hors ligne.

## Premiers pas sous Linux

Téléchargez l’archive Linux x86-64 et le fichier `SHA256SUMS` depuis les [versions publiées sur GitHub](https://github.com/KertarTheDev/RustE/releases). Le binaire v0.1.0 nécessite glibc 2.39 ou une version ultérieure et un noyau disposant de `openat2` et de procfs. Les outils intégrés fonctionnent sans Bubblewrap ni slirp4netns.

~~~sh
sha256sum --strict --ignore-missing --check SHA256SUMS &&
  tar -xzf ruste-v0.1.0-linux-x86_64.tar.gz &&
  ./ruste-v0.1.0-linux-x86_64/ruste init my-agent &&
  cd my-agent
~~~

Dans `ruste.toml`, renseignez l’URL de votre serveur d’inférence compatible avec OpenAI dans `model.base_url` et le nom du modèle dans `model.model`. Sur votre machine, l’URL peut par exemple être `http://127.0.0.1:8080/v1`. Si le serveur demande une clé, définissez la variable d’environnement `RUSTE_API_KEY`. Placez les instructions de l’agent dans `SYSTEM.md`.

~~~sh
../ruste-v0.1.0-linux-x86_64/ruste doctor
../ruste-v0.1.0-linux-x86_64/ruste permissions
../ruste-v0.1.0-linux-x86_64/ruste run
~~~

Vérifiez et validez le profil quand RustE vous y invite, puis saisissez une tâche. Le [guide d’utilisation en anglais](../user.md) décrit le mode sans terminal, l’annulation des changements et les prérequis des extensions MCP.

## Intégrer RustE à une application

Le SDK hors ligne contient les bibliothèques, les dépendances verrouillées et un exemple d’application autonome. Après extraction, utilisez Rust 1.89 ou une version ultérieure pour lancer cet exemple d’écho. Il fonctionne sans serveur de modèles.

~~~sh
cargo run --locked --offline -p local-agent-core --example echo -- hello
~~~

[Guide d’intégration](../embedding.md) · [Configuration](../configuration.md) · [Publication des versions](../release.md)

## Projet et assistance

RustE est sous licence MIT. Les composants issus de Pi conservent leurs mentions de droits d’auteur et leurs références. Les dépendances tierces gardent leurs propres licences.

[Journal des changements](../../CHANGELOG.md) · [Contribuer](../../CONTRIBUTING.md) · [Code de conduite](../../CODE_OF_CONDUCT.md) · [Signaler une vulnérabilité](../../SECURITY.md) · [Licence](../../LICENSE) · [Crédits](../attribution.md)
