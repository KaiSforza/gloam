# Gloam enemy art — biome and eye pass

All 50 enemies, grouped by act. **Current** comes from the source. **Proposed** is the latest drawing. Each frame is 28 columns inside, with source-relative horizontal spacing preserved and the portraits set on the same ground line. Frames are only guides.

## Eye palette

I’d give each act its own surroundings for the eye rather than the same pupil on every creature. Keep eyes round on curious or watchful creatures, sharpen the brow for aggression, and vary the number of eyes with the silhouette.

```text
Wet and watchful     ╱◉╲   ╱◉╲     Raised eye sockets; use on frogs and crawlers.
Angry, same glyph    ◉╲  ╱◉        The inner brows point down toward the nose; the eyes still glow and blink.
Buried in shadow     ▓◉▓  ▓◉▓      Tight sockets and horizontal recesses for the Barrow.
Cracked visor        ◉──────◉      Two hot points on a narrow slit for forge enemies.
Single storm eye     ╭╯ ◉ ╰╮       Leave a pocket of negative space around the eye.
Optional glyphs      •   ◇   ◆     Pinprick, hollow facet, filled facet. These need eye-renderer support.
```

**Rendering note:** The game currently colors and blinks only `◉` as an eye. The before/after portraits stick to that glyph where an eye needs to glow. `•`, `◇`, and `◆` are optional shape studies, not drop-in replacements; trying them as eyes would be a separate renderer change.

The accepted Bog Wisp, Coffin Mimic, Slag Beetle, and Bone Piper drawings are carried forward. Thorns are drawn as static defensive texture only on enemies that actually use Thorns. No game files were edited.

## Act I — The Mire

**Wet and soft-edged.** Use olive/peat for the body, algae green for eyes, and amber only for lure lights. Wet edges curl down and bodies sit low. Ground and background art are reserved for a later pass. The moth and midge read through droplets and wing blur rather than the swept, dry wings of the Ashfall.

### Mire Leech

Low, wet segmented body with a curled sucker.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│          ╭────────╮        │    │                            │
│         ╱ ◉▒▒▒▒▒◉▒▒╲╌╌     │    │                            │
│        │▒▒▒▒╰───╯▒▒▒│      │    │         ╭──╮╭────╮         │
│         ╲╱╲╱╲╱╲╱╲╱╲╱       │    │        ╱◉▒◉╰╯▒╭─╮░╲╌·      │
│          ╰╯╰╯╰╯╰╯          │    │       │▒╭───╮▒│░╰╮░│       │
│                            │    │       ╰─╯   ╰─╯  ╰─╯       │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Bog Wisp

Carry forward the centered eyes and drifting tail.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│              ╭╮            │    │             ╭─╮            │
│             ╱││╲           │    │            ╭╯ ╰╮           │
│            │▒◉◉▒│          │    │           ░│◉ ◉│░          │
│             ╲╰╯╱           │    │            ╰╮ ╭╯           │
│             ╱╱╲╲           │    │             ╰╮░            │
│            ╰╯  ╰╯          │    │              ╰╮ ·          │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Rot Hound

An inward brow makes the wet muzzle snarl; bent legs keep the stance low.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│         ╱╲    ╱╲           │    │          ╱╲    ╱╲          │
│        ╱▒▒╲──╱▒▒╲          │    │        ╱▒▒╲────╱▒▒╲        │
│       │▒◉▒▒▒▒◉▒▒▒╰───╮     │    │      │▒▒◉▒▒▒▒▒▒▒▒◉▒▒│      │
│       │▒▒▒▒▒▼▒▒▒▒▒▒│ │     │    │      │▒▒▒╰─▼──▼─╯▒▒▒│      │
│       ╰╮╭╮╭╮╭╮╭╮╭──╯       │    │      ╰╮▓╭╮▒╭──╮▒╭╮▓╭╯      │
│        ╰╯╰╯╰╯╰╯╰╯          │    │       ╰─╯╰──╯╰──╯╰─╯       │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Lantern Toad

Broad swamp silhouette with wide, raised eyes and a lure.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│             ╭─╮            │    │             ╭─╮            │
│          ╭──╯░╰───╮        │    │          ╭──╯✦╰──╮         │
│         ╱▒◉▒▒▒▒▒▒◉▒╲       │    │         ╱◉╲░░░░░╱◉╲        │
│        │▒▒╰──────╯▒▒│      │    │        │▒▒▒╰───╯▒▒▒│       │
│        ╰╮▐▌      ▐▌╭╯      │    │        ╰╮▐▌▒▒▒▒▒▐▌╭╯       │
│         ╰┘╰──────╯└╯       │    │         ╰┘╰─────╯└╯        │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Cinder Moth

Wet wing edges and hanging drops keep it distinct from the dry Ashfall fliers.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│         ╲╲╲      ╱╱╱       │    │        ╲╲╲  · ·  ╱╱╱       │
│          ╲╲╲╭──╮╱╱╱        │    │         ╲╲╭─────╮╱╱        │
│          ╱╱▒│◉◉│▒╲╲        │    │         ╱▒│◉   ◉│▒╲        │
│         ╱╱▒▒╰┬┬╯▒▒╲╲       │    │        ╱░▒╰┬───┬╯▒░╲       │
│              ││            │    │        ╵·  │   │  ·╵       │
│              ╵╵            │    │            ╵   ╵           │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Hollow Pilgrim

