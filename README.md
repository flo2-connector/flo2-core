# flo2-core

What it is and what it does, on [one page](docs/one-page.md).

## Install

On Linux or macOS, on x86-64 or ARM:

```sh
curl -fsSL https://raw.githubusercontent.com/flo2-connector/flo2-core/main/tools/install.sh | sh
```

It fetches the latest [release](https://github.com/flo2-connector/flo2-core/releases), checks its sum and puts the one
program, `flo2-core`, in `~/.local/bin`. That folder has to be on your `PATH`. To update, run the same line again and start a
new session. What else it can do, a chosen version or another folder, is at the top of [the script](tools/install.sh).

## Connect it to your agent

In Claude Code, in the folder of your project:

```sh
claude mcp add flo2-core -- flo2-core
claude mcp list
```

The second line says whether it is connected. Any other agent that speaks MCP starts the same program, `flo2-core`, with no
arguments, over standard input and output.

Then start a new session there and say what you want to make: "start a design for ...". The design is kept in `.flo2/graph` in
the folder the agent works in, and is made at the first thing written.

A design kept on [flo2.io](https://flo2.io) needs none of this: there the program runs on the server.

## License

Apache-2.0 — see [LICENSE](LICENSE). Copyright 2026 Anthony Sligar.
