# flo2-core

What it is and what it does, on [one page](docs/one-page.md).

## Set it up

There are three ways, each explained on [one page](docs/setting-up.md):

1. [On your own computer](docs/setting-up.md#1-on-your-own-computer), for Claude Code or any agent that speaks MCP.
2. [In VS Code where MCP is blocked](docs/setting-up.md#2-in-vs-code-where-mcp-is-blocked): the agent runs flo2-core in the
   terminal.
3. [As a server for a team](docs/setting-up.md#3-as-a-server-for-a-team), from a container.

The first, in short, on Linux or macOS:

```sh
curl -fsSL https://raw.githubusercontent.com/flo2-connector/flo2-core/main/tools/install.sh | sh
claude mcp add --scope user flo2-core -- flo2-core
```

Then start a new session in your project's folder and say what you want to make: "start a design for ...".

People who work on one design in a git repository [share an export of it](docs/setting-up.md#sharing-a-design-in-a-git-repository).

## License

Apache-2.0 — see [LICENSE](LICENSE). Copyright 2026 Anthony Sligar.