A reed staff forks above a traveling hood and a low, trailing hem.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │                            │
│             ╭────╮         │    │          ╭────╮   ╲╷╱      │
│            ╱ ◉  ◉ ╲        │    │         ╱ ◉  ◉ ╲   │       │
│           │  ╰──╯  │       │    │        │  ╰──╯  │  │       │
│           │ ▒▒▒▒▒▒ │       │    │        │ ▒▒▒▒▒▒ ├──┤       │
│           │ ▒▒▒▒▒▒ │       │    │        │ ▒░▒░▒░ │  │       │
│           ╰╲╱╲╱╲╱╲╱╯       │    │        ╰╲╱╲╱╲╱╲╱╯  ╵       │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Spore Cluster

Keep: clustered lobes echo the Sporelings that split off.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│            ◦   ◦           │    │            ◦   ◦           │
│          ╭──╮╭──╮ ◦        │    │          ╭──╮╭──╮ ◦        │
│         ╭╯◉ ╰╯ ◉╰─╮        │    │         ╭╯◉ ╰╯ ◉╰─╮        │
│         │  ░░░░░  │        │    │         │  ░░░░░  │        │
│         ╰╮  ░░░  ╭╯        │    │         ╰╮  ░░░  ╭╯        │
│          ╰───────╯         │    │          ╰───────╯         │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Sporeling

Keep: small matching silhouette.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │                            │
│                            │    │                            │
│              ╭──╮          │    │              ╭──╮          │
│             ╱◉  ◉╲         │    │             ╱◉  ◉╲         │
│             ╰╮░░╭╯         │    │             ╰╮░░╭╯         │
│              ╰╯╰╯          │    │              ╰╯╰╯          │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Gutter Rat

Keep the card scrap beside the rat’s paws.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│          ╭╮  ╭╮            │    │          ╭╮  ╭╮            │
│         ╭╯╰──╯╰╮           │    │         ╭╯╰──╯╰╮           │
│        ╭╯▒◉▒▒◉▒╰──╮        │    │        ╭╯▒◉▒▒◉▒╰──╮        │
│        ╰──╮▼▒▒▒▒╭╯╰━       │    │        ╰──╮▼▒▒▒▒╭╯╰━       │
│           ╰╮╭╮╭╮╱          │    │          ▭╰╮╭╮╭╮╱          │
│            ╰╯╰╯╰╯          │    │            ╰╯╰╯╰╯          │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Marsh Crawler

Low reedlike legs frame two raised eyes; green poison drips between its feet.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│            ╭────╮          │    │                            │
│        ╲╲╲╱▒◉▒▒◉▒╲╱╱╱      │    │     ╲╲╲  ╭───────╮  ╱╱╱    │
│         ╲╲│▒▒╰╯▒▒│╱╱       │    │      ╲╲╲╱◉▒▒▒▒▒▒▒◉╲╱╱╱     │
│        ╭──╯▒▒▒▒▒▒╰──╮      │    │     ╭──╯│▒▒▒▒▒▒▒▒▒│╰──╮    │
│        ╰╮╭╯ ╰╮╭╯ ╰╮╭╯      │    │     ╰╮  ╰╮   ◦   ╭╯  ╭╯    │
│         ╵╵   ╵╵   ╵╵       │    │      ╵   ╰╴     ╶╯   ╵     │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Candle Wraith

Put the candle above a fog body and leave one bright eye in the vapor.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │                            │
│               ╱╲           │    │              ╷             │
│              ╱╱╲╲          │    │             ╱█╲            │
│             ╭────╮         │    │            ╭───╮           │
│            ╱░◉░░◉░╲        │    │          ╭─╯░◉░╰─╮         │
│            │░╲╱╲╱░│        │    │         ╱░▒░╭─╮░▒░╲        │
│           ╱╲╱╲╱╲╱╲╱╲       │    │         ╰╌╮░╵ ╵░╭╌╯        │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Tallow Brute

Wax pours over a slumped brow instead of a stone helmet; the base pools outward.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │                            │
│         ╭──────────╮       │    │      ╭─────────────╮       │
│        ╱▒▒▒▒▒▒▒▒▒▒▒▒╲      │    │     ╱▒▒╲─╮▒▒▒▒▒╭─╱▒▒╲      │
│       │▒▒ ◉▒▒▒▒◉ ▒▒▒│      │    │     │▒▒▒◉╲▒▒▒▒▒╱◉▒▒▒│      │
│       │▒▒▒▒╲▄▄╱▒▒▒▒▒│      │    │     │▒╰─╮▒▒   ▒▒╭─╯▒│      │
│      ╭┤▒▒▒▒▒▒▒▒▒▒▒▒├╮      │    │    ╭┤░▒▒╰╮▒▒▒▒▒╭╯▒▒░├╮     │
│      ╰╯ ╰╯      ╰╯ ╰╯      │    │    ╰╯ ╰╯ ╰─────╯ ╰╯ ╰╯     │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Mire Midge

