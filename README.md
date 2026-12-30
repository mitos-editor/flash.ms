# Flash for Mitos

Jump to a visible match by typing a few characters and choosing a label.
Flash extends the selection, just like Mitos’s built-in character motions.

## Try it

Flash requires a build of Mitos with [interactive plugin motions](https://github.com/mitos-editor/mitos/pull/1371).
Use the editor revision pinned in [Cargo.toml](./Cargo.toml). The motion API is experimental,
so other builds can have different bindings even if `ms --health --summary` shows API 0.5.0.

Download the `plugin` artifact from a successful [CI run](https://github.com/mitos-editor/flash.ms/actions/workflows/ci.yml) for this revision.
Unzip it, then run this command in the directory containing `flash.tar.gz`.

```sh
ms --install-plugin flash.tar.gz
```

If Mitos is open, run `:plugin-reload flash`.

## Use it

Run `:flash.forward` and type a character that appears ahead of the cursor.
Type a displayed label to jump there, or keep typing to narrow the matches.
Backspace removes the last character. Escape cancels the motion.

To use Flash with the usual character motion keys, add these bindings to
`config.toml` and run `:config-reload`.

```toml
[keys.normal]
f = ":flash.forward"
F = ":flash.backward"
t = ":flash.forward-till"
T = ":flash.backward-till"
```

Use `f` or `F` to include the match and `t` or `T` to stop just short of it.
Repeat the bindings under `[keys.select]` for select mode. With multiple
selections, Flash uses Mitos’s built-in character motions.

## Develop

Install [rustup](https://rustup.rs/) and run `cargo test --locked` from the
checkout. After reviewing the source, trust the checkout with
`:workspace-trust` and run `:plugin-dev . flash` from its root in Mitos.
Run it again to try edits in the current session.
