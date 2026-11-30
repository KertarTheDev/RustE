# RustE

[English](../../README.md) · [Outros idiomas](../../README.md#languages)

RustE é um runtime escrito em Rust para agentes de IA que usam ferramentas. Ele foi pensado para rodar localmente. Você pode iniciar um agente pela linha de comando ou incorporar o runtime ao seu aplicativo em Rust com o SDK e escolher suas próprias ferramentas e como guardar os dados.

## O que dá para fazer

- Defina em um perfil a pasta de trabalho, as instruções do sistema, o endereço do modelo e as ferramentas permitidas. Confira e aprove as permissões no terminal. Depois, use o mesmo perfil de forma interativa ou em uma automação sem terminal.
- Permita que o agente liste, leia e pesquise os arquivos do projeto. Ao habilitar a escrita, você pode desfazer as alterações compatíveis usando o registro da área de trabalho.
- Adicione ferramentas MCP locais com acesso isolado ao sistema de arquivos. Conexões diretas de rede exigem aprovação explícita. Os metadados dessas conexões ficam em um relatório privado. A inicialização, a consulta e a aprovação do perfil funcionam offline.

## Comece no Linux

Baixe o pacote para Linux x86-64 e o arquivo `SHA256SUMS` nas [versões do GitHub](https://github.com/KertarTheDev/RustE/releases). O executável da v0.1.0 requer glibc 2.39 ou mais recente e um kernel com `openat2` e procfs. As ferramentas integradas funcionam sem Bubblewrap ou slirp4netns.

~~~sh
sha256sum --strict --ignore-missing --check SHA256SUMS &&
  tar -xzf ruste-v0.1.0-linux-x86_64.tar.gz &&
  ./ruste-v0.1.0-linux-x86_64/ruste init my-agent &&
  cd my-agent
~~~

No `ruste.toml`, informe o endereço do servidor de inferência compatível com OpenAI no campo `model.base_url` e o nome do modelo em `model.model`. Se o servidor estiver rodando na sua máquina, um exemplo de endereço é `http://127.0.0.1:8080/v1`. Se ele exigir uma chave de API, defina a variável de ambiente `RUSTE_API_KEY`. Escreva as instruções do agente em `SYSTEM.md`.

~~~sh
../ruste-v0.1.0-linux-x86_64/ruste doctor
../ruste-v0.1.0-linux-x86_64/ruste permissions
../ruste-v0.1.0-linux-x86_64/ruste run
~~~

Quando o RustE pedir, revise e aprove o perfil. Depois é só digitar uma tarefa. O [guia do usuário em inglês](../user.md) explica como rodar sem terminal, desfazer mudanças e configurar as extensões MCP.

## Use o runtime no seu aplicativo

O SDK offline traz as bibliotecas, as versões fixadas das dependências e um aplicativo de exemplo independente. Extraia o SDK e rode o exemplo de eco com Rust 1.89 ou posterior. Ele funciona sem um servidor de modelos.

~~~sh
cargo run --locked --offline -p local-agent-core --example echo -- hello
~~~

[Guia de integração](../embedding.md) · [Configuração](../configuration.md) · [Processo de lançamento](../release.md)

## Projeto e suporte

RustE usa a licença MIT. Os componentes derivados do Pi mantêm os avisos de direitos autorais e as referências ao código de origem. As dependências de terceiros seguem suas próprias licenças.

[Histórico de mudanças](../../CHANGELOG.md) · [Como contribuir](../../CONTRIBUTING.md) · [Código de conduta](../../CODE_OF_CONDUCT.md) · [Reportar um problema de segurança](../../SECURITY.md) · [Licença](../../LICENSE) · [Créditos](../attribution.md)