Wing blur, two tiny eyes and a proboscis, with no heavy armor.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │                            │
│                            │    │          ╲╌╲ ▄▄ ╱╌╱        │
│           ╲╲ ▄▄ ╱╱         │    │           ╲╲▐◉◉▌╱╱         │
│           ╲╲▐◉◉▌╱╱         │    │             ╰▒▒╯           │
│             ╰▒▒╯           │    │              ╰╴            │
│              ╵╵            │    │            ·    ·          │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Drowned Warden

Waterlogged iron: barnacles stay sharp, weeds hang off the arms, and the brow angles inward.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│       ╭────────────╮       │    │      ╭─────────────╮       │
│      ╱▓▓▓▓▓▓▓▓▓▓▓▓▓▓╲      │    │     ╱▓▓▓╲──╮ ╭──╱▓▓▓╲      │
│     │▓▓▓ ◉▓▓▓▓▓▓◉ ▓▓▓│     │    │    │▓▓▓◉▓▓▓╲│╱▓▓▓◉▓▓▓│     │
│     │▓▓▓▓▓▓╲╱╲╱▓▓▓▓▓▓│     │    │   ◂┤▓▓▒▒▓▓▓ ┼ ▓▓▓▒▒▓▓├▸    │
│     │▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓│     │    │   ◂┤▓▓▓▓▓▓▓╲┴╱▓▓▓▓▓▓▓├▸    │
│    ╭┤▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓├╮    │    │    ╰╮ ╲╷╱▓▓▓▓▓▓▓╲╷╱ ╭╯     │
│    ╰╯ ╵ ╵  ╵  ╵  ╵ ╵ ╰╯    │    │     ╰╴ ╵ ╰─────╯ ╵ ╶╯      │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Twin Bell

Keep: its clapper and pairing describe the encounter.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│               ╭╮           │    │               ╭╮           │
│              ╭╯╰╮          │    │              ╭╯╰╮          │
│             ╱    ╲         │    │             ╱    ╲         │
│            ╱ ◉  ◉ ╲        │    │            ╱ ◉  ◉ ╲        │
│           │  ▄▄▄▄  │       │    │           │  ▄▄▄▄  │       │
│          ╱▀▀▀▀▀▀▀▀▀▀╲      │    │          ╱▀▀▀▀▀▀▀▀▀▀╲      │
│          ╰────┬┬────╯      │    │          ╰────┬┬────╯      │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Hexed Stag

Use branching antlers and a wet mane; the eyes sit under a low brow rather than inside a skull.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│      ╲  ╱          ╲  ╱    │    │                            │
│       ╲╲╲╭────────╮╱╱╱     │    │      ╲╷  ╷╱    ╲╷  ╷╱      │
│        ╲╲╲╱ ◉  ◉ ╲╱╱╱      │    │       ╲╲╱╱╭────╮╲╲╱╱       │
│           │  ╲╱  │         │    │         ╲╱╱╲──╱╲╲╱         │
│          ╭╯▓▓▓▓▓▓╰╮        │    │           │◉  ◉│           │
│          │▓▓▓▓▓▓▓▓│        │    │           ╰╮◇ ╭╯           │
│          ╰╲╱╲╱╲╱╲╱╯        │    │          ░╱▒╲╱▒╲░          │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Mother Mire

A reed crown, three eyes in a soft bog mound, and hanging leech tendrils.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│        ╱╲   ╱╲╱╲   ╱╲      │    │        ╲╷╱  ╲╷╱  ╲╷╱       │
│       ╭──────────────╮     │    │         │ ╭──┴──╮ │        │
│      ╱ ▒▒▒▒▒▒▒▒▒▒▒▒▒▒ ╲    │    │       ╭─┴─╯░░▒▒░╰─┴─╮      │
│     │   ◉    ◉     ◉   │   │    │      ╱▒▒◉░░░◉░░░◉▒▒▒╲      │
│     │  ╲╱╲╱╲╱╲╱╲╱╲╱╲╱  │   │    │     │▒▒╭─╯░▒▒▒░╰─╮▒▒▒│     │
│     │ ░░░░░░░░░░░░░░░░ │   │    │     ╰╮░╵ ╭╮░▒░╭╮ ╵░╭╯      │
│      ╲╲ ░░░░░░░░░░░░ ╱╱    │    │      ╰╮ ╭╯╰───╯╰╮ ╭╯       │
│       ╰╯╰╯╰╯╰╯╰╯╰╯╰╯╰╯     │    │       ╰─╯       ╰─╯        │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### The Lampwright

