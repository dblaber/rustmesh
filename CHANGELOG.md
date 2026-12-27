# Changelog

The version in `[workspace.package]` is the version of every crate in this
repository, and it is the tag the application repository
[`rustrepeater`](https://gitlab.com/corruptedstack/rustrepeater) pins. Releases
are cut by hand on GitLab under the operator's certification; the recipe lives in
that repository's [`docs/publishing.md`](https://gitlab.com/corruptedstack/rustrepeater/-/blob/main/docs/publishing.md).

A tag is immutable once pushed. A mistake is a new release, never a moved tag.

## v0.5.0 — 2026-12-27

### Experimental SX1262 spectral-scan support

- `rustmesh-sx1262` adds the explicit, opt-in spectral-scan command path:
  FSK modem preparation, the volatile 386-word patch upload, scan start/abort,
  status polling and decoding of the 33 power bins. The values are counts, not
  calibrated dBm or frequency bins, and the patch must be uploaded again after
  a reset or power cycle.
- `rustmesh-sim` models the command/status/result contract and provides
  frequency-specific idle-level hooks for sweep tests. This is a test seam,
  not a physical RF model.
- The Semtech/RadioLib notices are retained in `NOTICE.md` and
  `patch_scan.rs`. Real-RF validation is still required before trusting this
  experimental path; normal LoRa relay operation is unchanged.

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

## v0.1.1 — 2026-12-22

Version-only. The crates were re-tagged so the application's v0.1.1 could pin a
tag that existed at the content it shipped; no crate code changed.

## v0.1.0 — 2026-12-21

The first release of the library half: the CH341 and SX1262 transports, the
spidev backend, the radio bring-up layer, the simulated chip (`rustmesh-sim`),
the LoRa airtime math, both protocol codecs (Meshtastic and MeshCore), and the
`rmesh` and `rspike` binaries.