# The GUI

`crates/gui` is the game in [Bevy][bevy], drawn with vector art by [bevy_vello][vello]. It plays
through the same `Session` as the terminal: it holds no game logic and no sentences about the
game. Every action is a `Command`, and every word comes from `gloam-middle`.

It is its own Cargo workspace (own `Cargo.lock`, excluded by the root `Cargo.toml`), so Bevy and
its system libraries stay out of the game's build, tests and checks. Build it in its own shell:

```
nix develop .#gui -c cargo run --manifest-path crates/gui/Cargo.toml
```

## How it is put together

- `app.rs`: the `Game` (a `Session`), what happened (for animations), the pointer's state, and
  saves. `run` does a command as a click would and scores and saves the run.
- `input.rs`: finds what is under the pointer and sends its command. A screen marks what can be
  acted on with `Click`, `Hover` and `Reach` (see `ui.rs`) and this knows nothing of any screen.
- `ui.rs`, `theme.rs`: text, panels, pictures, and the colors (`Tone` to a color).
- `screens/`: one module per screen. The router in `screens/mod.rs` matches every `Screen` with
  no catch-all, so a screen added to the game does not compile until it has a place.
- A screen is drawn again from the `Session` whenever the game changes. Nothing is kept between
  frames but the game.

To look at a screen without clicking there: `GLOAM_SEED=seed` starts a run, `GLOAM_NODE=n`
walks into room `n`, `GLOAM_SHOT=file.png` saves the window and quits, and `GLOAM_HOVER=n`
puts the pointer on card `n` first.

## Parity with the terminal

| Milestone | What                                                          | State        |
| --------- | ------------------------------------------------------------- | ------------ |
| M0        | Router, fonts, theme, widgets, pointer, saves                 | done         |
| M1        | Title, new run, settings                                      | done         |
| M2        | Map                                                           | done         |
| M3        | Full combat: incense, offers, discards, piles, log, tooltips  | done         |
| M4        | Ancient, rewards, rest, shop, events, quick play, deck picker | done         |
| M5        | Library, history, game over, victory, overlays, help, quit    | done         |
| M6        | Animation from `GameEvent`s                                   | partly       |
| M7        | Vector art for cards, enemies, ancients and relics            | placeholders |
| M8        | Android and iOS                                               | not started  |

[bevy]:  https://bevy.org
[vello]: https://github.com/linebender/bevy_vello
