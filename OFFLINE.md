# SolidCraft, offline edition

This fork builds a SolidCraft that works on this computer only. It contacts no server, looks up no
name, listens on no port and hands no file or link to another program. The refusals are compiled
in: no preference, environment variable, old profile or policy file turns them off.

## What is off

- Update checks, downloads and installs; usage statistics; problem reports; tickets.
- The AI assistant, its providers and stored API keys; agent control of the window
  (`--control`, `SOLIDCRAFT_CONTROL_PORT`); every form of `solidcraft-cli mcp`, `bench-assistant` and
  `--connect`.
- Plugin downloads from GitHub and the workshop. Plugins from a local file still install.
- EasyPrint uploads, sending to a slicer, opening a file or folder in another program, web links.
  A link shows its address in the status line instead.
- The local bridges that other programs connect to for 3D mice and OpenAxis.

The HTTP client, TLS, web browser and keychain crates are not in the build at all.

## What still works

Modelling, drawings, assemblies, local files, import and export, recovery, local plugins, and
`solidcraft-cli` for scripts, snapshots, checks and conversions.

A few local things are not network use but show up in a trace: a Unix socket (a named pipe on
Windows) through which a second launch hands its files to the open window, the display server and
desktop sockets, `fc-list` and `gsettings`, and a local `gpg` if you sign commits from the app.

## Limits

- The browser build is out of scope: a web page is loaded from a server.
- Checked on Linux. The Windows and macOS code has the same refusals but has not been run.
- A 3D mouse that is read directly still works; one that needs a bridge program does not.

## Build it without a network

`.cargo/config.toml` sets `[net] offline = true`, so Cargo never downloads by itself. Vendor the
crates once, on a computer that may go online:

```bash
CARGO_NET_OFFLINE=false cargo vendor --locked --versioned-dirs offline-vendor > .cargo/vendor.toml
```

Then build with the network off:

```bash
cargo --config .cargo/vendor.toml build --frozen --release -p solidcraft -p solidcraft-cli
```

`offline-vendor/` and `.cargo/vendor.toml` are not committed. The Rust version is the one in
`rust-toolchain.toml`; install it before going offline.

The GitHub workflows come from upstream unchanged. They download crates, so they need
`CARGO_NET_OFFLINE=false`, and some publish releases: keep Actions off in the fork unless you have
read them.

## Deploy it

The refusals are in the program. Add a second layer in the operating system:

- Deny both programs all network access, in and out: a firewall rule for each program on Windows
  and macOS; on Linux `unshare -rn`, a systemd unit with `PrivateNetwork=yes`, or the Flatpak built
  from this repository, which has no network permission.
- Keep designs off network drives and synced folders. The operating system reaches those for any
  program that opens a file there, and a sync client uploads what is saved there.
- Install new versions by hand from a build you checked. Nothing updates itself.