A reedside lantern with a wide amber pane; the face is tucked under an iron brow.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│            ▲  ▲            │    │              ╭╮            │
│         ╭────────╮         │    │             ╭┴┴╮           │
│         │ ◉▒▒▒▒◉ │         │    │           ╭─┴──┴─╮         │
│         │▒▒╲╱╲╱▒▒│         │    │           │╲◉  ◉╱│         │
│         ╰╮▒▒▒▒▒▒╭╯         │    │          ╭┴──────┴╮        │
│        ╱▒▒▒▒▒▒▒▒▒▒╲        │    │         ╭┤▒╭────╮▒├╮       │
│        │▒▒▒▒▒▒▒▒▒▒│        │    │         ││▒│ ✦  │▒││       │
│        ╰╮▒▒▒▒▒▒▒▒╭╯        │    │         ╰┤▒╰────╯▒├╯       │
│         ╵╵╵╵  ╵╵╵╵         │    │          ╰╴      ╶╯        │
╰────────────────────────────╯    ╰────────────────────────────╯
```

## Act II — The Barrow

**Dry, vertical, and carved.** Pale bone and slate against deep violet cloth. Use grave ledges and lintels (`╔═`, `┬`, `┴`), cloth strips, and shallow sockets. A single recessed eye suits a hood or casket; a thin horizontal slit suits a knight. Keep the vertical folds distinct from the Mire’s soft silhouettes and the Ashfall’s sparks.

### Grave Digger

A slab-shaped spade, one eye in hood shadow, and a cut grave marker.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│          ╭────╮     ╱      │    │         ╭───╮     ▄▄       │
│         ╱ ◉  ◉ ╲   ╱       │    │        ╱▓▓◉▓▓╲   ▐██▌      │
│        │   ╰╯   │ ╱        │    │       │▒▒▒▒▒▒▒│    │       │
│        ╰╮▒▒▒▒▒▒╭╯╱         │    │     ╷ ╰╮▒▒▒▒▒╭╯    │       │
│       ━━┥▒▒▒▒▒▒┝╱          │    │    ╭┴╮━┥▒▓▓▒▒┝━━━━─╯       │
│         ╵╵    ╵╵           │    │    ╰─╯ ╰╵───╵╯             │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Shroud Widow

Silk hangs from a squared stone lintel; the eyes sit in a recessed dark band.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │         ──┬─┬──┬──         │
│           ╭╮  ╭╮           │    │           │ ╭──╮           │
│          ╱◉▒▒▒▒◉╲          │    │          ╱│╱◉▓◉╲╲          │
│         ╱╱▒▒▒▒▒▒╲╲         │    │         ╱╱╰╮╰──╯╭╯╲        │
│         ╲╲ ╰──╯ ╱╱         │    │          ╵╵╰╮╭╯╰╮╭╯        │
│          ╵╵    ╵╵          │    │             ╵╵  ╵╵         │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Cairn Crawler

Layered cairn stones, outward Thorns, and deep recessed eyes.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │             ▲▲             │
│             ▲▲             │    │          ╭──┴┴──╮          │
│            ╱▒▒╲            │    │         ╭┴─┬──┬─┴╮         │
│           ╱▒▒▒▒╲           │    │        ╭┴▓▓◉▓▓◉▓▓┴╮        │
│          │ ◉▒▒◉ │          │    │      ◂─┤═══╧══╧═══├─▸      │
│         ╭┴──────┴╮         │    │        ╰┬─┬────┬─┬╯        │
│         ╰╯╰╯╰╯╰╯╰╯         │    │         ╵ ╵    ╵ ╵         │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Wake Mourner

Vertical veil folds and long tears convey grief, not anger.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│           ╭────╮           │    │           ╭─────╮          │
│          ╱▒▒▒▒▒▒╲          │    │          ╱▓▓▓▓▓▓▓╲         │
│          │ ◉  ◉ │          │    │         │▓▓◉   ◉▓▓│        │
│          │ ◦  ◦ │          │    │         │▓▓╵ ◯ ╵▓▓│        │
│         ╱▒▒▒▒▒▒▒▒╲         │    │        ╱▓│▓│▒│▒│▓│▓╲       │
│         ╰╲╱╲╱╲╱╲╱╯         │    │        ╰╵╵ ╵ ╵ ╵ ╵╵╯       │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Ossuary Knight

Pinpricks deep in a helmet slit, pale ribs, and a grave-marker shield.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│            ╭────╮          │    │            ╔────╗          │
│           ╱▒◉▒▒◉▒╲         │    │           ╱▓▓▓▓▓▓╲         │
│           │▒╲╱╲╱▒│         │    │           │▓◉──◉▓│         │
│         ╭─┴──────┴─╮       │    │         ╭─┴──┬───┴─╮       │
│         │▓▓▓▓▓▓▓▓▓▓│       │    │         │╭──╮╞══╡▒▒│       │
│         ╰╮▓▓▓▓▓▓▓▓╭╯       │    │         ││╋ │╞══╡▒▒│       │
│          ╵╵╵    ╵╵╵        │    │         ╰┴──┴┴──┴──╯       │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Pallbearer

A square burden beam and a sunken eye under a narrow hood.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│           ╭────╮           │    │          ╭─────╮           │
│          ╱ ◉  ◉ ╲          │    │         ╱▓▓▓▓▓▓▓╲          │
│          │  ╰╯  │          │    │        │▓▓▓ ◉ ▓▓▓│         │
│         ╭┴──────┴╮         │    │    ════╪═════════╪════     │
│         │▓▓▓▓▓▓▓▓│         │    │        │▒│▒▒▒▒▒│▒│         │
│         │▓▓▓▓▓▓▓▓│         │    │        │▒│▒▒▒▒▒│▒│         │
│         ╰╵╵╵  ╵╵╵╯         │    │        ╰─╵─────╵─╯         │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### The Sexton

The bell and rope break the robe silhouette; pinched eyes sit in a high shadow.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│           ╭────╮           │    │         ╭─────╮     ╭─╮    │
│          ╱▒▒▒▒▒▒╲          │    │        ╱▓▓▓▓▓▓▓╲    │◯│    │
│         │ ◉▒▒▒▒◉ │         │    │       │▓▓◉───◉▓▓│   ╰┬╯    │
│         │▒╲╱╲╱╲╱▒│         │    │       │▓▓▓▒▒▒▓▓▓│    │     │
│      ╭──┴────────┴──╮      │    │    ╭──┴──┬───┬──┴────╯     │
│     ╱▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒╲     │    │   ╱▒▒│▒▒▒│▒▒▒│▒▒▒│▒▒╲      │
│     │▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒│     │    │   │▒▒│▒▒▒│▒▒▒│▒▒▒│▒▒│      │
│      ╰╲╱╲╱╲╱╲╱╲╱╲╱╲╱╯      │    │   ╰──╵───╵───╵───╵──╯      │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Barrow Crow

Long chisel beak and a single pale eye, perched on grave stone.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │         ╲╲╲╭──╮            │
│         ╲╲  ╱╲  ╱╱         │    │          ╲▒│▓◉╰━━╸         │
│          ╲╭────╮╱          │    │           ╲╰╮▒╭╯           │
│           │◉▒▒◉│           │    │            ╰┬┬╯            │
│          ╰╮▒▒▒▒╭╯          │    │           ╔═╧╧═╗           │
│           ╵╵  ╵╵           │    │           ╚════╝           │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Gravel Ghoul

Jagged masonry seams under a low, hostile brow.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │          ╭──────╮          │
│           ╭────╮           │    │         ╱▓╲──╱▓▓▓╲         │
│          ╱ ◉  ◉ ╲          │    │         │▓◉▓▓▓◉▓▓│         │
│          │ ╲╱╲╱ │          │    │        ╭┴▒╲╱╲╱▒▒▒┴╮        │
│         ╭┴▒▒▒▒▒▒┴╮         │    │        │▒─┬──┬─▒▒▒▒│       │
│         │▒▒▒▒▒▒▒▒│         │    │        │▒▒╧──╧─▒▒▒▒│       │
│         ╰┬┬╯  ╰┬┬╯         │    │        ╰┬┬╯    ╰┬┬╯        │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Tomb Wight

An eye in a parted burial shroud; the draining hand reaches beyond the cloth.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│            ╭──╮            │    │           ╭───╮            │
│           ╱◉▒▒◉╲           │    │          ╱▓▓▓▓▓╲           │
│           │ ╲╱ │           │    │         │▓▓◉▓▓▓▓│          │
│          ╱▒▒▒▒▒▒╲          │    │         ╱▒▒╱╲▒▒▒╲━━╸       │
│         ╱▒▒▒▒▒▒▒▒╲         │    │        ╱▒▒╱▒▒╲▒▒▒╲         │
│           ╵ ╵╵ ╵           │    │        ╰─╵ ╵  ╵ ╵─╯        │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Coffin Mimic

Carry forward the aligned barbs and separate rows of teeth.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│         ╭────────╮         │    │          ╷ ╷  ╷ ╷          │
│         │▒▒▒▒▒▒▒▒│         │    │         ╭┴─┴──┴─┴╮         │
│         │ ◉    ◉ │         │    │         │ ◉    ◉ │         │
│         │▲▼▲▼▲▼▲▼│         │    │         │▼▼▼▼▼▼▼▼│         │
│         ╰────────╯         │    │         │▲▲▲▲▲▲▲▲│         │
│         ╵╵      ╵╵         │    │         ╰╵──────╵╯         │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Bone Piper

Approved mockup: pipe across the mouth and a note above it.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│            ╭──╮            │    │          ╭──╮    ♪         │
│           ╱◉▒▒◉╲           │    │         ╱◉▒▒◉╲             │
│           ╰╮◦◦╭╯           │    │         ╰╮◦◦╰┯━━╸          │
│          ╱▒▒▒▒▒▒╲          │    │        ╱▒▒▒▒▒▒╲            │
│          │▒▒▒▒▒▒│          │    │        │▒▒▒▒▒▒│            │
│           ╵╵  ╵╵           │    │         ╵╵  ╵╵             │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Winding Sheet

Overlapping strips of linen, with the eyes almost lost in a fold.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│            ╭──╮            │    │            ╭────╮          │
│           ╱▒▒▒▒╲           │    │           ╱╱▒▒▒╱▒╲         │
│           │◉  ◉│           │    │          │╱▓◉▓◉▓╱│         │
│           │ ╰╯ │           │    │          │▒╱▒▒▒╱▒│         │
│          ╱▒▒▒▒▒▒╲          │    │         ╱▒╱▒▒▒╱▒▒╲         │
│          ╰╲╱╲╱╲╱╯          │    │         ╰╵─╵─╵─╵─╯         │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Hollow Penitent

A kneeler in stacked folds; the eye is downcast near the hands.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│            ╭──╮            │    │            ╭───╮           │
│           ╱▒▒▒▒╲           │    │           ╱▓▓▓▓▓╲          │
│           │◉▒▒◉│           │    │           │▓▓▓▓▓│          │
│          ╱▒▒▒▒▒▒╲          │    │          ╭╯▒▓◉▓▓╰╮         │
│          │▒▒▒▒▒▒│          │    │         ╱▒▒╲──╱▒▒▒╲        │
│           ╵╵  ╵╵           │    │        ╰─╵─╵──╵─╵─╯        │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### The Reliquary

Put a single eye behind iron bars in a carved stone shrine.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │           ╭──┬──╮          │
│          ╭──────╮          │    │          ╱▒▒▒│▒▒▒╲         │
│         ╱▒▒▒▒▒▒▒▒╲         │    │        ╔═╧═══╧═══╧═╗       │
│         │ ◉▒▒▒▒◉ │         │    │        ║▒┌───────┐▒║       │
│         │▒▒╲╱╲╱▒▒│         │    │        ║▒││▓ ◉ ▓││▒║       │
│        ╭┴────────┴╮        │    │        ║▒└───────┘▒║       │
│        │▓▓▓▓▓▓▓▓▓▓│        │    │        ╚═╤═══════╤═╝       │
│        ╰┬┬╯    ╰┬┬╯        │    │          ╵       ╵         │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### The Cairn King

A crenellated crown, stacked stone courses, and a hostile inward-cut brow.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│         ▲  ▲  ▲  ▲         │    │         ▲  ▲  ▲  ▲         │
│        ╭──────────╮        │    │        ╔╧══╧══╧══╧╗        │
│       ╱▒▒▒▒▒▒▒▒▒▒▒▒╲       │    │       ╱▓▓▓╲──╮╭──╱▓▓╲      │
│       │ ◉▒▒▒▒▒▒▒▒◉ │       │    │       │▓▓▓◉▓▓╲╱▓▓◉▓▓│      │
│       │▒▒▒╲╱╲╱╲╱▒▒▒│       │    │      ╔╧═══╤══╤══╤═══╧╗     │
│      ╭┴────────────┴╮      │    │      ║▓▓▓▓│▒▒│▒▒│▓▓▓▓║     │
│     ╱▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓╲     │    │     ╔╧══╤═╧══╧══╧═╤══╧╗    │
│     │▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓│     │    │     ║▓▓▓│▒▒▒▒▒▒▒▒▒│▓▓▓║    │
│     ╰┬┬┬╯        ╰┬┬┬╯     │    │     ╚═══╧═══╛╘════╧═══╝    │
╰────────────────────────────╯    ╰────────────────────────────╯
```

