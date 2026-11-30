# RustE

[English](../../README.md) · [ほかの言語](../../README.md#languages)

RustE は、ツールを使う AI エージェントをローカル環境中心で動かすための Rust 製ランタイムです。CLI ですぐにエージェントを起動できます。SDK を使えば、自分の Rust アプリに組み込み、ツールやデータの保存方法を自由に選べます。

## RustE でできること

- 作業ディレクトリ、システムプロンプト、モデルの接続先、使用を許可するツールをプロファイルにまとめます。端末で実際の権限を確認して承認すると、同じプロファイルを対話モードでもヘッドレス実行でも使えます。
- エージェントにプロジェクト内のファイルの一覧表示、読み取り、検索を任せられます。書き込みを許可した場合、対応する変更は作業ディレクトリのジャーナルを使って取り消せます。
- ローカルの MCP ツールは、ファイルシステムへのアクセスを隔離した状態で使えます。ネットワークへの直接接続には明示的な許可が必要です。接続のメタデータは非公開のレポートに残ります。起動や設定の確認、承認はオフラインで行えます。

## Linux で始める

[GitHub のリリースページ](https://github.com/KertarTheDev/RustE/releases)で Linux x86-64 用のアーカイブと `SHA256SUMS` をダウンロードしてください。v0.1.0 のバイナリには glibc 2.39 以降と、`openat2` および procfs を利用できるカーネルが必要です。組み込みツールは Bubblewrap や slirp4netns を入れなくても使えます。

~~~sh
sha256sum --strict --ignore-missing --check SHA256SUMS &&
  tar -xzf ruste-v0.1.0-linux-x86_64.tar.gz &&
  ./ruste-v0.1.0-linux-x86_64/ruste init my-agent &&
  cd my-agent
~~~

`ruste.toml` の `model.base_url` に OpenAI 互換の推論サーバーの URL を、`model.model` にモデル名を設定します。手元のマシンでサーバーを動かしている場合は `http://127.0.0.1:8080/v1` などを指定します。サーバーが API キーを要求する場合は、環境変数 `RUSTE_API_KEY` を設定してください。エージェントへの指示は `SYSTEM.md` に書きます。

~~~sh
../ruste-v0.1.0-linux-x86_64/ruste doctor
../ruste-v0.1.0-linux-x86_64/ruste permissions
../ruste-v0.1.0-linux-x86_64/ruste run
~~~

承認の画面が表示されたらプロファイルを確認して承認し、タスクを入力します。ヘッドレス実行、変更の取り消し、MCP 拡張の準備については[ユーザーガイド（英語）](../user.md)を参照してください。

## Rust アプリに組み込む

オフライン SDK にはライブラリ、バージョンを固定した依存関係、独立したサンプルアプリが同梱されています。SDK を展開し、Rust 1.89 以降でエコーサンプルを実行できます。モデルサーバーを用意する必要はありません。

~~~sh
cargo run --locked --offline -p local-agent-core --example echo -- hello
~~~

[組み込みガイド](../embedding.md) · [設定リファレンス](../configuration.md) · [リリース手順](../release.md)

## プロジェクトとサポート

RustE のライセンスは MIT です。Pi に由来するコンポーネントには著作権表示と出典を残しています。サードパーティの依存関係にはそれぞれのライセンスが適用されます。

[変更履歴](../../CHANGELOG.md) · [コントリビュート](../../CONTRIBUTING.md) · [行動規範](../../CODE_OF_CONDUCT.md) · [脆弱性の報告](../../SECURITY.md) · [ライセンス](../../LICENSE) · [出典とクレジット](../attribution.md)
