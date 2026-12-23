# Changelog

The version in `[workspace.package]` is the version of every crate in this
repository, and it is the tag the application repository
[`rustrepeater`](https://gitlab.com/corruptedstack/rustrepeater) pins. Releases
are cut by hand on GitLab under the operator's certification; the recipe lives in
that repository's [`docs/publishing.md`](https://gitlab.com/corruptedstack/rustrepeater/-/blob/main/docs/publishing.md).

A tag is immutable once pushed. A mistake is a new patch release, never a moved
tag — which is why **v0.2.0 is withdrawn** rather than re-cut (see below).

## v0.3.0 — 2026-12-23

### MeshCore floods declare a path hash size

A flood's path is a list of relay stamps, and until now every stamp was one
byte, so the frame could not say how many bytes each relay behind it was going
to write. Originations now declare it:

- `rustmesh-meshcore`: `Frame` carries `path_hash_size`, so a heard flood's path
  is read in the size its originator declared instead of always one byte, and
  `path_hops()` counts accordingly. `build_flood_frame_sized(payload_type,
  payload, hash_size)` builds an origination that declares `hash_size`
  (**1..=3**, default **3** — the companion's `hash_mode + 1`);
  `build_flood_frame` keeps shipping firmware's one-byte default.
  `flood_would_loop` and the path iteration honour the declared size, so a
  3-byte mesh is deduped against 3-byte stamps.
- `rustmesh-cli`: `rmesh mc-send` and `rmesh mc-advert` take
  `--path-hash-size` (1..=3, default 3).

Relaying a *heard* flood is unchanged by any of this: a relay keeps the size its
ingress frame declared, never a local key.

### Repository

- This repository is the **golden source** for the library crates. It is edited
  and pushed directly; the generator that used to write it from another
  checkout is retired, and there is no workspace above it.
- The GitLab URLs moved to the `corruptedstack` group. The GitHub mirrors did
  not move: they stay `github.com/dblaber/*`, and they are read-only mirrors of
  GitLab.

### Withdrawn: v0.2.0

v0.2.0 was tagged and pushed on 2026-12-23 **without the operator's
certification**, and has been withdrawn: the tag is deleted, and its content is
what v0.3.0 ships. Nothing here changed between the withdrawn tag and this one
except the version and these notes.

## v0.1.1 — 2026-12-22

Version-only. The crates were re-tagged so the application's v0.1.1 could pin a
tag that existed at the content it shipped; no crate code changed.

## v0.1.0 — 2026-12-21

The first release of the library half: the CH341 and SX1262 transports, the
spidev backend, the radio bring-up layer, the simulated chip (`rustmesh-sim`),
the LoRa airtime math, both protocol codecs (Meshtastic and MeshCore), and the
`rmesh` and `rspike` binaries.