## Act III — The Ashfall

**Brittle edges and heat.** Charcoal faces, lit red-orange cracks, airborne `·` and `˙`. Storm enemies are the cool exception: blue-gray silhouettes and pale lightning, hail or inward curls rather than fire. Sharper corners and a low eye line distinguish the heavy creatures from both swamp animals and Barrow robes.

### Soot Sprite

Two ember pinpricks in a smoke shape that breaks up downwind.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│             ▲▲             │    │            ·   ·           │
│            ╱▒▒╲            │    │           ╭╮░              │
│           ╱◉▒▒◉╲           │    │          ╱░◉▒◉╲ ·          │
│           ╲▒▒▒▒╱           │    │          ╲░░▒╱╌·           │
│            ╰╯╰╯            │    │            · ·             │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Hail Wisp

Hail hangs above two cool eyes in angular ice, with no molten cracks.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│         ◦  ◦  ◦  ◦         │    │          ◦   ◦   ◦         │
│          ╭──────╮          │    │          ╭───────╮         │
│         ╱ ◉░░░░◉ ╲         │    │         ╱░╲◉░░░◉╱░╲        │
│         │░░░░░░░░│         │    │         ╲░░╲░░░╱░░╱        │
│         ╰╲╱╲╱╲╱╲╱╯         │    │          ╰╲░╱░╲░╱╯         │
│          ╵ ╵  ╵ ╵          │    │            ╵   ╵           │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Cinder Hound

