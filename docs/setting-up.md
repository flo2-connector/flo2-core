# Setting flo2-core up

Pick how you will run it. Each way is complete on its own.

| | Where the design is | How your agent reaches it |
|---|---|---|
| [1. On your own computer](#1-on-your-own-computer) | in the project's folder | MCP |
| [2. In VS Code where MCP is blocked](#2-in-vs-code-where-mcp-is-blocked) | in the project's folder | commands in the terminal |
| [3. As a server for a team](#3-as-a-server-for-a-team) | on one server | MCP, over HTTP |

A design kept on [flo2.io](https://flo2.io) needs none of this: there the program runs on the server.

## 1. On your own computer

For Claude Code, or any other agent that speaks MCP, on Linux or macOS, on x86-64 or ARM.

**Install** the program:

```sh
curl -fsSL https://raw.githubusercontent.com/flo2-connector/flo2-core/main/tools/install.sh | sh
```

It checks the download's sum and puts one program, `flo2-core`, in `~/.local/bin`. That folder has to be on your `PATH`.

**Connect** it. In Claude Code, for every project of yours:

```sh
claude mcp add --scope user flo2-core -- flo2-core
claude mcp list
```

The second line says whether it is connected. Without `--scope user` it is for the folder you are in alone. Any other agent
starts the same program, with no arguments, over standard input and output.

**Start.** Open a new session in your project's folder and say what you want: "start a design for ...", or, for something that
is there already, "bring this project under design control". The design is kept in `.flo2/graph` there, and is made at the
first thing written. Add `.flo2/` to `.gitignore`.

**Slash commands and reminders in Claude Code**, for everyone who works in a repository. At its top:

```sh
flo2-core --set-up claude-code --preview
flo2-core --set-up claude-code
```

The first line only says what would be done. The second writes, for you to commit:

- a slash command for each of flo2-core's skills, such as `/genesis`, `/where`, `/gaps` and `/req`;
- hooks, which tell the agent at the start of a session what the design is owed, and before it stops that the exported file is
  behind, if it is;
- `.mcp.json`, which connects flo2-core for everyone here. Claude Code asks each person once whether they agree.

If you have a `.claude/settings.json` or a `.mcp.json` already, it is left as it is, and the lines to add are printed. Run the
second line again after an update. To take it out: `flo2-core --take-out claude-code`.

**Share it** in a git repository, if others work on it: see [below](#sharing-a-design-in-a-git-repository).

**Update** by running the install line again and starting a new session. The program it replaces is kept beside it, as
`flo2-core.<version>`; to go back, copy that over `flo2-core`. Export your design first: an older program may not open what a
newer one wrote.

## 2. In VS Code where MCP is blocked

Some organisations block MCP servers in VS Code. The agent there can still run commands in the terminal, and flo2-core answers
the same calls that way.

**Install** the program with the line above, on each person's computer. VS Code's terminal has to find it:

```sh
flo2-core --version
```

**Set the repository up**, at its top. The first line only says what would be done:

```sh
flo2-core --set-up vscode-terminal --preview
flo2-core --set-up vscode-terminal
```

It writes these under `.github/`, for you to commit, so everyone who works there has them:

| File | What it does |
|---|---|
| `instructions/flo2-core.instructions.md` | tells the agent how to reach the design |
| `hooks/flo2-core.json` | starts each session with what the design owes, and holds the agent once when the design's exported file is behind |
| `skills/<name>/SKILL.md` | one short file for each skill and each command, such as `/where`, `/gaps` and `/req`; the text itself stays in the program |

It also adds `.flo2/` to `.gitignore`. A file that somebody edited, or that flo2-core did not write, is left alone and named.

**Say once that it may run**, or VS Code asks about every call. This goes in your own settings, which flo2-core never touches:

```json
"chat.tools.terminal.autoApprove": { "/^flo2-core(\\s|$)/": true }
```

To be asked about each change still, use `"/^flo2-core --read-only /"` instead, and tell the agent to put `--read-only` on
every call that only reads.

**Start** a new chat and type `/where`, or `/genesis` for a new project.

**Update** by running the install line again, then `flo2-core --set-up vscode-terminal` in each repository, and commit what
changed. To take it out: `flo2-core --take-out vscode-terminal`.

**When it does not work:**

- *The agent does not know of the design:* the files have to be in the folder that is open in VS Code, at its top.
- *"command not found":* `~/.local/bin` is not on the `PATH` of VS Code's terminal. Start VS Code again after adding it.
- *The hooks do nothing:* an organisation can turn them off, and so can the setting `chat.useHooks`. All else works without
  them.

## 3. As a server for a team

One server holds the designs, and each person's agent reaches them over HTTP.

> **What this does not do yet.** flo2-core has no sign-in of its own, so by itself it does not know who is calling: everyone
> who reaches it can read and propose, and nobody can accept a requirement or a decision. Only a gateway that names the
> caller on each call the way [interface 12](interfaces/12-what-the-gateway-sends.md) says, as flo2.io's does, lifts that.
> Taking the name from an ordinary sign-in proxy is planned.

**Start it.** The image is for x86-64 and ARM, and is published with each release since the one after 0.4.0:

```sh
mkdir -p designs
docker run -d --name flo2-core --restart unless-stopped \
  --user "$(id -u):$(id -g)" \
  -p 127.0.0.1:8080:8080 -v "$PWD/designs:/data" \
  --log-opt max-size=10m --log-opt max-file=3 \
  ghcr.io/flo2-connector/flo2-core:latest
curl http://127.0.0.1:8080/readyz
```

For a server that has to stay as it is, name the image by the digest in the release's notes instead of `latest`. Keep the
designs on a disk of the machine's own, and run one container for them.

**Make a design.** Each has a folder of its own. The server finds it with no restart:

```sh
mkdir -p designs/bridge/.reflow2
docker exec -i flo2-core flo2-core --graph-path /data/bridge/.reflow2/graph < /dev/null
cat designs/bridge/.reflow2/graph.id.json
```

The last line shows the design's id, `graph_id`. Its address is `/g/<id>/`.

**Who can reach it.** It encrypts nothing and asks for no password, so it is bound to the server itself above. Keep it so, and let
people in through what you trust already: a reverse proxy with TLS and your sign-in, or an SSH tunnel. Behind another host name,
start it with `-e REFLOW2_ALLOW_HOST=<that name>`.

**Connect** each person's agent. In Claude Code:

```sh
claude mcp add --transport http bridge https://<your server>/g/<id>/
```

**Update.** Stop the container, copy the folder `designs`, fetch the new image, remove the container and start it as above. To go
back, start the old image on the copy.

## Sharing a design in a git repository

For ways 1 and 2. The store in `.flo2/` stays on each computer. What others see is an export, kept with the project:

```sh
flo2-core --call export_graph --args '{"path":"design.json","overwrite":true}'
```

Commit it with the work it describes. On another computer, `flo2-core --import design.json` loads it into an empty design.

So that git joins two people's changes record by record, add this line to `.gitattributes`:

```text
design.json merge=flo2-core
```

and run this once in each clone:

```sh
git config merge.flo2-core.driver 'flo2-core --merge-driver %O %A %B %P'
```

When you both changed the same thing, git stops and flo2-core prints what each of you wrote and the commands that settle it.
