# Ancient draft: Old Quill, the Ferryman

DESIGN DRAFT ONLY. No Rust, no sprite files. Numbers are first guesses. Written against
the code as it is: [ancients] (`crates/core/src/ancient/`), [map] (`crates/core/src/map.rs`,
`run.rs`), [relics] and [art].

## Theme and voice

Old Quill poles a flat punt across the slow water between one shore and the next. He is
called Quill because he keeps every fare in a ledger and writes it with a goose feather
that has outlived three boats. He is not cruel and not kind. He is **practical**: he has
seen every kind of passenger, he says little, and he likes a fare paid on time.

His domain is *crossing*: exits and detours, tolls and coins, a lantern on the water, a
second look at what the river brought. He never sells a better road. The map is the
river's business and Quill leaves it alone: his boat can carry you to a landing the
path did not lead to, once each act, **for a fare** (it is a bargain, never a gift), and
that is all. Everything else he offers is coin, fares and little courtesies.

Place: Quill's act follows [the biome doc][biomes]: act 3, **The Tidewrack** (with Vesper),
decided by the owner. The draft's own "Slow Reach" is the name of the stretch of flats he
poles. Because he only appears in act 3, the ticket's "once each act" gives exactly one use
in practice (see open question 3).

- **Voice:** dry, short sentences, river and ledger words (fare, toll, landing, slack
  water, "on the books"). Dry humour, never mean. ASCII only, like the others.
- **Place:** "The Slow Reach" (a drowned plain, ferry lamps on the water).
- **Short name:** "Quill". Full name: "Old Quill, the Ferryman".
- **Style line** for `docs/ancients.md`: "Crossings and coin: one detour an act, gold, rewards."

### Greetings

- **Haunter:** "A passenger who makes no ripple. Rare. Step in, shade; the Reach is wide."
- **Keeper:** "Keep that flame low, lamp-bearer, or I will be squinting. Step in; the Reach is
  wide."
- **Witch:** "Mind your hat and your mushroom, Witch. The last one who sat there sprouted.
  Step in."

### Prompts

The prompt must make clear that a gift is free and a bargain is not.

- **Haunter:** "Choose, friend. A gift is a courtesy. A bargain is a fare, and I write it
  down."
- **Keeper:** "Choose, lamp-bearer. A gift is free as the current; a bargain is a fare,
  paid in blood or coin."
- **Witch:** "Choose, Witch. A gift rides free. A bargain pays its fare, and I always check
  the tin."

## The headline relic: Quill's Ticket

> **Quill's Ticket** (**bargain**, 10% max HP). *Once each act, you may step to any room on
> the next floor, even one not linked to yours. Then the ticket is spent until the next act.
> Lose 10% max HP.* The game asks you to confirm, naming the room type.

The map is **never changed**: no node, edge or room kind is added, moved or revealed. The
ticket only widens, once each act, which of the existing nodes the player may enter.