A chipped charcoal muzzle with embers in the seams and low, inward-slanting brows.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│         ▲   ▲▲   ▲         │    │          ▲   ·   ▲         │
│         ╱╲      ╱╲         │    │         ╱╲╲─────╱╱╲        │
│        ╱▒▒╲╭──╮╱▒▒╲        │    │        ╱▓▓▒◉▓▓▓◉▒▓▓╲       │
│        │▒▒▒│◉◉│▒▒▒│        │    │       │▓▓╱▓▓╲▼╱▓▓╲▓▓│      │
│        ╰╮▒▒╰┬┬╯▒▒╭╯        │    │       ╰╮▓╲──╯ ╰──╱▓╭╯      │
│         ╰┬┬╯╵╵╰┬┬╯         │    │        ╰┬╯ ·   · ╰┬╯       │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Ash Wretch

A burned outline, dark empty face, and a dry plume rising off to one side.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │              · ˙           │
│           ╭────╮           │    │           ╭────╮ ·         │
│          ╱ ◉  ◉ ╲          │    │          ╱▓◉▓▓◉▓╲░         │
│         │░░╲╱╲╱░░│         │    │         │▓▓╲▒▒╱▓▓│ ·       │
│        ╭┴░░░░░░░░┴╮        │    │        ╭┴▓▒╱▓▓╲▒▓┴╮        │
│        │░░░░░░░░░░│        │    │        │▒░▒░▒░▒░░▒│        │
│        ╰╲╱╲╱╲╱╲╱╲╱╯        │    │        ╰╌╴ ·  ╶╌╌╯         │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Thunderhead

