# RustE

[English](../../README.md) · [其他語言](../../README.md#languages)

RustE 是以 Rust 撰寫的執行環境，供能呼叫工具的 AI 代理程式使用，並以在本機執行為優先。你可以從終端機啟動代理程式，也可以透過 SDK 將它嵌入 Rust 應用程式，自行搭配工具與儲存方式。

## 可以用 RustE 做什麼？

- 在設定檔中選擇工作目錄、系統提示詞、模型服務位址和允許使用的工具。先在終端機檢查並確認實際套用的權限。核准後，同一份設定檔可以用於互動操作，也能在沒有終端機的環境中自動執行。
- 讓代理程式列出、讀取及搜尋專案檔案。需要寫入時再開放權限。工作區的日誌可以用來復原支援的變更。
- 新增本機 MCP 工具，將它們的檔案系統存取隔離起來。直接連網需要明確核准，連線的中繼資料會記在私人報告裡。啟動、查看設定和核准權限都能離線進行。

## 在 Linux 上快速上手

到 [GitHub Releases](https://github.com/KertarTheDev/RustE/releases) 下載 Linux x86-64 壓縮檔和 `SHA256SUMS`。v0.1.0 的執行檔需搭配 glibc 2.39 以上版本，以及支援 `openat2` 和 procfs 的核心。使用內建工具時，無須安裝 Bubblewrap 或 slirp4netns。

~~~sh
sha256sum --strict --ignore-missing --check SHA256SUMS &&
  tar -xzf ruste-v0.1.0-linux-x86_64.tar.gz &&
  ./ruste-v0.1.0-linux-x86_64/ruste init my-agent &&
  cd my-agent
~~~

在 `ruste.toml` 裡，將相容 OpenAI 的推論伺服器位址填入 `model.base_url`，並在 `model.model` 指定模型名稱。如果伺服器就在本機，可以使用 `http://127.0.0.1:8080/v1` 這類位址。若伺服器需要 API 金鑰，請設定環境變數 `RUSTE_API_KEY`。要給代理程式的指示請寫在 `SYSTEM.md`。

~~~sh
../ruste-v0.1.0-linux-x86_64/ruste doctor
../ruste-v0.1.0-linux-x86_64/ruste permissions
../ruste-v0.1.0-linux-x86_64/ruste run
~~~

出現提示時，先確認設定檔的權限，再核准並輸入第一個任務。無終端機執行、復原變更和 MCP 擴充功能的需求，都寫在[英文使用手冊](../user.md)裡。

## 整合到自己的應用程式

離線 SDK 包含程式庫、已鎖定版本的依賴套件，以及獨立的範例應用程式。解壓縮後，就能用 Rust 1.89 或更新版本執行以下回聲範例。範例不需要模型伺服器。

~~~sh
cargo run --locked --offline -p local-agent-core --example echo -- hello
~~~

[整合指南](../embedding.md) · [設定參考](../configuration.md) · [發行流程](../release.md)

## 專案與支援

RustE 採用 MIT 授權。源自 Pi 的元件保留了著作權聲明與原始碼出處。第三方依賴套件適用各自的授權條款。

[變更記錄](../../CHANGELOG.md) · [參與貢獻](../../CONTRIBUTING.md) · [行為準則](../../CODE_OF_CONDUCT.md) · [通報安全漏洞](../../SECURITY.md) · [授權條款](../../LICENSE) · [來源與致謝](../attribution.md)