It is a **bargain, not a gift** (owner's decision), and it is "feast or famine": at a path
split it can save a run (the shop you need, a rest before the boss, a way round an elite
wall); on a flat map it is a small shuffle that still cost max HP. That is why it has a real
price (see "Price" below) and why it is no longer in the free list.

### How the map is stored

`Map.nodes` is a flat list sorted by (floor, col). Each `Node` has `floor`, `col`, `kind`
and `next: Vec<NodeId>` (the nodes one floor up it links to). `Run.position` is
`Option<NodeId>`; `Run::available_nodes()` returns `map.start_nodes()` (floor 0) when the
position is `None`, else `map.node(p).next`. `enter_node_raw` rejects anything not in that
list with `RunError::NotAvailable`.

### Exactly which nodes are legal

With `p = Run.position`, the ticket targets are:

```text
detour_targets = map.floor_nodes(map.node(p).floor + 1)  minus  map.node(p).next
```

That is: **every existing node on the very next floor except the ones already linked.**
It cannot go back, cannot skip a floor, cannot make a node that does not exist (a floor
has up to 7 columns but only about 2 to 5 nodes, because six paths built it).

### Rules and edge cases

1. **The Ancient's own row.** The ancient is met before floor 0 (`position == None`),
   and every floor-0 node is already available, so there is nothing to detour to. The
   ticket cannot be used there and is not spent. Floor 0 to floor 1 is the first legal
   use. (Taking the ticket at Quill's screen starts that act's counter at "ready".)
2. **The boss row.** From floor 14 (the last, the rest site before the boss) every node
   links to the one boss node, so the target list is empty. The ticket can't be used
   and is not spent. From floor 13 it can reach any floor-14 rest site, and all of
   those link to the boss, so that detour is allowed but only repositions the player.
3. **Elite rows (floor 6 and up, index 5+).** A detour may land on an elite the player
   would have avoided, or step away from one. That is the player's choice, and fine.
4. **All-one-kind rows.** The all-rest floor and the all-treasure floor are legal
   targets. The kind is the same everywhere, so only the *column* changes, which changes
   which nodes come next. That is the point of the relic there.
5. **Generator guarantees are for generation only.** "Never two elites in a row", "a
   shop on the way from every start" and the spread of kinds describe the map, not the
   walk. A detour may put two rests or two elites back to back. Allowed, by design.
6. **After the jump** `position` is the new node and play continues over *its* `next`
   list as normal. `path_to`, `visited` and the map screen already work from `position`.
   `stats.rooms` still counts one room. The history log gets "Rest (detour)".
7. **Same guards as a normal step.** Nothing while a boon, room, pool or innate choice is
   pending, once dead, or after the boss.
8. **Once per act, not per run.** The ticket is usable once in each act, from that act's
   floor 0 onward, and is spent the moment a detour is taken. A **counter resets in
   `begin_act`**: an unspent ticket does not bank (use it or lose it). The counter lives in
   the shared relic-counter store (a `BTreeMap<RelicId, u32>` on `Run`, as in
   [the Beekeeper's plumbing][beekeeper]) and needs the **relic counter display**: the relic
   shows `1/1` (ready) or `0/1` (spent this act) under its icon, through the `counter` hook
   on `Relic`. The counter only counts uses, so a rejected or cancelled detour (rules 1, 2,
   7, or "No" at the confirm) never moves it.
9. **Quick Play.** The Quick map has one node per floor (`Map::quick`), so no floor ever
   has an unlinked node. The ticket must not be offered there (`offered_in_quick_play`
   false), and neither is anything that needs a shop or an act.
10. **No reveals.** The player sees the next floor's nodes exactly as the map already
    shows them. The ticket reveals nothing.

### Confirm before a non-path room (decided)

Choosing a node that is **not** linked to the player's position never goes straight through:
the session opens a confirm prompt that **names the room type** and the fare, for example:

```text
Use Quill's Ticket? Step to the Elite room on floor 8 instead of a linked room.
The ticket is spent until the next act. [Yes] [No]
```

The room names are the map's own (Fight, Elite, Rest, Shop, Event, Treasure; the boss is
never a legal target). "No" leaves everything as it was: no move, no counter change.
Stepping to a **linked** node never asks and never uses the ticket, so normal play is
unchanged. The prompt is a front-end state (like a pick); the core's `detour_raw(id)` is the
single committed call, so a save never holds a half-used ticket and the decision log gets one
`Detour(id)` entry.

## Gifts

All three are rarity **Ancient**. They are free. (The old third gift, Quill's Ticket, is now
a bargain; Struck Entry takes its slot. None of the three touches the map.)

### Struck Entry (new, replaces the Ticket's slot)

- **Rules text:** "Whenever you remove a card from your deck, gain 15 gold."
- **Cost:** free. **Rarity:** Ancient.
- **What counts:** a card taken out of the deck by a shop removal, an event removal, or an
  ancient's removal boon (Unburdening, Unpick, Quiet Penance). Not a transform, not a card
  that Brood Cell or another relic takes away, not a combat Exhaust. Eternal cards cannot
  be removed, so they never pay.
- **Fun:** Quill strikes a name from the ledger and pays you the fare. It makes thinning the
  deck a little profitable and gives the shop removal service a second reason to exist
  (next to Ferry Stub).
- **Balance:** a run removes maybe 3 to 5 cards: 45 to 75 gold. It is a modest gift, well
  below Toll Purse (about 400 a run); the gold is only ever a rebate on an action the
  player wanted anyway. Not offered in Quick Play (no gold).
- **Implementation:** a relic hook `fn on_card_removed(&self, run: &mut Run)` called from the
  deck-removal paths in `run.rs` (shop removal, `resolve_event` Remove pick, the ancient
  `RemoveCards`/`RemoveChosen` gains), after the card has left. New file
  `crates/core/src/relic/struck_entry.rs` (`run.gold += 15`, and `stats` updated like Oil
  Purse does). Tests: three removals give 45 gold; a transform gives none.

### Spare Oar

- **Rules text:** "Once each act, you may reroll a card reward: three new cards replace
  the ones on offer."
- **Cost:** free. **Rarity:** Ancient.
- **Fun:** a free second look. A button on the reward screen that is there when a reward
  disappoints.
- **Balance:** about three rerolls per run. Rerolls favour a focused deck. Weaker than
  Pedlar's Coin; a gift should be modest.
- **Implementation:** `rewards.rs` (`roll_cards`, `next_card_choice`), a
  `Run::reroll_cards_raw` that draws from a **different** rng key than the original roll
  (so reloading a save can't fish the same offer), a per-act counter reset in
  `begin_act`, a `reroll_cards` method in `run/record.rs`, and a button on the reward
  screen.

### Ferry Stub

- **Rules text:** "The first thing you buy in each shop costs 30% less."
- **Cost:** free. **Rarity:** Ancient.
- **Fun:** a small, constant reason to be at a shop. Pairs with the removal service.
- **Balance:** a map has 4 or more shops, so about 12 discounts per run. A 150 gold relic
  saves 45; a removal at 100 saves 30. Roughly 30 to 45 gold per shop. Comparable to a
  small Oil Purse.
- **Implementation:** `shop.rs` price code and `buy_card_raw`, `buy_relic_raw`,
  `buy_gray_raw`, `buy_incense_raw`, `buy_removal_raw` in `run.rs`. A `stub_used` flag
  on the shop state, cleared when a new shop is entered. Relic hook
  `fn first_buy_discount_percent(&self) -> i32`.

## Bargains

All seven are rarity **Ancient**, and offered only by Quill. Two of the seven are offered
per visit.

### Quill's Ticket (10% max HP)

- **Rules text:** "Once each act, you may step to any room on the next floor, even one not
  linked to yours. Lose 10% max HP." (the cost line is added by `Cost::description`; the
  game confirms each use, see above.)
- **Price:** 10% max HP (7 at 70 max HP), paid when the relic is taken, permanently. That is
  the same as Drag Net (10% for a steady +1 card) and above Fare Jar (6%); it is "feast or famine"
  because the HP is paid up front whether or not the map ever offers a good detour.
- **Fun:** a big "no, I want *that* one" each act. A shop you need, a rest you were cut off
  from, an escape from an elite wall, or a lunge at a rest before the boss.
- **Balance:** one use per act, no extra reward. It picks, it never adds. Its value is
  highest around a path split (floors 5 to 12). Quill appears only in act 3 (the Tidewrack),
  so a run gets **one** use for the 10%: tuned for that. If Quill ever moves to act 2 (two
  uses) raise the price to 14% max HP; if playtests show it never pays back, drop it to 8%.
  The shared relic counter shows when it is spent.
- **Implementation:** a new relic file `crates/core/src/relic/quills_ticket.rs`. The
  `Relic` trait needs a hook such as `fn detours(&self) -> u32 { 0 }` (like
  `extra_card_reward_every`). The per-act use count is a relic counter (the shared store,
  reset in `begin_act`; see rule 8), not a separate `Run` field. `Run::detour_targets()` and
  `Run::detour_raw(id)` in `run.rs` (it checks the counter, spends it and moves), wrapped in
  `run/record.rs` as `detour(id)`. `enter_node_raw` is **not** loosened: a normal step still
  refuses unlinked ids. The map screen in `crates/tui` marks unlinked next-floor nodes with a
  dashed ferry line when the ticket is ready, and the confirm prompt is a session state in
  `crates/middle`. Tests: `run.map` is bit-for-bit equal before and after a detour; a second
  detour in the same act is refused; the counter is ready again after `next_act_raw`; a
  linked step never asks and never spends it.

### Toll Purse (8% max HP)

- **Rules text:** "Whenever you enter a Shop, Rest or Event room, gain 20 gold. Lose 8%
  max HP." (the cost line is added by `Cost::description`.)
- **Fun:** the road itself pays you. Makes you look for rests, events and shops.
- **Balance:** about 7 such rooms per act, around 140 gold per act, 400 per run: close
  to Merchant's Lamp (25 per fight, same cost) but needs the map to cooperate.
- **Implementation:** a new hook `on_room_entered(&self, run, kind)` called in
  `Run::enter_node_raw` after the kind is known (`run.rs`). Gold is `run.gold += 20`
  with `stats` updated like Oil Purse does.

### Drag Net (10% max HP)

- **Rules text:** "Card rewards offer 4 cards instead of 3. Lose 10% max HP."
- **Fun:** a better pick from every fight. Strong for finding the engine card.
- **Balance:** a 4th card is about +30% to find a given card. It does not touch shop
  cards or ancient `CardChoice` boons (see open questions for the Wide Loom). The cost
  is a little under Beacon Lens' 12%.
- **Implementation:** `CARD_CHOICES` (`rewards.rs`) becomes `3 + bonus`, with a hook
  `fn card_choice_bonus(&self) -> usize { 0 }`, like `rare_card_boost`. The reward
  screen must draw 4 cards (check the layout width in `crates/tui`).

### Fare Jar (6% max HP)

- **Rules text:** "After each fight, gain 1 gold for every 10 you hold, up to 15. Lose
  6% max HP."
- **Fun:** saving up pays. A reason to skip a shop. Tension against Ferry Stub.
- **Balance:** at 150 gold, +15 a fight, about 100 per act if you hoard. It needs 150
  gold to cap; at 60 gold it is +6. Self-limiting. Cost is small on purpose.
- **Implementation:** `on_combat_won(&self, run)` in a new `fare_jar.rs`, like Oil Purse.
  Read gold *before* the fight's own gold reward is added.

### Drift Lantern (15% HP)

- **Rules text:** "On the first turn of each combat, a random card in your hand costs 0
  until the combat ends. Lose 15% HP."
- **Fun:** a free power spike every fight, and a lantern that picks a favourite
  every time. Great with a 3-cost card, bad luck with a Strike.
- **Balance:** a random free card is worth about 1 Energy once per fight and is more
  with a big card. Kept below Brazier Coal (+1 every turn) on purpose. Paid in HP, as
  Burning Wick is.
- **Implementation:** `on_turn_start` when `c.turn == 1` (the hand is only dealt after
  `on_combat_start`). Uses the same cost layer as Ash Ledger / Beacon Lantern, with a
  "for the combat" duration. Check that layer can last more than a turn.

### Crossing Fee (built-in drawback)

- **Rules text:** "After each fight, gain 15 gold. Everything in shops costs 25% more."
- **Cost:** the drawback is the whole price (like Overfull Satchel), so
  `Boon::intrinsic`, `Drawback::Ongoing`, `drawback_text` "Everything in shops costs
  25% more."
- **Fun:** a gold engine that makes spending expensive. It wants you to buy *fewer*,
  bigger things.
- **Balance:** +15 a fight is about +120 per act, but a shop is 25% dearer, so about a
  third comes back out. Net about +80 gold per act, with no HP paid. Weaker than
  Merchant's Lamp (+25) because it costs no max HP.
- **Implementation:** `shop.rs` price functions apply `+25%` via a relic hook
  `fn shop_markup_percent(&self) -> i32`; removal price too. Stacks additively with
  Haggler's Lamp's gray discount (check the order of rounding). `on_combat_won`.

### Salvage Hook (60 gold)

- **Rules text:** "Once in each shop, pay 40 gold to restock its cards and relics. Lose
  60 gold." (the 60 gold is the bargain's cost; the 40 is the fee for each restock.)
- **Fun:** a fisherman's second cast at the shop: a rare relic that was not there. A
  reason to carry gold. The upfront fee pays for it.
- **Balance:** a restock is 5 cards and 2 relics rolled again, bought items stay bought,
  and gray cards, incense and removal are untouched. Maybe 3 restocks per run, so about
  120 gold to chase one thing. Sellable-for-gold is not offered.
- **Implementation:** `shop.rs` shop generation, a `Run::restock_shop_raw` that rolls on
  a **different** rng key, a `restocked` flag on the shop, `record.rs` `restock_shop`,
  and a button in the shop screen. Banked idea from `relic-ideas.md` ("shop relics can
  be re-rolled once") is the same thing, so this carries it.

## Everything at a glance

| Relic          | Tier    | Rarity  | Cost       | Effect                                 |
| -------------- | ------- | ------- | ---------- | -------------------------------------- |
| Struck Entry   | Gift    | Ancient | free       | Remove a card from the deck: 15 gold   |
| Spare Oar      | Gift    | Ancient | free       | Once per act: reroll a card reward     |
| Ferry Stub     | Gift    | Ancient | free       | First buy in each shop: 30% off        |
| Quill's Ticket | Bargain | Ancient | 10% max HP | Once per act: step to an unlinked room |
| Toll Purse     | Bargain | Ancient | 8% max HP  | Enter Shop, Rest, Event: 20 gold       |
| Drag Net       | Bargain | Ancient | 10% max HP | Card rewards offer 4 cards             |
| Fare Jar       | Bargain | Ancient | 6% max HP  | After a fight: 1 gold per 10 held (15) |
| Drift Lantern  | Bargain | Ancient | 15% HP     | A random hand card costs 0 each combat |
| Crossing Fee   | Bargain | Ancient | built in   | After a fight: 15 gold; shops +25%     |
| Salvage Hook   | Bargain | Ancient | 60 gold    | Once per shop: restock for 40 gold     |

## Wiring the ancient

- `crates/core/src/ancient/ferryman.rs` with `Ferryman` implementing `AncientSpec`
  (`name` "Old Quill, the Ferryman", `greeting`, `prompt`, `gifts`, `bargains`).
- `Ancient::Ferryman` in the enum, `ALL`, `spec`, `short` ("Quill") and `place`
  (the biome name, "The Tidewrack", once [the biome doc][biomes] lands; until then
  "The Slow Reach"). `act()` becomes a lookup in the act pool table (act 3).
- Every relic file in `crates/core/src/relic/` (snake case names), `RelicId` variants,
  `RelicId::ALL`, `RelicId::def`. Rarity `Ancient`. None are in `OFFERABLE`.
- Tests: every ancient relic is offered by exactly one ancient, and an ancient can
  always fill one gift and two bargains. Salvage Hook (60 gold) and Drift Lantern (HP)
  can fail `available`, but there are enough others. Gifts: Struck Entry, Spare Oar,
  Ferry Stub (3); bargains: 7.
- Quick Play: none of them is offered (`offered_in_quick_play`), as with Oil Purse.
- Art: `crates/art/data/ancients/ferryman.toml` (idle and emblem), and the name in
  `crates/tui/src/art/ancients.rs`. Docs: the pool tables in `docs/ancients.md`,
  `docs/relics.md`.

## Open questions

1. **Which act?** **Decided** (biome doc): Quill is an act-3 Ancient, in the Tidewrack with
   Vesper, drawn by seed from act 3's four Ancients (no weights).
2. **Always offer the Ticket?** **Superseded.** It is now a bargain: offered when it is one
   of the 2 bargains drawn from 7 (about 2 visits in 7). Pin it, or leave the draw random?
3. **Once per run or once per act?** **Decided: once per act**, with a counter that resets
   each act and the relic counter display. Side note: with Quill only in act 3 this is one
   use per run in practice; the per-act rule only matters if he is moved or another source
   hands out the ticket. Is that acceptable?
4. **Confirm before spending it?** **Decided: yes**, a prompt naming the room type, for any
   non-path node. Never for a linked step.
5. **Drag Net:** should the 4th card also apply to Wide Loom's second reward and to
   ancient `CardChoice` boons? I assumed the fight reward only.
6. **Spare Oar:** once per act, or once per reward (and a cost in gold)?
7. **Gold rooms:** is it fine that Toll Purse pays for Event rooms, which the player may
   not want to enter? (Events can be bad.)
8. **Heal bargains.** Quill has none. Is that fine, since Ashweather owns healing?
9. **Price of the Ticket.** 10% max HP (it is "feast or famine"; it replaced a free gift).
   Right size for one use, or should it be 8% (like Toll Purse) or gold instead?
10. **Struck Entry** (the new gift): is 15 gold per removed card the right rebate, and should
    it also pay for the Almoner's and Seamstress's removals (yes, in this draft)?

## Draft art (rough)

Same vocabulary as the other ancients: box drawing, blocks and shades. These are
drafts for the idle picture (about 70 by 24) and the 10 by 5 map emblem. Not final.

### Colour roles

The palette letters follow the existing ancient files (lowercase for the idle picture,
capitals for the emblem).

| Role        | Used for                                         |
| ----------- | ------------------------------------------------ |
| `hood`      | the hood and cowl: `▄ ▀ █`                       |
| `hood_line` | the eye frames and thin hood lines: `╭ ─ ╮ ╰ ╯`  |
| `eye`       | the eyes: `◉`                                    |
| `robe`      | the cloak: `▓ ▒ ░`                               |
| `robe_line` | cloak folds: `│`                                 |
| `pole`      | the punt pole and lantern chain: `║ ▐ ▌ ╷ │`     |
| `hull`      | the boat: `▀ ▄ █`                                |
| `lantern`   | the lantern cage: `╭ ╮ ╰ ╯ ╔ ╗`                  |
| `glow`      | the lantern flame and the lamp reflection: `◉ ░` |
| `water`     | water glyphs: `≈ ~ ░ ▒`                          |
| `ledger`    | the book, the quill and the ticket: `▐▌ ╱ ┤`     |
| `F B G M`   | emblem: fold, body, glow, mote (capitals)        |

### Draft A: At the pole

```text
     ╷                          ▄▄▄▄▄▄▄▄▄▄▄▄                           ╷
     ║                      ▄▄███▀▀▀▀▀▀▀▀▀▀███▄▄                    ╭──┴──╮
     ║                    ▄██▀▀                ▀▀██▄                 │░░◉░░│
     ║                   ██▀    ▄▄▄▄▄    ▄▄▄▄▄    ▀██                │▒▓▓▓▒│
     ║                  ▐█▀     ▐◉◉◉▌    ▐◉◉◉▌     ▀█▌               ╰──┬──╯
     ║                  ▐█      ▀▀▀▀▀    ▀▀▀▀▀      █▌                  │
     ║                   ▀██▄          ╲▁▁╱        ▄██▀                  │
     ║                      ▀▀██▄▄▄▄▄▄▄▄▄▄▄▄▄██▀▀                       │
     ║                     ▄▄▄███▀▀▀▀▀▀▀▀▀▀▀███▄▄▄                      │
     ║                   ▄█▓▓▓▓▓│▓▓▓▓▓▓▓▓│▓▓▓▓▓▓▓▓▓█▄                    │
     ║                  █▓▓▓▓▓▓▓│▓▓▓▓▓▓▓▓▓│▓▓▓▓▓▓▓▓▓▓█   ╭───╮         │
     ╟╮               █▓▓▓▓▓▓▓▓▓│▓▓▓▓▓▓▓▓▓▓│▓▓▓▓▓▓▓▓▓▓▓█  │▐▌▐│        ╱
     ║╰──╮          ▄█▓▓▓▓▓▓▓▓▓▓│▓▓▓▓▓▓▓▓▓▓▓│▓▓▓▓▓▓▓▓▓▓▓█▄ ╰───╯       ╱
     ║   ╰──────╮  █▒▒▒▒▒▒▒▒▒▒▒│▒▒▒▒▒▒▒▒▒▒▒▒│▒▒▒▒▒▒▒▒▒▒▒▒▒█╱╱         ╱
     ║          ╰─█▒▒▒▒▒▒▒▒▒▒▒▒│▒▒▒▒▒▒▒▒▒▒▒▒▒│▒▒▒▒▒▒▒▒▒▒▒▒▒█        ╱
     ║            █░░░░░░░░░░░░│░░░░░░░░░░░░░░│░░░░░░░░░░░░░░█
     ║           █░░░░░░░░░░░░░│░░░░░░░░░░░░░░░│░░░░░░░░░░░░░░█
  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
 ▀██▄▄                                                                ▄▄██▀
   ▀▀█████████████████████████████████████████████████████████████████▀▀
 ≈≈ ~~≈ ≈~~ ≈≈≈ ~≈~ ≈≈ ~~~≈ ≈ ≈~≈~ ≈≈≈ ~~ ≈≈~≈≈ ~≈~~ ≈≈ ≈~~ ≈≈≈ ~≈ ≈≈~~ ≈
   ~≈≈ ≈~ ░▒░ ≈~≈≈ ~~ ≈≈░▒░≈ ~≈ ≈≈~ ░▒░~≈ ≈~≈ ~≈≈ ≈~ ~≈~≈ ≈≈ ~~≈ ≈≈~ ≈~~
```

A hooded boatman leans on a long pole (left) in a flat punt. A caged lantern hangs
at the bow (right) on a chain, with its glow on the water below. The robe uses the
Lamplighter's pleated `│` folds, so the three read as one family.

### Draft B: Ledger and quill

```text
                                          ╱
                                         ╱╱
                       ▄▄▄▄▄▄▄▄▄▄      ╱╱╱
                   ▄▄███▀▀▀▀▀▀▀▀███▄╱╱╱
                 ▄██▀▀            ▀▀██▄
                ██▀  ╭────╮ ╭────╮  ▀██
               ▐█▀   │ ◉◉ │─│ ◉◉ │   ▀█▌
               ▐█    ╰────╯ ╰────╯    █▌
                ▀██▄      ╲▁▁╱      ▄██▀
              ▄▄▄▄██▀▀▄▄▄▄▄▄▄▄▄▄▀▀██▄▄▄▄
             █▓▓▓▓▓▓▓│▓▓▓▓▓▓▓▓▓▓│▓▓▓▓▓▓▓█
            █▓▓▓▓▓▓▓▓│▓▓▓▓▓▓▓▓▓▓│▓▓▓▓▓▓▓▓█
           █▓▓▓▓▓▓▓▓▓│▓▓╔═══╦═══╗▓│▓▓▓▓▓▓▓▓█
          █▒▒▒▒▒▒▒▒▒▒│▒▒║░░░║░░░║▒│▒▒▒▒▒▒▒▒▒█
          █▒▒▒▒▒▒▒▒▒▒│▒▒║─░─║─░─║▒│▒▒▒▒▒▒▒▒▒█
         █░░░░░░░░░░░░░░░╚═══╩═══╝░░░░░░░░░░░░█
```

A closer bust: Old Quill looks over an open ledger and holds the great feather
behind his ear, its tip at the top right. Good for the greeting screen if the idle
picture is too wide.

### Draft C: The landing

```text
                                  ╷                    ╷
                                 ╭┴╮                  ╭┴╮
                                 │◉│                  │◉│
                                 ╰┬╯                  ╰┬╯
              ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄│▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄│▄▄▄▄▄▄▄▄▄▄▄
        ▄▄▄▄██▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀██▄▄▄▄
      ▄██▀▀                                                        ▀▀██▄
       ▀█▄▄                    ╔══════════╗                       ▄▄█▀
         ▀▀████▄▄▄▄            ║ ONE FARE ║           ▄▄▄▄████▀▀
               ▀▀▀▀▀██████████▄╚══════════╝██████████▀▀▀▀▀
  ░▒░ ≈~≈≈ ░░ ≈~≈ ░▒░ ≈≈~ ░▒░░ ≈~≈ ≈≈~ ░▒░░ ≈≈ ~≈~ ░▒░ ≈~~ ░░ ≈≈ ░▒░ ~≈≈
    ≈≈ ~≈ ░░░ ≈~ ≈≈░░ ~~≈ ░░░ ≈~≈ ~≈ ░░░ ≈≈~ ≈~ ░░░ ≈~≈ ~≈ ░░░ ≈≈ ~~≈
```

A wider scene for a map transition: the punt crossing at slack water with two lamps
on posts and a ticket board (the fare is always one). Can double as the detour
animation (the boat drifting sideways between two landings). Not needed for the first
build.

### Emblem (10 by 5, for the map)

```text
   ║  ╷   
   ║ ╭◉╮  
   ║ ╰┬╯  
 ▀▄▄▄▄▄▄▄▀
≈~≈~≈~≈~≈~
```

Letters, in capitals: `F` for the pole and the lantern cage, `B` for the hull, `G` for
the lantern flame, `M` for the water.

[ancients]: ../ancients.md
[biomes]: ../biomes.md
[beekeeper]: beekeeper.md
[map]: ../map.md
[relics]: ../relics.md
[art]: ../art.md