A low storm shelf with charge channels and a forked bolt.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │        ╭────╮╭────╮        │
│        ╭────╮╭────╮        │    │      ╭─╯▒▒▒▒╰╯▒▒▒▒╰─╮      │
│      ╭─╯░░░░╰╯░░░░╰─╮      │    │     ╭╯▒▒╲─╮▒▒▒▒╭─╱▒▒╰╮     │
│     ╭╯░░░░░░░░░░░░░░╰╮     │    │     │░░░◉░╰────╯░◉░░░│     │
│     │░░░ ◉░░░░░░◉ ░░░│     │    │     ╰─╮▒▒▒▒▒▒▒▒▒▒▒▒╭─╯     │
│     ╰╮░░░░╲╱╲╱╲╱░░░░╭╯     │    │       ╵    ╲╲     ╵        │
│         ▼  ▼  ▼  ▼         │    │             ╱╱  ╵          │
│         ╵  ╵  ╵  ╵         │    │             ╵              │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Cinder Colossus

Bristling clinker shoulders, with orange cracks across an otherwise near-black mass.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │        ▲  ·▲▲▲▲·  ▲        │
│          ▲  ▲▲  ▲          │    │       ╭────────────╮       │
│        ╭──────────╮        │    │      ╱▓▓╲──╮▒▒╭──╱▓▓╲      │
│        │ ◉▒▒▒▒▒▒◉ │        │    │      │▓▓◉▓▓╲▒▒╱▓▓◉▓▓│      │
│       │▒▒▒╲╱╲╱╲╱▒▒▒│       │    │     ◂┤▓▓▓╲▒▒▒▒▒▒╱▓▓▓├▸     │
│      ╭┴────────────┴╮      │    │    ◂─┤▓▓╱▒▓▓▓▓▓▓▒╲▓▓├─▸    │
│      │▓▓▓▓▓▓▓▓▓▓▓▓▓▓│      │    │      │▓▓╲▒▒▓▓▓▓▒▒╱▓▓│      │
│      ╰┬┬┬╯      ╰┬┬┬╯      │    │      ╰┬┬┬╯      ╰┬┬┬╯      │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### The Ashen Tempest

Use one eye at the calm center, with two wind bands and falling hail rather than a face-shaped box.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│      ◦    ◦    ◦    ◦      │    │     ◦      ◦ ◦      ◦      │
│   ╭────────────────────╮   │    │    ╭───────╮ ╭───────╮     │
│   ╱░░░░░░░░░░░░░░░░░░░░╲   │    │  ╭─╯▒▒▒▒▒╭─╯ ╰─╮▒▒▒▒▒╰─╮   │
│   │░░░ ◉░░░░░░░░░░◉ ░░░│   │    │ ╭╯░░───╴╭╯  ◉  ╰╮╶───░░╰╮  │
│   │░░░░░░╲╱╲╱╲╱╲╱░░░░░░│   │    │ ╰╮▒▒▒▒▒▒╰╮     ╭╯▒▒▒▒▒▒╭╯  │
│   ╲▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒╱   │    │  ╰╌╴╲░░░░╰─────╯░░░░╱╶╌╯   │
│    ╲╲ ▼▼  ▼▼  ▼▼  ▼▼ ╱╱    │    │      ◦   ▼     ▼   ◦       │
│      ╵    ╵    ╵    ╵      │    │       ╵           ╵        │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Ember Imp

One low brow with pinprick lights; shed ember flecks at the base.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │          ▲       ▲         │
│            ▲  ▲            │    │         ╱▓╲─────╱▓╲        │
│           ╱▒▒▒▒╲           │    │         │▓◉▓▓▓▓▓◉▓│        │
│           │◉▒▒◉│           │    │         ╰╮▓▒▒▒▒▒▓╭╯        │
│           ╰╮▒▒╭╯           │    │          ╵╵     ╵╵         │
│            ╵╵╵╵            │    │             · ·            │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Slag Beetle

Carry forward the symmetric shell, paired spikes, and center seam.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│          ╱╲    ╱╲          │    │          ╱╲    ╱╲          │
│          ╭┴────┴╮          │    │          ╭┴────┴╮          │
│         ╱▒▒▒▒▒▒▒▒╲         │    │        ◂╱▓▓╱██╲▓▓╲▸        │
│         │◉▒▒▒▒▒▒◉│         │    │       ◂┤ ◉▓▓││▓▓◉ ├▸       │
│        │▒▒▒▒▒▒▒▒▒▒│        │    │        │▓▓▓▓││▓▓▓▓│        │
│        ╰╯╰╯╰╯╰╯╰╯╰╯        │    │        ╰╯╰╯╰╯╰╯╰╯╰╯        │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Gale Harrier

Sheared wings, beak and air streaks distinguish it from the perch-bound Barrow Crow.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│         ╲╲╲    ╱╱╱         │    │                            │
│         ╲╲╲╭──╮╱╱╱         │    │        ╲╌╲╲    ╱╱╌╱        │
│          ╲╲│◉◉│╱╱          │    │         ╲▓▓╲╭──╮╱▓╱        │
│           ╲╰▒▒╯╱           │    │          ╲▓▓│◉◉│▓╱         │
│             ▒▒             │    │           ╲─╰▼▼╯╱  ·       │
│             ╵╵             │    │             ╲╱  ╌─╴        │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Soot Hag

