# {name}

{desc}
<!-- {if:apps} -->

## Apps

Each app has its own folder, its own `justfile` and its own checks. The root
`justfile` loads each one as a module, and `just ci` runs every app's `ci`
after the repo-wide checks.

<!-- {slot:workspace.apps} -->
<!-- {endif:apps} -->

## Layout

<!-- {slot:claude.layout} -->

<!-- TODO: what this project is for, and where a typical change lands. Claude
     reads this file before every task, so keep it true. -->

## Rules

Standalone rules live in `.claude/rules/` and are imported here. Only files
reachable from `CLAUDE.md` get loaded, so a new rule needs a line below.

<!-- {if:flake} -->
@.claude/rules/nix.md
<!-- {endif:flake} -->
<!-- {if:just} -->

## Commands

`just` is the entry point, not the raw toolchain; `just --list` shows every
recipe.

- `just ci`: the gate. It runs every check CI runs, recipe by recipe, so a
  green `just ci` is a green CI. Run it before calling a change done.
<!-- {ifnot:apps} -->
<!-- {if:rust.common} -->
- `just check`, `just test`, `just lint`, `just fmt`: the fast loop.
<!-- {endif:rust.common} -->
<!-- {if:web.react} -->
- `just check`, `just test`, `just lint`, `just fmt`: the fast loop.
  `just dev` serves the site; it doesn't exit, so ask the user to run it.
<!-- {endif:web.react} -->
<!-- {if:rust.firmware} -->
- `just check`, `just test`, `just lint`, `just fmt`: the fast loop.
  `just flash` and `just monitor` follow the board's log and don't exit:
  ask the user to run them.
<!-- {endif:rust.firmware} -->
<!-- {if:web.tauri} -->
- `just tauri-dev` opens the app in a desktop window; it doesn't exit either.
<!-- {endif:web.tauri} -->
<!-- {endif:apps} -->
<!-- {if:apps} -->
- `just --list <app>` lists an app's recipes; run them as `<app>::check`,
  `<app>::test`, `<app>::lint`, `<app>::fmt` for the fast loop.
<!-- {endif:apps} -->
<!-- {endif:just} -->

## Constraints

<!-- {slot:claude.constraints} -->

## Verifying a change

<!-- {if:just} -->
`just ci` green is the bar. Say which recipes ran when reporting a change.
<!-- {if:rust.firmware} -->

The gate builds the firmware but can't run it. On the board, the user runs
`just flash` and reads the log it follows.
<!-- {endif:rust.firmware} -->
<!-- {endif:just} -->

<!-- TODO: what the gate cannot catch here (hardware, a UI, a remote service),
     and how it gets checked instead. -->
