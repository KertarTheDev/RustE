# Use RustE

## Install on Linux x86-64

Put the GitHub binary archive and its SHA-256 list in an empty receiving
directory. Verify the archive before extracting it. The SDK archive is only
needed for development.

~~~sh
sha256sum --ignore-missing --check SHA256SUMS &&
  tar -xzf ruste-v0.1.0-linux-x86_64.tar.gz
~~~

Use the packaged executable, or put it on your PATH. The Linux GNU executable
uses the host dynamic linker. See `RELEASE.json` for its glibc floor. Use a
Linux kernel with `openat2` and procfs. Workspace writes use a filesystem
that supports no-overwrite rename. Built-in tools run without Bubblewrap
or slirp4netns.

## Start your first project

~~~sh
./ruste-v0.1.0-linux-x86_64/ruste init my-agent
cd my-agent
../ruste-v0.1.0-linux-x86_64/ruste doctor
../ruste-v0.1.0-linux-x86_64/ruste permissions
../ruste-v0.1.0-linux-x86_64/ruste run
~~~

Edit `ruste.toml` before the first run so `model.base_url` and `model.model`
point to your inference server. Use its OpenAI-compatible base URL, such as
`http://127.0.0.1:8080/v1`. When the server requires a key, set the configured
environment variable in the process's environment. Edit `SYSTEM.md` to change
the system prompt. The starter enables list, read and search in its project.

The first loop presents the effective manifest and a terminal challenge.
Review the project, tools, model destinations and any external grants. Type
the challenge to approve that configuration. Enter a message at the prompt.
Use `/exit` or end of input to leave. The next run with the same authority
reopens the same journal. Changes to effective configuration require approval
and give the new configuration its own journal. Previous journals are retained.

## Use an approved profile headlessly

Run `ruste approve` in a terminal if you want to approve before a scheduled
run. The scheduled process must use the same user, state directory and
configuration. Use `ruste run --prompt 'Summarize this project'` or pipe one
UTF-8 request into `ruste run --stdin`. The assistant answer goes to stdout.
Diagnostics and notice of a private network report go to stderr.

`ruste permissions` prints the effective manifest and approval status offline.
`ruste revoke` removes the saved approval for that profile. The next agent
launch will require a real terminal exchange again. Use `--config PATH`
before the command to select another profile.

## Review or undo changes

Workspace write tools only work when enabled. A create refuses occupied paths.
An edit requires the SHA-256 of the previous text. Workspace changes return a
`change_id`. Run `ruste undo CHANGE_ID` to restore its preimages. Undo refuses
when a path now holds a newer edit. For an interrupted transaction, use
`ruste recover`. A conflict preserves held data and stops the operation.
Keep `.ruste-work` with the project until you have verified recovery and no
longer need its undo history. RustE holds global writes outside this undo
journal.

## Diagnose an extension

Use `ruste doctor` with the intended configuration. It probes Bubblewrap
only when extensions are configured and probes the network helper only for
direct networking. Use a distro package that supplies Bubblewrap with
`--bind-fd` and `--ro-bind-fd` and permits rootless namespaces for the helper.
Direct networking also requires slirp4netns with `tapfd` support and access
to `/dev/net/tun`. Containers and managed hosts can restrict these facilities.
Use an approved host policy or remove the affected extension from the profile.

Run `ruste network` to inspect the latest private connection report offline.
Supply a report ID to inspect an earlier turn. Connection observations and
deterministic flags remain available if an audit model cannot respond.