A tilted brim under drifting soot, with a single inset eye and a crooked claw.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │             ╱╲  ·          │
│             ╱╲             │    │            ╱▓▓╲            │
│            ╱▒▒╲            │    │          ╭─╯▓▓╰──╮         │
│          ╭──────╮          │    │          │▓▓◉▓▓▓▓│         │
│          │◉▒▒▒▒◉│          │    │         ╱▓▒▓▓▒▓▒▓├╴        │
│          │▒╲╱╲╱▒│          │    │         ╰╌╴ ╲▒╱ ╶╯         │
│          ╰┬┬╯╰┬┬╯          │    │           ·   ·            │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Charred Zealot

A small hot gaze under the burned hood; the ember at the clasped hands marks the ritual.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │            ╭────╮          │
│            ╭──╮            │    │           ╱▓▓▓▓▓▓╲         │
│           ╱▒▒▒▒╲           │    │           │▓◉──◉▓│         │
│           │◉▒▒◉│           │    │          ╱▓▓▒╲╱▒▓▓╲        │
│          │▒▒▒▒▒▒│          │    │          │▓▓╱✦╲▓▓▓│        │
│          ╱▒▒▒▒▒▒╲          │    │          ╰╵─╵──╵─╵╯        │
│           ▼╵╵╵╵▼           │    │            ·   ˙           │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Static Wisp

Two pinpoints suspended in a small voltage shape, with discharge marks instead of horns.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │           ϟ     ϟ          │
│            ▼  ▼            │    │           ╭─────╮          │
│           ╭────╮           │    │         ╭─╯◉   ◉╰─╮        │
│           │◉▒▒◉│           │    │         ╰╮░▒▒▒▒▒░╭╯        │
│           ╰╮▒▒╭╯           │    │          ╰╌╴   ╶╌╯         │
│             ╵╵             │    │            ·   ·           │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Smoke Drake

Burnt, swept-back wings; the eye and broken smoke trail face in opposite directions.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│                            │    │       ╱╲        ╱╲         │
│        ╱╲        ╱╲        │    │      ╱▓▓╲╭────╮╱▓▓╲        │
│       ╱▒▒╲╭────╮╱▒▒╲       │    │      │▒▓▓│◉▓▓◉│▓▓▒│        │
│       │▒▒▒│◉▒▒◉│▒▒▒│       │    │      ╰╮▒▒╰┬┬┬┬╯▒▒╭╯        │
│       ╰╮▒▒╰┬┬┬┬╯▒▒╭╯       │    │       ╰┬┬╯╵╵╵╵╰┬┬╯         │
│        ╰┬┬╯╵╵╵╵╰┬┬╯        │    │        ╵╵      ╵╵╰╌·       │
│         ╵╵      ╵╵         │    │                     ·      │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### Obsidian Sentinel

Flat black glass under a sharp inward brow, with projecting shards for Thorns.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│          ╭──────╮          │    │          ╭────────╮        │
│         ╱▓◉▓▓▓▓◉▓╲         │    │         ╱▓╲──────╱▓╲       │
│         │▓▓╲╱╲╱▓▓│         │    │         │▓▓◉▓▓▓▓◉▓▓│       │
│        ╭┴────────┴╮        │    │        ◂┴───╲──╱───┴▸      │
│        │▓▓▓▓▓▓▓▓▓▓│        │    │       ◂┤▓▓▓▓╲▒▒╱▓▓▓▓├▸     │
│        │▓▓▓▓▓▓▓▓▓▓│        │    │        │▓▓▓▓▓╱╲▓▓▓▓▓│      │
│        ╰┬┬┬╯  ╰┬┬┬╯        │    │        ╰┬┬┬╯    ╰┬┬┬╯      │
╰────────────────────────────╯    ╰────────────────────────────╯
```

### The Slag Titan

Forge visor, heavy fist, and glowing seams; no defensive side spikes.

```text
Current                           Proposed
╭────────────────────────────╮    ╭────────────────────────────╮
│        ╱╲  ▲▲▲▲  ╱╲        │    │            ▄▄▄▄▄▄▄▄▄▄      │
│        ╭──────────╮        │    │           ╱▓▓▓▓▓▓▓▓▓▓╲     │
│       ╱▓▓▓▓▓▓▓▓▓▓▓▓╲       │    │          │▓▓◉──────◉▓▓│    │
│       │▓ ◉▒▒▒▒▒▒◉ ▓│       │    │          │▓▓▓╲▒▒▒▒╱▓▓▓│    │
│       │▓▓▓╲╱╲╱╲╱▓▓▓│       │    │        ╭─┴▓▓▓▓╲▒▒╱▓▓▓▓┴╮   │
│      ╭┴────────────┴╮      │    │       ╭┴───╮▓▒▓▓▒▓▓▓▓▓▓│   │
│      │▓▓▓▓▓▓▓▓▓▓▓▓▓▓│      │    │       │████│▓▓▒╲╱▒▓▓▓▓▓│   │
│      │▓▓▓▓▓▓▓▓▓▓▓▓▓▓│      │    │       ╰┬──┬╯▓▒▒▓▓▒▒▓▓▓▓│   │
│      ╰┬┬┬╯      ╰┬┬┬╯      │    │        ╰──╯ ╰╵───╵──╰┬┬╯   │
╰────────────────────────────╯    ╰────────────────────────────╯
```
