# RustE

[English](../../README.md) · [其他语言](../../README.md#languages)

RustE 是一个用 Rust 编写的智能体运行时，面向需要调用工具的 AI 智能体，优先支持在本地运行。你可以在终端里直接运行智能体，也可以通过 SDK 将运行时嵌入 Rust 应用，自行接入工具和存储。

## 主要功能

- 在配置文件中指定工作目录、系统提示词、模型服务地址和允许使用的工具。首次运行时，在终端查看并确认实际生效的权限。批准后，既可以交互运行，也可以在没有终端的情况下执行自动化任务。
- 让智能体列出、读取和搜索项目文件。需要写入时再授予相应权限。工作区日志可用来撤销受支持的改动。
- 添加本地 MCP 工具，并隔离它们对文件系统的访问。直接联网需要明确授权，连接元数据会写入私有报告。启动、查看配置和授权都可以离线完成。

## 在 Linux 上快速开始

从 [GitHub 发布页](https://github.com/KertarTheDev/RustE/releases) 下载 Linux x86-64 压缩包和 `SHA256SUMS`。v0.1.0 的预编译程序需要 glibc 2.39 或更高版本，以及支持 `openat2` 和 procfs 的内核。内置工具无需安装 Bubblewrap 或 slirp4netns。

~~~sh
sha256sum --strict --ignore-missing --check SHA256SUMS &&
  tar -xzf ruste-v0.1.0-linux-x86_64.tar.gz &&
  ./ruste-v0.1.0-linux-x86_64/ruste init my-agent &&
  cd my-agent
~~~

打开 `ruste.toml`，用 `model.base_url` 填写兼容 OpenAI 接口的推理服务地址，用 `model.model` 填写模型名称。如果服务运行在本机，可以使用 `http://127.0.0.1:8080/v1` 之类的地址。如果服务要求 API 密钥，请设置环境变量 `RUSTE_API_KEY`。将给智能体的指令写入 `SYSTEM.md`。

~~~sh
../ruste-v0.1.0-linux-x86_64/ruste doctor
../ruste-v0.1.0-linux-x86_64/ruste permissions
../ruste-v0.1.0-linux-x86_64/ruste run
~~~

出现提示后，核对并批准配置，然后输入任务。有关无终端运行、撤销改动和 MCP 扩展的依赖要求，请参阅[英文用户指南](../user.md)。

## 嵌入自己的应用

离线 SDK 包含库、锁定版本的依赖和独立示例应用。解压后，使用 Rust 1.89 或更高版本运行下面的回显示例。这个示例无需模型服务。

~~~sh
cargo run --locked --offline -p local-agent-core --example echo -- hello
~~~

[集成指南](../embedding.md) · [配置参考](../configuration.md) · [发布流程](../release.md)

## 项目与支持

RustE 采用 MIT 许可证。源自 Pi 的组件保留了版权声明和来源引用。第三方依赖适用各自的许可证。

[更新记录](../../CHANGELOG.md) · [参与贡献](../../CONTRIBUTING.md) · [行为准则](../../CODE_OF_CONDUCT.md) · [报告安全漏洞](../../SECURITY.md) · [许可证](../../LICENSE) · [来源与致谢](../attribution.md)
