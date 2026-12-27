# Ice and Fire for Horizon

**Unofficial 26.4.1 fork** · [Releases](https://github.com/TheApple05/iceandfire_rust/releases) · [Original Horizon port](https://github.com/naqezis/iceandfire_rust)

This fork updates naqezis’s Rust port of [Ice and Fire 2.1.13 beta 5](https://github.com/AlexModGuy/Ice_and_Fire/releases/tag/1.20.1-2.1.13-beta-5) by Raptorfarian and Alexthe666.
It targets [Horizon Nightly 2026-12-27](https://github.com/horizon-rust/horizon/releases/tag/sdk-050b30414bdb49c022cc73e0bcdee6af25f6ea6a) (`050b304`, Minecraft Java 26.4.1). Gameplay parity with the Forge version is incomplete.

It includes:

- dragons (fire, ice and lightning) from egg to stage 5, with riding, breath, roosts, caves and dragonforges;
- the other creatures: hippogryphs, amphitheres, cockatrices, pixies, sirens, hippocampi, sea serpents, trolls,
  cyclopes, gorgons, stymphalian birds, death worms, hydras, myrmex hives and the dread;
- their gear, blocks and structures;
- the bestiary.

## What changed in this fork

The 26.4.1 update keeps the original port's save identifiers. The fork adds the Blocks and Items creative tabs,
middle-click aliases for 29 spawn eggs, dragon courtship, 19 loom patterns, the 38 main advancements and 309 recipe unlocks.
It also changes how colonies save, how staff edits are checked, and how the game handles failed egg and horn transfers.

Preview .8 adds scribe houses to all five village pools and repairs the purple dragonscale block drop.
It brings back filled horn, bound crystal and drawn bow models, fixes bestiary diagrams and page layout,
and uses server food tags for five species. Put a bestiary and manuscripts in an Ice and Fire lectern.
Each Survival purchase costs three manuscripts.

Preview .9 separates local players’ bestiaries, mount controls, camera changes, siren effects and Myrmex staff edits.
The staff now shows its room controls and breeding toggle. Dragon animation, torch particles and structure
generation also use less duplicate work.

To breed dragons, feed a stage 4 or 5 pair of the same species and opposite sexes their matching stew.
Use fire stew for fire dragons, frost stew for ice dragons and lightning stew for lightning dragons.
Keep both awake, standing and close together. Nest blocks replace only bare soil with mob griefing enabled.

To make a banner pattern, combine paper with a matching ingredient such as a fire dragon heart.
Put the resulting pattern, a banner and a dye into a loom.

## Install

**Use [preview .9](https://github.com/TheApple05/iceandfire_rust/releases/tag/v2.1.13-horizon.9).**
See the [release audit](https://github.com/TheApple05/iceandfire_rust/releases/download/v2.1.13-horizon.9/Audit.md)
for tested behavior, performance measurements and remaining gaps.

Pick one download from the release that matches the exact build of your game.

| Horizon Nightly | Package |
| --- | --- |
| Dec 27 · `050b304` | `iceandfire_rust-2.1.13-horizon.9.hmod` |
| Dec 25 · `0342a42` | `iceandfire_rust-2.1.13-horizon.9-0342a42.hmod` |

1. Create a separate instance for that nightly. Start with a fresh world. Keep backups with their original game and mod versions.
2. Add just the matching `.hmod` to the instance as a local mod. Both files have the same mod ID.
3. Review the source before trusting native code. The launcher compiles the mod locally and runs it with your account’s permissions.

Enable only one port at a time. This fork keeps the mod ID `iceandfire_rust` and the `iceandfire:` content namespace. Remove the old mod or the separate Community Edition port from the test instance before adding this one. World migration from 26.3 has not been verified.

## Confirm a manual save in a local test

Horizon’s integrated server can take longer to save than its control interface waits for a reply.
For scripted Windows tests, set `IAF_SAVE_TRACE=1` in the test process environment before launching the game.
Use a private `--control-socket` descriptor and redirect the client’s standard error to a fresh log.
With the world open, run the following once from this branch with Python 3.

```powershell
python tools/save.py "path/to/ctl.json" "path/to/client.log"
```

Keep the session active and avoid other saves, pauses and shutdowns during this command.
It sends a single save request. On Horizon’s ten-second timeout, it waits up to another minute for the
same process and save cycle to confirm the world was flushed. An unconfirmed save or a reported
colony storage error fails the command. Keep the descriptor private because it grants local game control.
Ordinary gameplay needs no script. Horizon’s built-in deadline is unchanged.

## Build from source

```
horizon-launcher native-build "." --instance <instance> --trust-native-code
```

## Licence and credits

This port is conveyed under the original's terms:

- the Ice and Fire Custom Open-Source Library License ([LICENSE](LICENSE)) for the whole;
- LGPL-3.0-or-later for the files that come from Ice and Fire Community Edition, by IAFEnvoy, xiaowu and uoay.

[NOTICE.md](NOTICE.md) says what comes from where.
