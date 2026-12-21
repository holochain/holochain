# Changelog

This file conveniently consolidates all of the crates individual CHANGELOG.md files and groups them by timestamps at which crates were released. The file is updated every time one or more crates are released.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/). This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

# \[Unreleased\]

## Holonix

- Slim down the Rust toolchain [\#2854](https://github.com/holochain/holochain/pull/2854)
  - choose a manual set of toolchain components and effectively exclude *rust-docs*.
  - only keep `wasm32-unknown-unknown` as a cross-compilation target.
- Bump holonix rust version to 1.71.1. [\#2660](https://github.com/holochain/holochain/pull/2660)
- Add `override` to `devSells.holonix` and `packages.holochain` [\#2862](https://github.com/holochain/holochain/pull/2862)

# 20261221.034152

## [hcterm-0.8.0-dev.20](crates/hcterm/CHANGELOG.md#0.8.0-dev.20)

## [holochain\_cli-0.8.0-dev.21](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.21)

## [holochain\_cli\_bundle-0.8.0-dev.16](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_cli\_client-0.8.0-dev.21](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.21)

## [holochain\_cli\_sandbox-0.8.0-dev.21](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.21)

## [holochain\_client-0.10.0-dev.20](crates/holochain_client/CHANGELOG.md#0.10.0-dev.20)

## [holochain-0.8.0-dev.20](crates/holochain/CHANGELOG.md#0.8.0-dev.20)

- Fix gossip between peers stalling with a `too many SQL variables` error when one peer offers more than about 10,900 op ids in a single exchange. The conductor checked every offered id in one SQL statement, which exceeded SQLite’s limit on bound parameters, so the exchange was dropped and offered again each round; peers with a large set of ops to exchange never synced and their storage arcs stayed empty. The check, and the reads that serve requested ops, now handle any number of op ids. \#6062
- Fix app and admin websocket messages being delayed by about 40 ms when both sides send on the same connection, for example signals arriving at a client that is also making zome calls. \#6084
- Fix the scheduler running three database statements for every running cell on each 100 ms tick when nothing is scheduled, which cost an idle conductor about 0.5 to 1 % of a core per cell; a cell whose DNA holds no scheduled function now skips the tick without a query. \#6093
- A conductor can give one DNA space its own bootstrap server, relay, and relay credential, including when that cell joins the network to restore its source chain, while other spaces stay on the conductor defaults. App manifest bootstrap and relay URLs still take priority. \#6100
- A space override’s relay credential is used for that space’s relay; when it is unset, the space’s bootstrap credential is used. \#6100

## [holochain\_cascade-0.8.0-dev.20](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.20)

## [holochain\_conductor\_config-0.8.0-dev.16](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_wasm\_test\_utils-0.8.0-dev.16](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_websocket-0.8.0-dev.16](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_p2p-0.8.0-dev.20](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.20)

## [holochain\_state-0.8.0-dev.20](crates/holochain_state/CHANGELOG.md#0.8.0-dev.20)

## [holochain\_data-0.8.0-dev.20](crates/holochain_data/CHANGELOG.md#0.8.0-dev.20)

## [holochain\_conductor\_api-0.8.0-dev.16](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_keystore-0.8.0-dev.16](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_types-0.8.0-dev.16](crates/holochain_types/CHANGELOG.md#0.8.0-dev.16)

# 20261214.120218

## [hcterm-0.8.0-dev.19](crates/hcterm/CHANGELOG.md#0.8.0-dev.19)

## [holochain\_cli-0.8.0-dev.20](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.20)

## [holochain\_cli\_client-0.8.0-dev.20](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.20)

## [holochain\_cli\_sandbox-0.8.0-dev.20](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.20)

## [holochain\_client-0.10.0-dev.19](crates/holochain_client/CHANGELOG.md#0.10.0-dev.19)

## [holochain-0.8.0-dev.19](crates/holochain/CHANGELOG.md#0.8.0-dev.19)

- Fix `enable_app`, `disable_app`, `install_app` and `uninstall_app` failing immediately with “database is locked” while zome calls run. The conductor state update now takes the database write lock before it reads the state, so it waits for other writers. \#6098

## [holochain\_cascade-0.8.0-dev.19](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.19)

## [holochain\_p2p-0.8.0-dev.19](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.19)

## [holochain\_state-0.8.0-dev.19](crates/holochain_state/CHANGELOG.md#0.8.0-dev.19)

## [holochain\_data-0.8.0-dev.19](crates/holochain_data/CHANGELOG.md#0.8.0-dev.19)

# 20261207.055111

## [hcterm-0.8.0-dev.18](crates/hcterm/CHANGELOG.md#0.8.0-dev.18)

## [holochain\_cli-0.8.0-dev.19](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.19)

## [holochain\_cli\_client-0.8.0-dev.19](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.19)

## [holochain\_cli\_sandbox-0.8.0-dev.19](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.19)

## [holochain\_client-0.10.0-dev.18](crates/holochain_client/CHANGELOG.md#0.10.0-dev.18)

## [holochain-0.8.0-dev.18](crates/holochain/CHANGELOG.md#0.8.0-dev.18)

- Fix a persisted scheduled function that returns no next schedule deleting an ephemeral schedule requested for it while the invocation was running; only the persisted row is now removed, so the new request survives. \#6077
- Fix a persisted scheduled function that returns a next schedule overwriting an ephemeral schedule requested for it while the invocation was running; the newer request is now left in place to run and returns the next schedule when it does. \#6077
- Fixed a performance regression introduced in 0.7.0 where every zome call read and deserialized the agent’s whole source chain to check whether zome init had run, adding time proportional to chain length to each call. The init result is now cached per cell, and source chain queries (including the `query` host function) apply action-type and sequence-range filters in SQL instead of loading the whole chain. \#6060
- Fix a scheduled function requested by a zome call being deleted without running when a scheduler pass listed the due rows before the call’s source-chain flush committed but deleted them after; scheduler passes now atomically claim the ephemeral schedules they dispatch, so a schedule committed during a pass is dispatched by that pass or survives to the next one. \#6077

## [holochain\_cascade-0.8.0-dev.18](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.18)

## [holochain\_p2p-0.8.0-dev.18](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.18)

## [holochain\_state-0.8.0-dev.18](crates/holochain_state/CHANGELOG.md#0.8.0-dev.18)

## [holochain\_data-0.8.0-dev.18](crates/holochain_data/CHANGELOG.md#0.8.0-dev.18)

# 20261130.054810

## [hcterm-0.8.0-dev.17](crates/hcterm/CHANGELOG.md#0.8.0-dev.17)

## [holochain\_cli-0.8.0-dev.18](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.18)

## [holochain\_cli\_bundle-0.8.0-dev.15](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_cli\_client-0.8.0-dev.18](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.18)

## [holochain\_cli\_sandbox-0.8.0-dev.18](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.18)

## [holochain\_client-0.10.0-dev.17](crates/holochain_client/CHANGELOG.md#0.10.0-dev.17)

## [holochain-0.8.0-dev.17](crates/holochain/CHANGELOG.md#0.8.0-dev.17)

- Fix the conductor failing to start with an in-process lair keystore when the lair root path is too long for a unix domain socket, which prevented Holochain from booting on iOS. \#5977
- Fix `hc sandbox generate --run` failing to start the conductor with `StoreAlreadyOwned` when the sandbox uses an in-process lair keystore, by waiting for the conductor that installs the app to exit before starting another one on the same sandbox. \#5977
- Fix in-process lair keystore option to actually start it in-process. Formerly it was started as a standalone process counter to what the variant said.
- Fix the time-slice and earliest-timestamp op-store reads, which kitsune2 issues for every sector on each 15-minute DHT update and when a space is created, scanning every action in the DHT. They now express the arc as location ranges and read them through a new `ChainOp(storage_center_loc)` index, so an idle conductor no longer keeps a core busy after each update and cell startup no longer stalls as the store grows. Existing databases gain the index on the next conductor start. \#5726

## [holochain\_cascade-0.8.0-dev.17](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.17)

## [holochain\_conductor\_config-0.8.0-dev.15](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_wasm\_test\_utils-0.8.0-dev.15](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_websocket-0.8.0-dev.15](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_p2p-0.8.0-dev.17](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.17)

## [holochain\_state-0.8.0-dev.17](crates/holochain_state/CHANGELOG.md#0.8.0-dev.17)

## [holochain\_data-0.8.0-dev.17](crates/holochain_data/CHANGELOG.md#0.8.0-dev.17)

## [holochain\_conductor\_api-0.8.0-dev.15](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_keystore-0.8.0-dev.15](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_types-0.8.0-dev.15](crates/holochain_types/CHANGELOG.md#0.8.0-dev.15)

# 20261123.052108

## [hcterm-0.8.0-dev.16](crates/hcterm/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_cli-0.8.0-dev.17](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.17)

## [holochain\_cli\_bundle-0.8.0-dev.14](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_cli\_client-0.8.0-dev.17](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.17)

## [holochain\_cli\_sandbox-0.8.0-dev.17](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.17)

## [holochain\_client-0.10.0-dev.16](crates/holochain_client/CHANGELOG.md#0.10.0-dev.16)

## [holochain-0.8.0-dev.16](crates/holochain/CHANGELOG.md#0.8.0-dev.16)

- Cache the Wasm module together with the engine it was compiled with to prevent memory leaks. Dropping a module does not remove the executable code from memory, until the engine is dropped.
- Fix a failed `create_clone_cell` call leaving the clone cell in the conductor state without genesis, which made every later conductor startup fail with `CellWithoutGenesis`. Genesis now runs before the clone cell is added to the app, as it does when an app is installed, and clone cell creation runs one call at a time. \#6035

## [holochain\_cascade-0.8.0-dev.16](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_conductor\_config-0.8.0-dev.14](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_test\_wasm\_common-0.8.0-dev.7](crates/holochain_test_wasm_common/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_wasm\_test\_utils-0.8.0-dev.14](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_websocket-0.8.0-dev.14](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_p2p-0.8.0-dev.16](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_state-0.8.0-dev.16](crates/holochain_state/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_data-0.8.0-dev.16](crates/holochain_data/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_conductor\_api-0.8.0-dev.14](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_keystore-0.8.0-dev.14](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_state\_types-0.8.0-dev.6](crates/holochain_state_types/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_types-0.8.0-dev.14](crates/holochain_types/CHANGELOG.md#0.8.0-dev.14)

## [mr\_bundle-0.8.0-dev.6](crates/mr_bundle/CHANGELOG.md#0.8.0-dev.6)

# 20261116.042515

## [hcterm-0.8.0-dev.15](crates/hcterm/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_cli-0.8.0-dev.16](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_cli\_bundle-0.8.0-dev.13](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_cli\_client-0.8.0-dev.16](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_cli\_sandbox-0.8.0-dev.16](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_client-0.10.0-dev.15](crates/holochain_client/CHANGELOG.md#0.10.0-dev.15)

## [holochain-0.8.0-dev.15](crates/holochain/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_cascade-0.8.0-dev.15](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_conductor\_config-0.8.0-dev.13](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_wasm\_test\_utils-0.8.0-dev.13](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_websocket-0.8.0-dev.13](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_p2p-0.8.0-dev.15](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_state-0.8.0-dev.15](crates/holochain_state/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_data-0.8.0-dev.15](crates/holochain_data/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_conductor\_api-0.8.0-dev.13](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_keystore-0.8.0-dev.13](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_types-0.8.0-dev.13](crates/holochain_types/CHANGELOG.md#0.8.0-dev.13)

# 20261109.041421

## [holochain\_cli-0.8.0-dev.15](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_cli\_client-0.8.0-dev.15](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_cli\_sandbox-0.8.0-dev.15](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.15)

# 20261102.035837

## [hcterm-0.8.0-dev.14](crates/hcterm/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_cli-0.8.0-dev.14](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_cli\_bundle-0.8.0-dev.12](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_cli\_client-0.8.0-dev.14](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_cli\_sandbox-0.8.0-dev.14](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_client-0.10.0-dev.14](crates/holochain_client/CHANGELOG.md#0.10.0-dev.14)

## [holochain-0.8.0-dev.14](crates/holochain/CHANGELOG.md#0.8.0-dev.14)

- Fix shutting down a conductor leaving its network transport and background network tasks running, so a conductor shut down in a process that keeps running no longer stays reachable by peers. \#6010
- Fix revoking or updating a capability grant also invalidating other grants with identical content, including a grant created after the revoked one. Revoking or updating now affects only the grant it names, so other grants with the same content stay valid and must be revoked or updated separately. \#6009
- Fix publishing agent info for one space overwriting the connection preflight’s infos for all other spaces. \#5962

## [holochain\_cascade-0.8.0-dev.14](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_conductor\_config-0.8.0-dev.12](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_wasm\_test\_utils-0.8.0-dev.12](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_websocket-0.8.0-dev.12](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_p2p-0.8.0-dev.14](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_state-0.8.0-dev.14](crates/holochain_state/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_data-0.8.0-dev.14](crates/holochain_data/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_conductor\_api-0.8.0-dev.12](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_keystore-0.8.0-dev.12](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_types-0.8.0-dev.12](crates/holochain_types/CHANGELOG.md#0.8.0-dev.12)

# 20261026.124756

## [hcterm-0.8.0-dev.13](crates/hcterm/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_cli-0.8.0-dev.13](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_cli\_bundle-0.8.0-dev.11](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_cli\_client-0.8.0-dev.13](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_cli\_sandbox-0.8.0-dev.13](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_client-0.10.0-dev.13](crates/holochain_client/CHANGELOG.md#0.10.0-dev.13)

## [holochain-0.8.0-dev.13](crates/holochain/CHANGELOG.md#0.8.0-dev.13)

- Fix warrants that failed validation being returned in local queries through `get_agent_activity`, `must_get_agent_activity`. \#6013
- Add an optional `init_properties` field to `CreateCloneCellPayload` so bytes passed when creating a clone cell are readable by the clone’s `init` callback through `get_init_properties`, the same way `InstallApp` already supports it for provisioned cells. \#6000

## [holochain\_cascade-0.8.0-dev.13](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_conductor\_config-0.8.0-dev.11](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_wasm\_test\_utils-0.8.0-dev.11](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_websocket-0.8.0-dev.11](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_p2p-0.8.0-dev.13](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_state-0.8.0-dev.13](crates/holochain_state/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_data-0.8.0-dev.13](crates/holochain_data/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_conductor\_api-0.8.0-dev.11](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_keystore-0.8.0-dev.11](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_types-0.8.0-dev.11](crates/holochain_types/CHANGELOG.md#0.8.0-dev.11)

# 20261019.025510

## [hcterm-0.8.0-dev.12](crates/hcterm/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_cli-0.8.0-dev.12](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_cli\_client-0.8.0-dev.12](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_cli\_sandbox-0.8.0-dev.12](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_client-0.10.0-dev.12](crates/holochain_client/CHANGELOG.md#0.10.0-dev.12)

## [holochain-0.8.0-dev.12](crates/holochain/CHANGELOG.md#0.8.0-dev.12)

- Fix uninstalling an app, or deleting a clone cell, leaving the DNA’s peer metadata database on disk and its DNA definition, entry definitions and WASM code in `wasm.db`. When the last cell of a DNA is removed those are now deleted too; WASM code and entry definitions still used by another installed DNA are kept. \#5992
- Add indexes to the DHT database so link, record update and delete, chain, entry, gossip and validation receipt reads stay fast as the database grows. Existing databases gain the indexes on the next conductor start. \#5726

## [holochain\_cascade-0.8.0-dev.12](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_p2p-0.8.0-dev.12](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_state-0.8.0-dev.12](crates/holochain_state/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_data-0.8.0-dev.12](crates/holochain_data/CHANGELOG.md#0.8.0-dev.12)

# 20261012.035633

## [hcterm-0.8.0-dev.11](crates/hcterm/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_cli-0.8.0-dev.11](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_cli\_client-0.8.0-dev.11](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_cli\_sandbox-0.8.0-dev.11](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_client-0.10.0-dev.11](crates/holochain_client/CHANGELOG.md#0.10.0-dev.11)

## [holochain-0.8.0-dev.11](crates/holochain/CHANGELOG.md#0.8.0-dev.11)

- Fix an op received through publish or gossip whose entry does not match its action’s entry hash being dropped on its own while the rest of the batch was stored. The whole batch is now dropped, just like for an op with an invalid signature, because an honest peer never sends such an op. \#5994
- Fix authored ops being marked as published when no eligible remote storage peers are available, so they remain eligible for publication after peer discovery. \#6020
- Add indexes on `Action(author, seq)` and `ChainOp(action_hash, op_type)` to the DHT database, so agent activity walks, record lookups and op integration no longer scan every op held. \#6007
- `must_get_agent_activity` with `ChainFilter::take(n)` now reads only the `n` actions below the chain top instead of the author’s whole chain. \#6007
- Fix network-received entries being stored without checking that they hash to the entry hash named by their action. An op received through publish or gossip, and a `get` response fetched from a peer, are now dropped when the entry does not match the action, before anything is written. The action’s author is not warranted, since only the entry hash is covered by the action signature, so raw entry bytes may have been swapped by a third party and a signature verification would not catch it. \#5994

## [holochain\_cascade-0.8.0-dev.11](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_p2p-0.8.0-dev.11](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_state-0.8.0-dev.11](crates/holochain_state/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_data-0.8.0-dev.11](crates/holochain_data/CHANGELOG.md#0.8.0-dev.11)

# 20261006.093133

## [hcterm-0.8.0-dev.10](crates/hcterm/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_cli-0.8.0-dev.10](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_cli\_bundle-0.8.0-dev.10](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_cli\_client-0.8.0-dev.10](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_cli\_sandbox-0.8.0-dev.10](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_client-0.10.0-dev.10](crates/holochain_client/CHANGELOG.md#0.10.0-dev.10)

## [holochain-0.8.0-dev.10](crates/holochain/CHANGELOG.md#0.8.0-dev.10)

- Add `GrantDirectSignalCapability` to the app and admin interfaces, so the capability grant that direct signals require can be created without a coordinator zome. On the app interface the grant is restricted to cells of the connected app. The Rust client gains `AppWebsocket::send_direct_signal`, `AppWebsocket::grant_direct_signal_capability` and `AdminWebsocket::grant_direct_signal_capability`. \#5986

## [holochain\_cascade-0.8.0-dev.10](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_conductor\_config-0.8.0-dev.10](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_wasm\_test\_utils-0.8.0-dev.10](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_websocket-0.8.0-dev.10](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_p2p-0.8.0-dev.10](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_state-0.8.0-dev.10](crates/holochain_state/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_data-0.8.0-dev.10](crates/holochain_data/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_conductor\_api-0.8.0-dev.10](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_keystore-0.8.0-dev.10](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_types-0.8.0-dev.10](crates/holochain_types/CHANGELOG.md#0.8.0-dev.10)

# 20261005.034003

## [hcterm-0.8.0-dev.9](crates/hcterm/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_cli-0.8.0-dev.9](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_cli\_bundle-0.8.0-dev.9](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_cli\_client-0.8.0-dev.9](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_cli\_sandbox-0.8.0-dev.9](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_client-0.10.0-dev.9](crates/holochain_client/CHANGELOG.md#0.10.0-dev.9)

## [holochain-0.8.0-dev.9](crates/holochain/CHANGELOG.md#0.8.0-dev.9)

- Fix source-chain restore reporting completion while the chain still appears empty when gossip has already staged its actions for validation.
- **BREAKING CHANGE**: Capability grants are restructured to make room for capabilities other than zome calls. A grant is now `CapGrantEntry { tag, constraint, capability }`: `constraint` (formerly `access`) says who may claim the grant, and `capability` says what it grants: `Capability::ZomeCall(ZomeCallGrant { functions })` or `Capability::DirectSignal` — build those shapes with `CapGrant::new_zome_call_grant` and `CapGrant::new_direct_signal_grant`. A grant only authorizes the capability it was issued for, and the chain author’s implicit access covers zome calls only, so a direct signal needs an explicit grant even for the authoring agent. The admin API follows: `GrantZomeCallCapability`’s `cap_grant` is now a `GrantZomeCallCapabilityGrant { tag, constraint, grant: { functions } }` rather than a whole grant, so it can only ever grant zome calls, and `ListCapabilityGrants` reports the new grant shape. Capability grants already on a source chain cannot be read by this version and must be re-issued. Types are renamed to match: `ZomeCallCapGrant` → `CapGrant`, the old `CapGrant` enum → `CapAccess`, `CapAccess` → `GrantConstraint`, `DesensitizedZomeCallCapGrant` → `DesensitizedCapGrant`, `CapAccessInfo` → `GrantConstraintInfo`. \#5820
- **BREAKING CHANGE**: Receiving direct signals now requires an explicit `Capability::DirectSignal` grant, including signals from the receiving agent itself. Create grants with `CapGrant::new_direct_signal_grant` and supply `cap_secret` when sending against an assigned or transferable grant. The direct signal network encoding has changed, so sending and receiving peers must upgrade together. \#5820
- Fix capability grants being looked up in the public entry table before the author’s private entries. Cap grants are always private and are now read only from the chain author’s private entries, at every place the conductor resolves them. \#5995
- **BREAKING CHANGE**: Support membrane proofs and init properties from base64 or binary files in CLI role settings, add `hc client call install-app --membrane-proof`, and add `hc client provide-memproofs` for deferred installation. `RoleSettingsYaml` byte fields now use `OpaqueBytesSource`, and `From<RoleSettingsYaml> for RoleSettings` is removed. Use `RoleSettingsYaml::resolve(base_dir)` instead. Refs \#1613

## [holochain\_cascade-0.8.0-dev.9](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_conductor\_config-0.8.0-dev.9](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_test\_wasm\_common-0.8.0-dev.6](crates/holochain_test_wasm_common/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_wasm\_test\_utils-0.8.0-dev.9](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_websocket-0.8.0-dev.9](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_p2p-0.8.0-dev.9](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_state-0.8.0-dev.9](crates/holochain_state/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_data-0.8.0-dev.9](crates/holochain_data/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_conductor\_api-0.8.0-dev.9](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_keystore-0.8.0-dev.9](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_state\_types-0.8.0-dev.5](crates/holochain_state_types/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_types-0.8.0-dev.9](crates/holochain_types/CHANGELOG.md#0.8.0-dev.9)

## [mr\_bundle-0.8.0-dev.5](crates/mr_bundle/CHANGELOG.md#0.8.0-dev.5)

# 20260921.025729

## [hcterm-0.8.0-dev.8](crates/hcterm/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_cli-0.8.0-dev.8](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_cli\_bundle-0.8.0-dev.8](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_cli\_client-0.8.0-dev.8](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_cli\_sandbox-0.8.0-dev.8](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_client-0.10.0-dev.8](crates/holochain_client/CHANGELOG.md#0.10.0-dev.8)

## [holochain-0.8.0-dev.8](crates/holochain/CHANGELOG.md#0.8.0-dev.8)

- **BREAKING CHANGE**: Fix a `CloseChain` action with an agent migration target being signed and verified with the target key instead of the chain author’s key. This let any agent publish a `CloseChain` in another agent’s name and fork their chain. Every action is now signed by and verified against its author. \#5981

## [holochain\_cascade-0.8.0-dev.8](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_conductor\_config-0.8.0-dev.8](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_wasm\_test\_utils-0.8.0-dev.8](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_websocket-0.8.0-dev.8](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_p2p-0.8.0-dev.8](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_state-0.8.0-dev.8](crates/holochain_state/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_data-0.8.0-dev.8](crates/holochain_data/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_conductor\_api-0.8.0-dev.8](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_keystore-0.8.0-dev.8](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_types-0.8.0-dev.8](crates/holochain_types/CHANGELOG.md#0.8.0-dev.8)

# 20260914.030009

## [hcterm-0.8.0-dev.7](crates/hcterm/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_cli-0.8.0-dev.7](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_cli\_bundle-0.8.0-dev.7](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_cli\_client-0.8.0-dev.7](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_cli\_sandbox-0.8.0-dev.7](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_client-0.10.0-dev.7](crates/holochain_client/CHANGELOG.md#0.10.0-dev.7)

## [holochain-0.8.0-dev.7](crates/holochain/CHANGELOG.md#0.8.0-dev.7)

- **BREAKING CHANGE**: The HDI and HDK crates have been split out into their own repositories and no longer follow the versioning of this monorepo. `hdi`, `hdk_derive`, `holo_hash`, `holochain_integrity_types`, `holochain_timestamp`, `holochain_secure_primitive`, `holochain_util` and `fixt` are released from [holochain-hdi](https://github.com/holochain/holochain-hdi) starting at `0.9.0-dev.4`. `hdk`, `holochain_zome_types` and `holochain_nonce` from [holochain-hdk](https://github.com/holochain/holochain-hdk) starting at `0.9.0-dev.0`. hApp projects should update those dependencies to the new versions. \#5400

## [holochain\_cascade-0.8.0-dev.7](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_conductor\_config-0.8.0-dev.7](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_test\_wasm\_common-0.8.0-dev.5](crates/holochain_test_wasm_common/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_wasm\_test\_utils-0.8.0-dev.7](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_websocket-0.8.0-dev.7](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_p2p-0.8.0-dev.7](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_state-0.8.0-dev.7](crates/holochain_state/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_data-0.8.0-dev.7](crates/holochain_data/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_conductor\_api-0.8.0-dev.7](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_keystore-0.8.0-dev.7](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_state\_types-0.8.0-dev.4](crates/holochain_state_types/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_types-0.8.0-dev.7](crates/holochain_types/CHANGELOG.md#0.8.0-dev.7)

## [mr\_bundle-0.8.0-dev.4](crates/mr_bundle/CHANGELOG.md#0.8.0-dev.4)

# 20260907.022923

## [hcterm-0.8.0-dev.6](crates/hcterm/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_cli-0.8.0-dev.6](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_cli\_bundle-0.8.0-dev.6](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_cli\_client-0.8.0-dev.6](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_cli\_sandbox-0.8.0-dev.6](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_client-0.10.0-dev.6](crates/holochain_client/CHANGELOG.md#0.10.0-dev.6)

## [holochain-0.8.0-dev.6](crates/holochain/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_cascade-0.8.0-dev.6](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_conductor\_config-0.8.0-dev.6](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_test\_wasm\_common-0.8.0-dev.4](crates/holochain_test_wasm_common/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_wasm\_test\_utils-0.8.0-dev.6](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_websocket-0.8.0-dev.6](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.6)

## [hdk-0.8.0-dev.4](crates/hdk/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_p2p-0.8.0-dev.6](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_state-0.8.0-dev.6](crates/holochain_state/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_data-0.8.0-dev.6](crates/holochain_data/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_conductor\_api-0.8.0-dev.6](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_keystore-0.8.0-dev.6](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_types-0.8.0-dev.6](crates/holochain_types/CHANGELOG.md#0.8.0-dev.6)

# 20260831.030531

## [hcterm-0.8.0-dev.5](crates/hcterm/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_cli-0.8.0-dev.5](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_cli\_bundle-0.8.0-dev.5](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_cli\_client-0.8.0-dev.5](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_cli\_sandbox-0.8.0-dev.5](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_client-0.10.0-dev.5](crates/holochain_client/CHANGELOG.md#0.10.0-dev.5)

## [holochain-0.8.0-dev.5](crates/holochain/CHANGELOG.md#0.8.0-dev.5)

- Reject bundle resource identifiers containing absolute paths or parent directory traversal, preventing malicious bundles from writing resources outside their extraction directory. \#5784
- Fix `GrantZomeCallCapability` and `RevokeZomeCallCapability` bypassing self-validation. The admin calls now validate the commit the same way zome calls do, so granting or revoking a capability on a closed source chain fails instead of writing an invalid action that peers would reject and warrant the agent for. \#5949
- `hc dna hash` now accepts modifier overrides: `--network-seed`/`-s` and `--role-settings <path to yaml>`, matching the semantics of `hc sandbox generate`. This makes it possible to compute ahead of time the DNA hash a role will have once install-time modifiers are applied. A `network_seed` in the role settings file takes precedence over `--network-seed`, mirroring installation. \#5946
- Fix `AdminRequest::ListCapabilityGrants` with `include_revoked: false` always returning an empty list. It now lists the capability grants that have not been revoked. \#5950
- **BREAKING CHANGE**: Capability grants are restructured to make room for capabilities other than zome calls. A grant is now `CapGrantEntry { tag, constraint, capability }`: `constraint` (formerly `access`) says who may claim the grant, and `capability` says what it grants, currently `Capability::ZomeCall(ZomeCallGrant { functions })` — build that shape with `CapGrant::new_zome_call_grant`. A grant only authorizes the capability it was issued for. The admin API follows: `GrantZomeCallCapability`’s `cap_grant` is now a `GrantZomeCallCapabilityGrant { tag, constraint, grant: { functions } }` rather than a whole grant, so it can only ever grant zome calls, and `ListCapabilityGrants` reports the new grant shape. Capability grants already on a source chain cannot be read by this version and must be re-issued. Types are renamed to match: `ZomeCallCapGrant` → `CapGrant`, the old `CapGrant` enum → `CapAccess`, `CapAccess` → `GrantConstraint`, `DesensitizedZomeCallCapGrant` → `DesensitizedCapGrant`, `CapAccessInfo` → `GrantConstraintInfo`. \#5820
- **BREAKING CHANGE**: Remove `Entry::app_fancy` and `Entry::entry_type`. Use `Entry::app` with `SerializedBytes`, and read an entry type from the action that wrote it.
- Fix source-chain restore was ignoring an app’s manifest `bootstrap_url`/`relay_url` overrides, and instead always joined the network with the conductor’s default config.
- Fix a source-chain restore bug where ordinary gossip for the restoring agent’s own chain could be rejected during validation and permanently block restore’s own write, leaving the cell’s chain looking empty after `enable_app`.
- Fix source-chain restore stalling permanently when no peers are yet known for the agent’s DHT location. It now retries like any other insufficient-peers response.

## [holochain\_cascade-0.8.0-dev.5](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_conductor\_config-0.8.0-dev.5](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_test\_wasm\_common-0.8.0-dev.3](crates/holochain_test_wasm_common/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_wasm\_test\_utils-0.8.0-dev.5](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_websocket-0.8.0-dev.5](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.5)

## [hdk-0.8.0-dev.3](crates/hdk/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_p2p-0.8.0-dev.5](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.5)

## [hdi-0.9.0-dev.3](crates/hdi/CHANGELOG.md#0.9.0-dev.3)

## [holochain\_state-0.8.0-dev.5](crates/holochain_state/CHANGELOG.md#0.8.0-dev.5)

## [hdk\_derive-0.8.0-dev.3](crates/hdk_derive/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_data-0.8.0-dev.5](crates/holochain_data/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_conductor\_api-0.8.0-dev.5](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_keystore-0.8.0-dev.5](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_state\_types-0.8.0-dev.3](crates/holochain_state_types/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_types-0.8.0-dev.5](crates/holochain_types/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_zome\_types-0.8.0-dev.3](crates/holochain_zome_types/CHANGELOG.md#0.8.0-dev.3)

## [mr\_bundle-0.8.0-dev.3](crates/mr_bundle/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_integrity\_types-0.8.0-dev.3](crates/holochain_integrity_types/CHANGELOG.md#0.8.0-dev.3)

# 20260824.005809

## [hcterm-0.8.0-dev.4](crates/hcterm/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_cli-0.8.0-dev.4](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_cli\_bundle-0.8.0-dev.4](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_cli\_client-0.8.0-dev.4](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_cli\_sandbox-0.8.0-dev.4](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_client-0.10.0-dev.4](crates/holochain_client/CHANGELOG.md#0.10.0-dev.4)

## [holochain-0.8.0-dev.4](crates/holochain/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_cascade-0.8.0-dev.4](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_conductor\_config-0.8.0-dev.4](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_wasm\_test\_utils-0.8.0-dev.4](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_websocket-0.8.0-dev.4](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_p2p-0.8.0-dev.4](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_state-0.8.0-dev.4](crates/holochain_state/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_data-0.8.0-dev.4](crates/holochain_data/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_conductor\_api-0.8.0-dev.4](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_keystore-0.8.0-dev.4](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_types-0.8.0-dev.4](crates/holochain_types/CHANGELOG.md#0.8.0-dev.4)

# 20260820.161351

## [hcterm-0.8.0-dev.3](crates/hcterm/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_cli-0.8.0-dev.3](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_cli\_bundle-0.8.0-dev.3](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_cli\_client-0.8.0-dev.3](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_cli\_sandbox-0.8.0-dev.3](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_client-0.10.0-dev.3](crates/holochain_client/CHANGELOG.md#0.10.0-dev.3)

## [holochain-0.8.0-dev.3](crates/holochain/CHANGELOG.md#0.8.0-dev.3)

- **BREAKING CHANGE**: Fix `SendDirectSignal` failing with `FrameOverflow` for payloads over 8 KiB. Payloads up to the documented 1 MiB limit are now delivered. The signature scheme and wire encoding changed, so direct signals sent between conductors with and without this fix are dropped by the receiver — upgrade both ends. \#5937
- Add `hc export-ts-bindings`, a built-in `hc` subcommand that writes the TypeScript type declarations for the conductor’s admin and app API and signals to a directory (`./bindings` by default, `--out-dir` to choose another). If the directory already exists, its contents are replaced; the command refuses to do so when the directory is the root directory, or the working directory or an ancestor of it. Building `hc` with `--features unstable-countersigning` additionally includes the countersigning app API. \#5214
- Add `AddAgentInfo` to the app interface, allowing apps to add signed agent info to the conductor’s peer store. \#5016
- **BREAKING CHANGE**: `Signal::AppDirect`, delivered to an app when another agent sends it a direct signal via `SendDirectSignal`, now includes the sending agent’s public key as `from_agent`. \#5938
- **BREAKING CHANGE**: Errors for zome calls against a cell that is not running now state why. `ConductorError::CellDisabled` is replaced by `ConductorError::CellNotRunning(cell_id, reason)`, where the reason distinguishes an app that is disabled, awaiting membrane proofs, restoring its source chains, or permanently unrecoverable, from a disabled clone cell or a cell that has not finished starting.

## [holochain\_cascade-0.8.0-dev.3](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_conductor\_config-0.8.0-dev.3](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_test\_wasm\_common-0.8.0-dev.2](crates/holochain_test_wasm_common/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_wasm\_test\_utils-0.8.0-dev.3](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_websocket-0.8.0-dev.3](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.3)

## [hdk-0.8.0-dev.2](crates/hdk/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_p2p-0.8.0-dev.3](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.3)

## [hdi-0.9.0-dev.2](crates/hdi/CHANGELOG.md#0.9.0-dev.2)

## [holochain\_state-0.8.0-dev.3](crates/holochain_state/CHANGELOG.md#0.8.0-dev.3)

## [hdk\_derive-0.8.0-dev.2](crates/hdk_derive/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_data-0.8.0-dev.3](crates/holochain_data/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_conductor\_api-0.8.0-dev.3](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_keystore-0.8.0-dev.3](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_state\_types-0.8.0-dev.2](crates/holochain_state_types/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_types-0.8.0-dev.3](crates/holochain_types/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_zome\_types-0.8.0-dev.2](crates/holochain_zome_types/CHANGELOG.md#0.8.0-dev.2)

## [mr\_bundle-0.8.0-dev.2](crates/mr_bundle/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_integrity\_types-0.8.0-dev.2](crates/holochain_integrity_types/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_nonce-0.8.0-dev.2](crates/holochain_nonce/CHANGELOG.md#0.8.0-dev.2)

## [holo\_hash-0.8.0-dev.2](crates/holo_hash/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_timestamp-0.8.0-dev.2](crates/holochain_timestamp/CHANGELOG.md#0.8.0-dev.2)

# 20260817.005712

## [hcterm-0.8.0-dev.2](crates/hcterm/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_cli-0.8.0-dev.2](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_cli\_bundle-0.8.0-dev.2](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_cli\_client-0.8.0-dev.2](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_cli\_sandbox-0.8.0-dev.2](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_client-0.10.0-dev.2](crates/holochain_client/CHANGELOG.md#0.10.0-dev.2)

## [holochain-0.8.0-dev.2](crates/holochain/CHANGELOG.md#0.8.0-dev.2)

- Add the source-chain restore workflow and allow installing an app with `InstallAppPayload::restore_from_dht: true`. Doing so skips genesis and reconstructs each cell’s chain from the DHT instead, letting an existing agent key resume authoring on a new node. The app sits in `AppStatus::AwaitingRestore` until every cell restores, then requires `enable_app` like a normal install. A validated `ChainIntegrityWarrant` against the agent moves the app to the terminal `AppStatus::Unrecoverable(cell_id, reason)` instead. There is no repair path if an app is marked as `AppStatus::Unrecoverable`, it can only be uninstalled. See `docs/design/source_chain_restore.md`. \#5800
- Add an opt-in `ts_rs` cargo feature, disabled by default, that generates TypeScript type declarations for the conductor’s admin and app API request/response types and for the signals the conductor emits. The generated declarations also cover the countersigning session app API, the `DumpState` admin call’s JSON result, and the zome call return types `Link` and `AgentActivity`. \#5930

## [holochain\_cascade-0.8.0-dev.2](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_conductor\_config-0.8.0-dev.2](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_test\_wasm\_common-0.8.0-dev.1](crates/holochain_test_wasm_common/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_wasm\_test\_utils-0.8.0-dev.2](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_websocket-0.8.0-dev.2](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.2)

## [hdk-0.8.0-dev.1](crates/hdk/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_p2p-0.8.0-dev.2](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.2)

## [hdi-0.9.0-dev.1](crates/hdi/CHANGELOG.md#0.9.0-dev.1)

## [holochain\_state-0.8.0-dev.2](crates/holochain_state/CHANGELOG.md#0.8.0-dev.2)

## [hdk\_derive-0.8.0-dev.1](crates/hdk_derive/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_data-0.8.0-dev.2](crates/holochain_data/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_conductor\_api-0.8.0-dev.2](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_keystore-0.8.0-dev.2](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_state\_types-0.8.0-dev.1](crates/holochain_state_types/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_types-0.8.0-dev.2](crates/holochain_types/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_zome\_types-0.8.0-dev.1](crates/holochain_zome_types/CHANGELOG.md#0.8.0-dev.1)

## [mr\_bundle-0.8.0-dev.1](crates/mr_bundle/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_integrity\_types-0.8.0-dev.1](crates/holochain_integrity_types/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_nonce-0.8.0-dev.1](crates/holochain_nonce/CHANGELOG.md#0.8.0-dev.1)

## [holo\_hash-0.8.0-dev.1](crates/holo_hash/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_timestamp-0.8.0-dev.1](crates/holochain_timestamp/CHANGELOG.md#0.8.0-dev.1)

# 20260810.011815

## [hcterm-0.8.0-dev.1](crates/hcterm/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_cli-0.8.0-dev.1](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_cli\_bundle-0.8.0-dev.1](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_cli\_client-0.8.0-dev.1](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_cli\_sandbox-0.8.0-dev.1](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_client-0.10.0-dev.1](crates/holochain_client/CHANGELOG.md#0.10.0-dev.1)

## [holochain-0.8.0-dev.1](crates/holochain/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_cascade-0.8.0-dev.1](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_conductor\_config-0.8.0-dev.1](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_metrics-0.8.0-dev.1](crates/holochain_metrics/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_wasm\_test\_utils-0.8.0-dev.1](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_websocket-0.8.0-dev.1](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_p2p-0.8.0-dev.1](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_state-0.8.0-dev.1](crates/holochain_state/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_data-0.8.0-dev.1](crates/holochain_data/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_conductor\_api-0.8.0-dev.1](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_keystore-0.8.0-dev.1](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_types-0.8.0-dev.1](crates/holochain_types/CHANGELOG.md#0.8.0-dev.1)

# 20260803.022130

## [hcterm-0.8.0-dev.0](crates/hcterm/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_cli-0.8.0-dev.0](crates/holochain_cli/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_cli\_bundle-0.8.0-dev.0](crates/holochain_cli_bundle/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_cli\_client-0.8.0-dev.0](crates/holochain_cli_client/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_cli\_sandbox-0.8.0-dev.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_client-0.10.0-dev.0](crates/holochain_client/CHANGELOG.md#0.10.0-dev.0)

## [holochain-0.8.0-dev.0](crates/holochain/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_cascade-0.8.0-dev.0](crates/holochain_cascade/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_conductor\_config-0.8.0-dev.0](crates/holochain_conductor_config/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_metrics-0.8.0-dev.0](crates/holochain_metrics/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_test\_wasm\_common-0.8.0-dev.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_wasm\_test\_utils-0.8.0-dev.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_websocket-0.8.0-dev.0](crates/holochain_websocket/CHANGELOG.md#0.8.0-dev.0)

## [hdk-0.8.0-dev.0](crates/hdk/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_p2p-0.8.0-dev.0](crates/holochain_p2p/CHANGELOG.md#0.8.0-dev.0)

## [hdi-0.9.0-dev.0](crates/hdi/CHANGELOG.md#0.9.0-dev.0)

## [holochain\_state-0.8.0-dev.0](crates/holochain_state/CHANGELOG.md#0.8.0-dev.0)

## [hdk\_derive-0.8.0-dev.0](crates/hdk_derive/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_data-0.8.0-dev.0](crates/holochain_data/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_conductor\_api-0.8.0-dev.0](crates/holochain_conductor_api/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_keystore-0.8.0-dev.0](crates/holochain_keystore/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_state\_types-0.8.0-dev.0](crates/holochain_state_types/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_types-0.8.0-dev.0](crates/holochain_types/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_trace-0.8.0-dev.0](crates/holochain_trace/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_zome\_types-0.8.0-dev.0](crates/holochain_zome_types/CHANGELOG.md#0.8.0-dev.0)

## [mr\_bundle-0.8.0-dev.0](crates/mr_bundle/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_integrity\_types-0.8.0-dev.0](crates/holochain_integrity_types/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_nonce-0.8.0-dev.0](crates/holochain_nonce/CHANGELOG.md#0.8.0-dev.0)

## [holo\_hash-0.8.0-dev.0](crates/holo_hash/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_secure\_primitive-0.8.0-dev.0](crates/holochain_secure_primitive/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_timestamp-0.8.0-dev.0](crates/holochain_timestamp/CHANGELOG.md#0.8.0-dev.0)

## [fixt-0.8.0-dev.0](crates/fixt/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_util-0.8.0-dev.0](crates/holochain_util/CHANGELOG.md#0.8.0-dev.0)

# 20260730.150702

## [hcterm-0.7.0](crates/hcterm/CHANGELOG.md#0.7.0)

## [holochain\_cli-0.7.0](crates/holochain_cli/CHANGELOG.md#0.7.0)

## [holochain\_cli\_bundle-0.7.0](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0)

## [holochain\_cli\_client-0.7.0](crates/holochain_cli_client/CHANGELOG.md#0.7.0)

## [holochain\_cli\_sandbox-0.7.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0)

## [holochain\_client-0.9.0](crates/holochain_client/CHANGELOG.md#0.9.0)

## [holochain-0.7.0](crates/holochain/CHANGELOG.md#0.7.0)

## [holochain\_cascade-0.7.0](crates/holochain_cascade/CHANGELOG.md#0.7.0)

## [holochain\_conductor\_config-0.7.0](crates/holochain_conductor_config/CHANGELOG.md#0.7.0)

## [holochain\_metrics-0.7.0](crates/holochain_metrics/CHANGELOG.md#0.7.0)

## [holochain\_test\_wasm\_common-0.7.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0)

## [holochain\_wasm\_test\_utils-0.7.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0)

## [holochain\_websocket-0.7.0](crates/holochain_websocket/CHANGELOG.md#0.7.0)

## [hdk-0.7.0](crates/hdk/CHANGELOG.md#0.7.0)

## [holochain\_p2p-0.7.0](crates/holochain_p2p/CHANGELOG.md#0.7.0)

## [hdi-0.8.0](crates/hdi/CHANGELOG.md#0.8.0)

## [holochain\_state-0.7.0](crates/holochain_state/CHANGELOG.md#0.7.0)

## [hdk\_derive-0.7.0](crates/hdk_derive/CHANGELOG.md#0.7.0)

## [holochain\_data-0.7.0](crates/holochain_data/CHANGELOG.md#0.7.0)

## [holochain\_conductor\_api-0.7.0](crates/holochain_conductor_api/CHANGELOG.md#0.7.0)

## [holochain\_keystore-0.7.0](crates/holochain_keystore/CHANGELOG.md#0.7.0)

## [holochain\_state\_types-0.7.0](crates/holochain_state_types/CHANGELOG.md#0.7.0)

## [holochain\_types-0.7.0](crates/holochain_types/CHANGELOG.md#0.7.0)

## [holochain\_trace-0.7.0](crates/holochain_trace/CHANGELOG.md#0.7.0)

## [holochain\_zome\_types-0.7.0](crates/holochain_zome_types/CHANGELOG.md#0.7.0)

## [mr\_bundle-0.7.0](crates/mr_bundle/CHANGELOG.md#0.7.0)

## [holochain\_integrity\_types-0.7.0](crates/holochain_integrity_types/CHANGELOG.md#0.7.0)

## [holochain\_nonce-0.7.0](crates/holochain_nonce/CHANGELOG.md#0.7.0)

## [holo\_hash-0.7.0](crates/holo_hash/CHANGELOG.md#0.7.0)

## [holochain\_secure\_primitive-0.7.0](crates/holochain_secure_primitive/CHANGELOG.md#0.7.0)

## [holochain\_timestamp-0.7.0](crates/holochain_timestamp/CHANGELOG.md#0.7.0)

## [fixt-0.7.0](crates/fixt/CHANGELOG.md#0.7.0)

## [holochain\_util-0.7.0](crates/holochain_util/CHANGELOG.md#0.7.0)

# 20260729.163910

## [hcterm-0.7.0-rc.5](crates/hcterm/CHANGELOG.md#0.7.0-rc.5)

## [holochain\_cli-0.7.0-rc.5](crates/holochain_cli/CHANGELOG.md#0.7.0-rc.5)

## [holochain\_cli\_bundle-0.7.0-rc.4](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_cli\_client-0.7.0-rc.5](crates/holochain_cli_client/CHANGELOG.md#0.7.0-rc.5)

## [holochain\_cli\_sandbox-0.7.0-rc.5](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-rc.5)

## [holochain\_client-0.9.0-rc.5](crates/holochain_client/CHANGELOG.md#0.9.0-rc.5)

## [holochain-0.7.0-rc.5](crates/holochain/CHANGELOG.md#0.7.0-rc.5)

- Add `DumpOpTimings` to the admin and app APIs, plus a matching `hc client dump-op-timings` command. It reports, for each DHT op the conductor holds for a DNA, when the op was received, when it was integrated or when its validation was abandoned, whether it was accepted or rejected, and whether this node validated it locally. The request takes a DNA hash: the DHT database is shared by every cell running the same DNA, so the dump covers the whole DHT arc this conductor is currently holding for that DNA rather than the ops of any one agent. On the app API the DNA must be one the calling app runs. Results are paginated with an exclusive cursor over received time and op hash, covering both in-flight and integrated ops. [\#5772](https://github.com/holochain/holochain/issues/5772)

## [holochain\_cascade-0.7.0-rc.5](crates/holochain_cascade/CHANGELOG.md#0.7.0-rc.5)

## [holochain\_conductor\_config-0.7.0-rc.5](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-rc.5)

## [holochain\_test\_wasm\_common-0.7.0-rc.4](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_wasm\_test\_utils-0.7.0-rc.4](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_websocket-0.7.0-rc.4](crates/holochain_websocket/CHANGELOG.md#0.7.0-rc.4)

## [hdk-0.7.0-rc.4](crates/hdk/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_p2p-0.7.0-rc.5](crates/holochain_p2p/CHANGELOG.md#0.7.0-rc.5)

## [hdi-0.8.0-rc.4](crates/hdi/CHANGELOG.md#0.8.0-rc.4)

## [holochain\_state-0.7.0-rc.5](crates/holochain_state/CHANGELOG.md#0.7.0-rc.5)

## [hdk\_derive-0.7.0-rc.3](crates/hdk_derive/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_data-0.7.0-rc.5](crates/holochain_data/CHANGELOG.md#0.7.0-rc.5)

## [holochain\_conductor\_api-0.7.0-rc.5](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-rc.5)

## [holochain\_keystore-0.7.0-rc.3](crates/holochain_keystore/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_state\_types-0.7.0-rc.4](crates/holochain_state_types/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_types-0.7.0-rc.4](crates/holochain_types/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_zome\_types-0.7.0-rc.3](crates/holochain_zome_types/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_integrity\_types-0.7.0-rc.3](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-rc.3)

## [holo\_hash-0.7.0-rc.2](crates/holo_hash/CHANGELOG.md#0.7.0-rc.2)

# 20260727.022800

## [hcterm-0.7.0-rc.4](crates/hcterm/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_cli-0.7.0-rc.4](crates/holochain_cli/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_cli\_client-0.7.0-rc.4](crates/holochain_cli_client/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_cli\_sandbox-0.7.0-rc.4](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_client-0.9.0-rc.4](crates/holochain_client/CHANGELOG.md#0.9.0-rc.4)

## [holochain-0.7.0-rc.4](crates/holochain/CHANGELOG.md#0.7.0-rc.4)

- Add exclusive cursor pagination and optional limits to `DumpState` and `DumpFullState`, plus matching `hc client` options. Full-state limits apply globally to integrated and limbo chain ops and warrants, ordered by receipt time and op hash. [\#5774](https://github.com/holochain/holochain/issues/5774)
- **BREAKING CHANGE**: The `holochain::conductor::state` module has been removed. Its public types (`ConductorState`, `ConductorStateTag`, `AppInterfaceId`, and `AppInterfaceConfig`) moved to `holochain_conductor_api::state`. The unused `ConductorState::get_network_compat` method was removed. \#5737

## [holochain\_cascade-0.7.0-rc.4](crates/holochain_cascade/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_conductor\_config-0.7.0-rc.4](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_test\_wasm\_common-0.7.0-rc.3](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-rc.3)

## [hdk-0.7.0-rc.3](crates/hdk/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_p2p-0.7.0-rc.4](crates/holochain_p2p/CHANGELOG.md#0.7.0-rc.4)

## [hdi-0.8.0-rc.3](crates/hdi/CHANGELOG.md#0.8.0-rc.3)

## [holochain\_state-0.7.0-rc.4](crates/holochain_state/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_data-0.7.0-rc.4](crates/holochain_data/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_conductor\_api-0.7.0-rc.4](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-rc.4)

## [holochain\_state\_types-0.7.0-rc.3](crates/holochain_state_types/CHANGELOG.md#0.7.0-rc.3)

# 20260721.103110

## [hcterm-0.7.0-rc.3](crates/hcterm/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_cli-0.7.0-rc.3](crates/holochain_cli/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_cli\_bundle-0.7.0-rc.3](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_cli\_client-0.7.0-rc.3](crates/holochain_cli_client/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_cli\_sandbox-0.7.0-rc.3](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_client-0.9.0-rc.3](crates/holochain_client/CHANGELOG.md#0.9.0-rc.3)

## [holochain-0.7.0-rc.3](crates/holochain/CHANGELOG.md#0.7.0-rc.3)

- **BREAKING CHANGE**: `holochain_types` no longer depends on `holochain_keystore`. The signing/verification extension traits and methods that lived on `holochain_types` types (`SignedActionHashedExt`, `ValidationReceipt::sign`, `WarrantOp::sign`, `ReportEntryFetchedOps::verify`) have moved to new extension traits in `holochain_keystore` (`SignedActionHashedExt`, `ValidationReceiptExt`, `WarrantOpExt`, `ReportEntryFetchedOpsExt`). `holochain_types::prelude` no longer re-exports `holochain_keystore::AgentPubKeyExt`. Downstream code using these methods must import the traits from `holochain_keystore` instead.
- **BREAKING CHANGE** `hdi`’s `FlatOp` sub-types (`OpEntry`, `OpUpdate`, `OpDelete`, `OpRecord`, `OpActivity`, `OpLink`) now carry a `TypedAction<D>` — the action’s `ActionHeader` paired with its exact `ActionData` payload, already known from which variant you matched — instead of the fully generic `Action`. `OpUpdate::original_action_hash()`/`original_entry_hash()` remain as accessor methods (every variant has one). `OpEntry`/`OpRecord`/`OpActivity`/`OpLink` drop the equivalent `original_action_hash`/`original_entry_hash`/link `base_address`/`target_address`/`tag` fields with no replacement method — once you’ve matched the specific variant, read `action.data.<field>` directly. `agent`/`new_key`/`original_key` (the `EntryHash` → `AgentPubKey` conversions) remain as accessor methods on `OpEntry`/`OpRecord`/`OpActivity`. A new `EntryCreationData`/`TypedAction<EntryCreationData>` restores the `Create`-or-`Update` narrowing the removed `EntryCreationAction` used to provide. Integrity zomes’ `validate_*` helper signatures need updating accordingly — see the `hdi::flat_op` module docs.
- Increase the SQLite `busy_timeout` from sqlx’s 5s default to 15s, to reduce spurious “database is locked” errors logged by queue consumer workflows under writer contention.
- **BREAKING CHANGE**: `holochain_zome_types::query::AgentActivity`, the response type of `hdk::chain::get_agent_activity`, is renamed to `AgentActivityStatus`. This resolves a name collision with the unrelated `AgentActivity` `Op` variant struct.
- **BREAKING CHANGE**: `holochain_integrity_types::action::CapAccess` (the `CapGrant.cap_access` column discriminant) is renamed to `CapAccessType`. This resolves a name collision with `holochain_integrity_types::capability::CapAccess`, the data-carrying grant-access type used by `ZomeCallCapGrant`, which keeps the `CapAccess` name. \#5882
- Remove the unused `holochain_zome_types::crdt::CrdtType` placeholder type.
- **BREAKING CHANGE**: `holochain_integrity_types` no longer re-exports its prelude (or `Entry`) at the crate root, and `holochain_zome_types` drops its own crate-root `Action`/`Entry` re-exports. In `holochain_zome_types`, modules that only re-exported `holochain_integrity_types` types (`chain`, `countersigning`, `crdt`, `genesis`, `record`, `trace`) are removed, and modules that previously re-exported their `holochain_integrity_types` counterpart wholesale (`action`, `capability`, `entry`, `entry_def`, `link`, `op`, `warrant`, `x_salsa20_poly1305`, `zome_io`, and others) no longer do so. Code that imported shared types via a module-qualified `holochain_zome_types::<module>::...` or bare `holochain_integrity_types::...` path should import from `holochain_zome_types::prelude` / `holochain_integrity_types::prelude` (or the type’s owning module) instead. `hdi`/`hdk` zome code that only uses `hdi::prelude`/`hdk::prelude` is unaffected.

## [holochain\_cascade-0.7.0-rc.3](crates/holochain_cascade/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_conductor\_config-0.7.0-rc.3](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_test\_wasm\_common-0.7.0-rc.2](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_wasm\_test\_utils-0.7.0-rc.3](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_websocket-0.7.0-rc.3](crates/holochain_websocket/CHANGELOG.md#0.7.0-rc.3)

## [hdk-0.7.0-rc.2](crates/hdk/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_p2p-0.7.0-rc.3](crates/holochain_p2p/CHANGELOG.md#0.7.0-rc.3)

## [hdi-0.8.0-rc.2](crates/hdi/CHANGELOG.md#0.8.0-rc.2)

## [holochain\_state-0.7.0-rc.3](crates/holochain_state/CHANGELOG.md#0.7.0-rc.3)

## [hdk\_derive-0.7.0-rc.2](crates/hdk_derive/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_data-0.7.0-rc.3](crates/holochain_data/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_conductor\_api-0.7.0-rc.3](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_keystore-0.7.0-rc.2](crates/holochain_keystore/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_state\_types-0.7.0-rc.2](crates/holochain_state_types/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_types-0.7.0-rc.3](crates/holochain_types/CHANGELOG.md#0.7.0-rc.3)

## [holochain\_zome\_types-0.7.0-rc.2](crates/holochain_zome_types/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_integrity\_types-0.7.0-rc.2](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-rc.2)

# 20260720.031718

## [hcterm-0.7.0-rc.2](crates/hcterm/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_cli-0.7.0-rc.2](crates/holochain_cli/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_cli\_bundle-0.7.0-rc.2](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_cli\_client-0.7.0-rc.2](crates/holochain_cli_client/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_cli\_sandbox-0.7.0-rc.2](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_client-0.9.0-rc.2](crates/holochain_client/CHANGELOG.md#0.9.0-rc.2)

## [holochain-0.7.0-rc.2](crates/holochain/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_cascade-0.7.0-rc.2](crates/holochain_cascade/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_conductor\_config-0.7.0-rc.2](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_wasm\_test\_utils-0.7.0-rc.2](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_websocket-0.7.0-rc.2](crates/holochain_websocket/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_p2p-0.7.0-rc.2](crates/holochain_p2p/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_state-0.7.0-rc.2](crates/holochain_state/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_data-0.7.0-rc.2](crates/holochain_data/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_conductor\_api-0.7.0-rc.2](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-rc.2)

## [holochain\_types-0.7.0-rc.2](crates/holochain_types/CHANGELOG.md#0.7.0-rc.2)

# 20260716.145843

## [hcterm-0.7.0-rc.1](crates/hcterm/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_cli-0.7.0-rc.1](crates/holochain_cli/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_cli\_bundle-0.7.0-rc.1](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_cli\_client-0.7.0-rc.1](crates/holochain_cli_client/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_cli\_sandbox-0.7.0-rc.1](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_client-0.9.0-rc.1](crates/holochain_client/CHANGELOG.md#0.9.0-rc.1)

## [holochain-0.7.0-rc.1](crates/holochain/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_cascade-0.7.0-rc.1](crates/holochain_cascade/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_conductor\_config-0.7.0-rc.1](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_metrics-0.7.0-rc.1](crates/holochain_metrics/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_test\_wasm\_common-0.7.0-rc.1](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_wasm\_test\_utils-0.7.0-rc.1](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_websocket-0.7.0-rc.1](crates/holochain_websocket/CHANGELOG.md#0.7.0-rc.1)

## [hdk-0.7.0-rc.1](crates/hdk/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_p2p-0.7.0-rc.1](crates/holochain_p2p/CHANGELOG.md#0.7.0-rc.1)

## [hdi-0.8.0-rc.1](crates/hdi/CHANGELOG.md#0.8.0-rc.1)

## [holochain\_state-0.7.0-rc.1](crates/holochain_state/CHANGELOG.md#0.7.0-rc.1)

## [hdk\_derive-0.7.0-rc.1](crates/hdk_derive/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_data-0.7.0-rc.1](crates/holochain_data/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_conductor\_api-0.7.0-rc.1](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_state\_types-0.7.0-rc.1](crates/holochain_state_types/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_types-0.7.0-rc.1](crates/holochain_types/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_keystore-0.7.0-rc.1](crates/holochain_keystore/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_trace-0.7.0-rc.1](crates/holochain_trace/CHANGELOG.md#0.7.0-rc.1)

## [mr\_bundle-0.7.0-rc.1](crates/mr_bundle/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_zome\_types-0.7.0-rc.1](crates/holochain_zome_types/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_integrity\_types-0.7.0-rc.1](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_nonce-0.7.0-rc.1](crates/holochain_nonce/CHANGELOG.md#0.7.0-rc.1)

## [holo\_hash-0.7.0-rc.1](crates/holo_hash/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_secure\_primitive-0.7.0-rc.1](crates/holochain_secure_primitive/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_timestamp-0.7.0-rc.1](crates/holochain_timestamp/CHANGELOG.md#0.7.0-rc.1)

## [fixt-0.7.0-rc.1](crates/fixt/CHANGELOG.md#0.7.0-rc.1)

## [holochain\_util-0.7.0-rc.1](crates/holochain_util/CHANGELOG.md#0.7.0-rc.1)

# 20260715.141229

## [hcterm-0.7.0-rc.0](crates/hcterm/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_cli-0.7.0-rc.0](crates/holochain_cli/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_cli\_bundle-0.7.0-rc.0](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_cli\_client-0.7.0-rc.0](crates/holochain_cli_client/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_cli\_sandbox-0.7.0-rc.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_client-0.9.0-rc.0](crates/holochain_client/CHANGELOG.md#0.9.0-rc.0)

## [holochain-0.7.0-rc.0](crates/holochain/CHANGELOG.md#0.7.0-rc.0)

- **BREAKING CHANGE**: Removed the `transport-iroh` feature flag from `holochain`, `holochain_p2p`, `holochain_cascade`, `holochain_client`, `hc`, `hc_client`, and `hc_sandbox`. The iroh (QUIC) transport is the only network backend and is now compiled in unconditionally rather than gated behind an (on-by-default) optional feature. Downstream crates that built with `default-features = false` and explicitly listed `transport-iroh` must drop it, as the feature no longer exists.
- Made the workspace crates’ feature flags build independently and removed unused dependencies across the workspace, trimming the dependency tree.
- **BREAKING CHANGE** `wire_rows_to_v2_ops` is renamed to `wire_rows_to_ops` now that there is no legacy v1 op form to distinguish it from.
- **BREAKING CHANGE** `build_chain_dht_op_v2` and `build_warrant_dht_op_v2` (in `holochain_p2p`) are renamed to `build_chain_dht_op` and `build_warrant_dht_op` now that there is no legacy v1 op-construction path to distinguish them from.
- Disable `reqwest`’s default features, including `native-tls`, in `holochain_metrics`. We are using `rustls-tls` anyway and `native-tls` requires a non-vendored OpenSSL to be installed. \#5878
- Implemented more graceful handling of invalid or missing `hc` subcommands. Originally the code panicked with an ambiguous “File or directory not found error”. [\#5867](https://github.com/holochain/holochain/pull/5867)
- **BREAKING CHANGE** Remove the legacy per-variant action types now that the v2 `Action` model (`ActionHeader` + `ActionData`) is canonical. The `holochain_integrity_types::action` per-variant structs (`Create`, `Update`, `Delete`, `Dna`, `CreateLink`, `DeleteLink`, `OpenChain`, `CloseChain`, `AgentValidationPkg`, `InitZomesComplete`), the `ActionBuilder`/`ActionBuilderCommon` builder, the `EntryCreationAction`/`NewEntryAction`/`NewEntryActionRef` wrapper enums, and the `rate_limit` module (`RateWeight`/`EntryRateWeight` and the action-weight machinery) are all removed. \#5860
- Holochain gains a new `encryption` feature to control whether its databases are encrypted or not. This replaces the previous `sqlite-encrypted` feature which no longer has any effect.
- **BREAKING CHANGE** Remove the `holochain_sqlite` crate now that persistence has moved to `holochain_data`.
- **BREAKING CHANGE** Databases created by Holochain have been renamed now that the legacy databases are no longer in use.
- **BREAKING CHANGE**: `DnaStorageInfo` (returned by the `StorageInfo` admin call) drops its `authored_data_size`/`authored_data_size_on_disk` and `cache_data_size`/`cache_data_size_on_disk` fields. An agent’s source-chain data now lives in the per-DNA DHT database and is counted in `dht_data_size`/`dht_data_size_on_disk`; the separate cache figure is removed. \#5844

## [holochain\_cascade-0.7.0-rc.0](crates/holochain_cascade/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_conductor\_config-0.7.0-rc.0](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_metrics-0.7.0-rc.0](crates/holochain_metrics/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_test\_wasm\_common-0.7.0-rc.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_wasm\_test\_utils-0.7.0-rc.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_websocket-0.7.0-rc.0](crates/holochain_websocket/CHANGELOG.md#0.7.0-rc.0)

## [hdk-0.7.0-rc.0](crates/hdk/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_p2p-0.7.0-rc.0](crates/holochain_p2p/CHANGELOG.md#0.7.0-rc.0)

## [hdi-0.8.0-rc.0](crates/hdi/CHANGELOG.md#0.8.0-rc.0)

## [holochain\_state-0.7.0-rc.0](crates/holochain_state/CHANGELOG.md#0.7.0-rc.0)

## [hdk\_derive-0.7.0-rc.0](crates/hdk_derive/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_data-0.7.0-rc.0](crates/holochain_data/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_conductor\_api-0.7.0-rc.0](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_state\_types-0.7.0-rc.0](crates/holochain_state_types/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_types-0.7.0-rc.0](crates/holochain_types/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_keystore-0.7.0-rc.0](crates/holochain_keystore/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_trace-0.7.0-rc.0](crates/holochain_trace/CHANGELOG.md#0.7.0-rc.0)

## [mr\_bundle-0.7.0-rc.0](crates/mr_bundle/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_zome\_types-0.7.0-rc.0](crates/holochain_zome_types/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_integrity\_types-0.7.0-rc.0](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_nonce-0.7.0-rc.0](crates/holochain_nonce/CHANGELOG.md#0.7.0-rc.0)

## [holo\_hash-0.7.0-rc.0](crates/holo_hash/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_secure\_primitive-0.7.0-rc.0](crates/holochain_secure_primitive/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_timestamp-0.7.0-rc.0](crates/holochain_timestamp/CHANGELOG.md#0.7.0-rc.0)

## [fixt-0.7.0-rc.0](crates/fixt/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_util-0.7.0-rc.0](crates/holochain_util/CHANGELOG.md#0.7.0-rc.0)

# 20260701.171007

## [hcterm-0.7.0-dev.32](crates/hcterm/CHANGELOG.md#0.7.0-dev.32)

## [holochain\_cli-0.7.0-dev.32](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.32)

## [holochain\_cli\_bundle-0.7.0-dev.31](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.31)

## [holochain\_cli\_client-0.7.0-dev.32](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.32)

## [holochain\_cli\_sandbox-0.7.0-dev.32](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.32)

## [holochain\_client-0.9.0-dev.32](crates/holochain_client/CHANGELOG.md#0.9.0-dev.32)

## [holochain-0.7.0-dev.32](crates/holochain/CHANGELOG.md#0.7.0-dev.32)

- **BREAKING CHANGE** Compiled wasmer modules are now cached in the WASM database (a new `CompiledWasm` table) instead of in a `wasm-cache` directory under the data root. Modules are compiled on demand, persisted as serialized bytes, and rebuilt from those bytes on later loads. The `holochain::conductor::conductor::WASM_CACHE` constant and the on-disk cache directory have been removed. \#5834
- WASM is now loaded on demand. At startup the conductor builds ribosomes only for enabled apps, and loads an app’s ribosomes when it is installed or enabled rather than for every installed cell up front. After a cell completes genesis its compiled modules are evicted from the in-memory cache (to be rebuilt from the stored serialized module on the next zome call), reducing idle memory use. \#5834
- **BREAKING CHANGE** `Conductor::get_dna_definitions` is now `async` and reads DNA definitions from the DNA-definition store rather than from loaded ribosomes. \#5834
- Add the `AppStatusFilter::AwaitingMemproofs` variant so `ListApps` can filter for apps that are awaiting membrane proofs. \#5834
- **BREAKING CHANGE**: Bump Kitsune2 to `0.5.0-dev.6`.
- **BREAKING CHANGE**: Removed the tx5/WebRTC network transport. The iroh (QUIC) transport is now the only supported network backend. The `transport-tx5-backend-go-pion` feature flag is removed from `holochain`, `holochain_p2p`, and `holochain_cascade`.
- **BREAKING CHANGE**: Removed the `signal_url` and `webrtc_config` fields from `NetworkConfig`, which configured the tx5 signaling server and WebRTC peer-connection options. Because `NetworkConfig` rejects unknown fields, conductor config YAML that still sets `signal_url` or `webrtc_config` under `network` will now fail to parse and must be updated.
- **BREAKING CHANGE**: `hc sandbox` no longer offers the `webrtc` network type. Only `mem` and `quic` (iroh) transports remain.
- Removed the `hc_service_check` crate (the `hc-service-check` tool), which checked the health of tx5 network services.

## [holochain\_cascade-0.7.0-dev.32](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.32)

## [holochain\_conductor\_config-0.7.0-dev.31](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.31)

## [holochain\_test\_wasm\_common-0.7.0-dev.21](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_wasm\_test\_utils-0.7.0-dev.32](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.32)

## [holochain\_websocket-0.7.0-dev.31](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.31)

## [hdk-0.7.0-dev.21](crates/hdk/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_p2p-0.7.0-dev.32](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.32)

## [hdi-0.8.0-dev.15](crates/hdi/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_state-0.7.0-dev.32](crates/holochain_state/CHANGELOG.md#0.7.0-dev.32)

## [hdk\_derive-0.7.0-dev.15](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_data-0.7.0-dev.21](crates/holochain_data/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_conductor\_api-0.7.0-dev.31](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.31)

## [holochain\_state\_types-0.7.0-dev.15](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_types-0.7.0-dev.31](crates/holochain_types/CHANGELOG.md#0.7.0-dev.31)

## [holochain\_keystore-0.7.0-dev.20](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_sqlite-0.7.0-dev.24](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.24)

## [holochain\_zome\_types-0.7.0-dev.20](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_integrity\_types-0.7.0-dev.15](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.15)

## [holo\_hash-0.7.0-dev.11](crates/holo_hash/CHANGELOG.md#0.7.0-dev.11)

# 20260629.004342

## [hcterm-0.7.0-dev.31](crates/hcterm/CHANGELOG.md#0.7.0-dev.31)

## [holochain\_cli-0.7.0-dev.31](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.31)

## [holochain\_cli\_bundle-0.7.0-dev.30](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.30)

## [holochain\_cli\_client-0.7.0-dev.31](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.31)

## [holochain\_cli\_sandbox-0.7.0-dev.31](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.31)

## [holochain\_client-0.9.0-dev.31](crates/holochain_client/CHANGELOG.md#0.9.0-dev.31)

## [holochain-0.7.0-dev.31](crates/holochain/CHANGELOG.md#0.7.0-dev.31)

- Fix a queue consumer bug where the integration workflow failed with a transient `database is locked` error due to write contention, and hence had its pending work dropped with no retry.
- Improve the sweettest consistency-check failure report when consistency is not reached.
- **BREAKING CHANGE**: Implement the DNA migration design, adding a new `InitProperties` type to be used in the `init_properties` field on `RoleSettings::Provisioned`. The bytes are opaque to the conductor and stored in the conductor database thus never written to the DHT. They are written during the installation and are intended to seed a freshly migrated chain during `init`. They can only be retrieved from the `init` callback via the `get_init_properties` host function and its HDK wrapper. They are cleared upon a successful init or if the associated app is uninstalled. \#5827
- **BREAKING CHANGE**: Bump Kitsune2 to `0.5.0-dev.4`.
- Use Kitsune2’s new op publish metadata channel to pass through a validation-receipt-required flag. Published ops request a validation receipt from holders, while gossip-fetched ops no longer do. Previously every incoming op was unconditionally marked as requiring a receipt.
- **BREAKING CHANGE**: `get_agent_activity` can now return `ChainStatus::Closed` when an agent’s source-chain head is a `CloseChain` action. `ChainStatus` is sent over the wire in agent-activity responses, so a node returning `Closed` cannot be understood by a pre-feature node. `Closed` ranks above `Valid` but below `Forked`/`Invalid`, so a chain that is also forked or invalid still reports `Forked`/`Invalid`. \#5766
- Fix `get_agent_activity` status-only requests (`ActivityRequest::Status`) which previously always returned `ChainStatus::Empty` instead of the real chain status. \#5766
- **BREAKING CHANGE** Inline zome definitions are no longer embedded in `DnaDef`. The `ZomeDef::Inline` variant now carries an `InlineZomeDef` (an `InlineHash` identifier plus its dependencies) instead of the executable closures. The closures are held on `DnaFile` in a new, non-serialized `inline_zomes` field (constructed via `DnaFile::new_inline`) and executed by a dedicated inline ribosome. WASM zomes are unaffected at the API level; this only changes code that builds inline-zome DNAs directly, such as tests using sweettest. \#5828
- **BREAKING CHANGE** `ZomeDef` no longer uses the custom `untagged` serialization that encoded a Wasm zome as a bare `WasmZome`. Because the `DnaHash` is derived from the serialized integrity zomes, the hash of an otherwise-identical DNA changes with this release. There is no migration path for existing installs of Holochain, and startup errors would be expected if the data state is not cleared. \#5828
- **BREAKING CHANGE** `WasmZome` is renamed to `WasmZomeDef`. \#5828
- **BREAKING CHANGE** `ZomeDef::wasm_hash` (and the `IntegrityZomeDef`/`CoordinatorZomeDef` wrappers) is replaced by `zome_hash`, which returns a `ZomeHash` for both WASM and inline zomes. `DnaDef::get_wasm_zome` now returns `ZomeResult<&WasmZomeDef>`. \#5828
- **BREAKING CHANGE** `InlineZome::uuid` is replaced by `InlineZome::hash`, which returns an `InlineHash` derived from the previous UUID via blake2b. \#5828
- **BREAKING CHANGE** Removed `DnaWithRole::replace_dna`. \#5828
- Add two hash types to `holo_hash`: `InlineHash` (`hash_type::Inline`, prefix `uhCsk`), which identifies an inline zome, and `ZomeHash` (`hash_type::Zome`), which is either a WASM or inline zome hash. \#5828
- Add `DnaDef::replace_coordinators`, which swaps a DNA’s coordinator zomes while preserving install order and rejects a coordinator whose dependency does not point at an existing integrity zome with the new `ZomeError::DanglingZomeDependency`. \#5828
- Restructure the ribosome so that the WASM, inline, and mock backends each implement a common `RibosomeImplT` trait behind a single `Ribosome` type, replacing the previous `RealRibosome`/`RibosomeT` design. This is primarily an internal change but affects custom ribosome implementations and some sweettest internals. \#5828

## [holochain\_cascade-0.7.0-dev.31](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.31)

## [holochain\_conductor\_config-0.7.0-dev.30](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.30)

## [holochain\_test\_wasm\_common-0.7.0-dev.20](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_wasm\_test\_utils-0.7.0-dev.31](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.31)

## [holochain\_websocket-0.7.0-dev.30](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.30)

## [hdk-0.7.0-dev.20](crates/hdk/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_p2p-0.7.0-dev.31](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.31)

## [hdi-0.8.0-dev.14](crates/hdi/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_state-0.7.0-dev.31](crates/holochain_state/CHANGELOG.md#0.7.0-dev.31)

## [hdk\_derive-0.7.0-dev.14](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_data-0.7.0-dev.20](crates/holochain_data/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_conductor\_api-0.7.0-dev.30](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.30)

## [holochain\_state\_types-0.7.0-dev.14](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_types-0.7.0-dev.30](crates/holochain_types/CHANGELOG.md#0.7.0-dev.30)

## [holochain\_keystore-0.7.0-dev.19](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_sqlite-0.7.0-dev.23](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.23)

## [holochain\_zome\_types-0.7.0-dev.19](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_integrity\_types-0.7.0-dev.14](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.14)

## [holo\_hash-0.7.0-dev.10](crates/holo_hash/CHANGELOG.md#0.7.0-dev.10)

# 20260622.004637

## [hcterm-0.7.0-dev.30](crates/hcterm/CHANGELOG.md#0.7.0-dev.30)

## [holochain\_cli-0.7.0-dev.30](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.30)

## [holochain\_cli\_bundle-0.7.0-dev.29](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.29)

## [holochain\_cli\_client-0.7.0-dev.30](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.30)

## [holochain\_cli\_sandbox-0.7.0-dev.30](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.30)

## [holochain\_client-0.9.0-dev.30](crates/holochain_client/CHANGELOG.md#0.9.0-dev.30)

## [holochain-0.7.0-dev.30](crates/holochain/CHANGELOG.md#0.7.0-dev.30)

## [holochain\_cascade-0.7.0-dev.30](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.30)

## [holochain\_conductor\_config-0.7.0-dev.29](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.29)

## [holochain\_wasm\_test\_utils-0.7.0-dev.30](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.30)

## [holochain\_websocket-0.7.0-dev.29](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.29)

## [holochain\_p2p-0.7.0-dev.30](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.30)

## [holochain\_state-0.7.0-dev.30](crates/holochain_state/CHANGELOG.md#0.7.0-dev.30)

## [holochain\_data-0.7.0-dev.19](crates/holochain_data/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_conductor\_api-0.7.0-dev.29](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.29)

## [holochain\_types-0.7.0-dev.29](crates/holochain_types/CHANGELOG.md#0.7.0-dev.29)

# 20260615.004823

## [hcterm-0.7.0-dev.29](crates/hcterm/CHANGELOG.md#0.7.0-dev.29)

## [holochain\_cli-0.7.0-dev.29](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.29)

## [holochain\_cli\_bundle-0.7.0-dev.28](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.28)

## [holochain\_cli\_client-0.7.0-dev.29](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.29)

## [holochain\_cli\_sandbox-0.7.0-dev.29](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.29)

## [holochain\_client-0.9.0-dev.29](crates/holochain_client/CHANGELOG.md#0.9.0-dev.29)

## [holochain-0.7.0-dev.29](crates/holochain/CHANGELOG.md#0.7.0-dev.29)

## [holochain\_cascade-0.7.0-dev.29](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.29)

## [holochain\_conductor\_config-0.7.0-dev.28](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.28)

## [holochain\_wasm\_test\_utils-0.7.0-dev.29](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.29)

## [holochain\_websocket-0.7.0-dev.28](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.28)

## [holochain\_p2p-0.7.0-dev.29](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.29)

## [holochain\_state-0.7.0-dev.29](crates/holochain_state/CHANGELOG.md#0.7.0-dev.29)

## [holochain\_data-0.7.0-dev.18](crates/holochain_data/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_conductor\_api-0.7.0-dev.28](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.28)

## [holochain\_types-0.7.0-dev.28](crates/holochain_types/CHANGELOG.md#0.7.0-dev.28)

# 20260608.004529

## [hcterm-0.7.0-dev.28](crates/hcterm/CHANGELOG.md#0.7.0-dev.28)

## [holochain\_cli-0.7.0-dev.28](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.28)

## [holochain\_cli\_bundle-0.7.0-dev.27](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.27)

## [holochain\_cli\_client-0.7.0-dev.28](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.28)

## [holochain\_cli\_sandbox-0.7.0-dev.28](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.28)

## [holochain\_client-0.9.0-dev.28](crates/holochain_client/CHANGELOG.md#0.9.0-dev.28)

## [holochain-0.7.0-dev.28](crates/holochain/CHANGELOG.md#0.7.0-dev.28)

- Make Sweettest documentation available on docs.rs.

## [holochain\_cascade-0.7.0-dev.28](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.28)

## [holochain\_conductor\_config-0.7.0-dev.27](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.27)

## [holochain\_wasm\_test\_utils-0.7.0-dev.28](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.28)

## [holochain\_websocket-0.7.0-dev.27](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.27)

## [holochain\_p2p-0.7.0-dev.28](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.28)

## [holochain\_state-0.7.0-dev.28](crates/holochain_state/CHANGELOG.md#0.7.0-dev.28)

## [holochain\_data-0.7.0-dev.17](crates/holochain_data/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_conductor\_api-0.7.0-dev.27](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.27)

## [holochain\_types-0.7.0-dev.27](crates/holochain_types/CHANGELOG.md#0.7.0-dev.27)

# 20260601.004429

## [hcterm-0.7.0-dev.27](crates/hcterm/CHANGELOG.md#0.7.0-dev.27)

## [holochain\_cli-0.7.0-dev.27](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.27)

## [holochain\_cli\_bundle-0.7.0-dev.26](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.26)

## [holochain\_cli\_client-0.7.0-dev.27](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.27)

## [holochain\_cli\_sandbox-0.7.0-dev.27](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.27)

## [holochain\_client-0.9.0-dev.27](crates/holochain_client/CHANGELOG.md#0.9.0-dev.27)

## [holochain-0.7.0-dev.27](crates/holochain/CHANGELOG.md#0.7.0-dev.27)

- Serve Kitsune2 gossip op-store reads — op hashes, op data, presence checks, and the slice-hash cache — from the new `holochain_data` DHT store instead of the legacy databases. Warrant storage is split into shared `Warrant` content plus `LimboWarrantOp`/`WarrantOp` metadata tables, mirroring the action/chain-op split. The `Warrant` table also persists the `InvalidChainOp` rejection reason in a queryable `reason` column (denormalized from the proof), completing the persistence the reason feature intended. \#5731

## [holochain\_cascade-0.7.0-dev.27](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.27)

## [holochain\_conductor\_config-0.7.0-dev.26](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.26)

## [holochain\_test\_wasm\_common-0.7.0-dev.19](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_wasm\_test\_utils-0.7.0-dev.27](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.27)

## [holochain\_websocket-0.7.0-dev.26](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.26)

## [hdk-0.7.0-dev.19](crates/hdk/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_p2p-0.7.0-dev.27](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.27)

## [holochain\_state-0.7.0-dev.27](crates/holochain_state/CHANGELOG.md#0.7.0-dev.27)

## [holochain\_data-0.7.0-dev.16](crates/holochain_data/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_conductor\_api-0.7.0-dev.26](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.26)

## [holochain\_types-0.7.0-dev.26](crates/holochain_types/CHANGELOG.md#0.7.0-dev.26)

## [holochain\_keystore-0.7.0-dev.18](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_sqlite-0.7.0-dev.22](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.22)

## [holochain\_zome\_types-0.7.0-dev.18](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.18)

# 20260525.004052

## [hcterm-0.7.0-dev.26](crates/hcterm/CHANGELOG.md#0.7.0-dev.26)

## [holochain\_cli-0.7.0-dev.26](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.26)

## [holochain\_cli\_bundle-0.7.0-dev.25](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.25)

## [holochain\_cli\_client-0.7.0-dev.26](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.26)

## [holochain\_cli\_sandbox-0.7.0-dev.26](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.26)

## [holochain\_client-0.9.0-dev.26](crates/holochain_client/CHANGELOG.md#0.9.0-dev.26)

## [holochain-0.7.0-dev.26](crates/holochain/CHANGELOG.md#0.7.0-dev.26)

- Mirror DHT-database writes from workflows and cell into the new `holochain_data` DHT store (parallel-write DHT slice).
- Remove the `isotest` dependency from `holochain_types` and `holochain_cascade`. In `holochain_types::test_utils::chain`, the conversions between `TestChainHash` and `ActionHash` are now plain `From` impls; out-of-tree test code should use `TestChainHash::from(&action_hash)` instead of `TestChainHash::test(&action_hash)`.

## [holochain\_cascade-0.7.0-dev.26](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.26)

## [holochain\_conductor\_config-0.7.0-dev.25](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.25)

## [holochain\_test\_wasm\_common-0.7.0-dev.18](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_wasm\_test\_utils-0.7.0-dev.26](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.26)

## [holochain\_websocket-0.7.0-dev.25](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.25)

## [hdk-0.7.0-dev.18](crates/hdk/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_p2p-0.7.0-dev.26](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.26)

## [hdi-0.8.0-dev.13](crates/hdi/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_state-0.7.0-dev.26](crates/holochain_state/CHANGELOG.md#0.7.0-dev.26)

## [hdk\_derive-0.7.0-dev.13](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_data-0.7.0-dev.15](crates/holochain_data/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_conductor\_api-0.7.0-dev.25](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.25)

## [holochain\_state\_types-0.7.0-dev.13](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_types-0.7.0-dev.25](crates/holochain_types/CHANGELOG.md#0.7.0-dev.25)

## [holochain\_keystore-0.7.0-dev.17](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_sqlite-0.7.0-dev.21](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_zome\_types-0.7.0-dev.17](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_integrity\_types-0.7.0-dev.13](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.13)

# 20260518.003858

## [hcterm-0.7.0-dev.25](crates/hcterm/CHANGELOG.md#0.7.0-dev.25)

## [holochain\_cli-0.7.0-dev.25](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.25)

## [holochain\_cli\_bundle-0.7.0-dev.24](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.24)

## [holochain\_cli\_client-0.7.0-dev.25](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.25)

## [holochain\_cli\_sandbox-0.7.0-dev.25](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.25)

## [holochain\_client-0.9.0-dev.25](crates/holochain_client/CHANGELOG.md#0.9.0-dev.25)

## [holochain-0.7.0-dev.25](crates/holochain/CHANGELOG.md#0.7.0-dev.25)

## [holochain\_cascade-0.7.0-dev.25](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.25)

## [holochain\_conductor\_config-0.7.0-dev.24](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.24)

## [holochain\_test\_wasm\_common-0.7.0-dev.17](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_wasm\_test\_utils-0.7.0-dev.25](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.25)

## [holochain\_websocket-0.7.0-dev.24](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.24)

## [hdk-0.7.0-dev.17](crates/hdk/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_p2p-0.7.0-dev.25](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.25)

## [hdi-0.8.0-dev.12](crates/hdi/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_state-0.7.0-dev.25](crates/holochain_state/CHANGELOG.md#0.7.0-dev.25)

## [hdk\_derive-0.7.0-dev.12](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_data-0.7.0-dev.14](crates/holochain_data/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_conductor\_api-0.7.0-dev.24](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.24)

## [holochain\_state\_types-0.7.0-dev.12](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_types-0.7.0-dev.24](crates/holochain_types/CHANGELOG.md#0.7.0-dev.24)

## [holochain\_keystore-0.7.0-dev.16](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_sqlite-0.7.0-dev.20](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_zome\_types-0.7.0-dev.16](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_integrity\_types-0.7.0-dev.12](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.12)

# 20260511.004219

## [hcterm-0.7.0-dev.24](crates/hcterm/CHANGELOG.md#0.7.0-dev.24)

## [holochain\_cli-0.7.0-dev.24](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.24)

## [holochain\_cli\_bundle-0.7.0-dev.23](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.23)

## [holochain\_cli\_client-0.7.0-dev.24](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.24)

## [holochain\_cli\_sandbox-0.7.0-dev.24](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.24)

## [holochain\_client-0.9.0-dev.24](crates/holochain_client/CHANGELOG.md#0.9.0-dev.24)

## [holochain-0.7.0-dev.24](crates/holochain/CHANGELOG.md#0.7.0-dev.24)

- **BREAKING CHANGE** switch peer metadata store from using the database from `holochain_sqlite` to using the new one defined in `holochain_state`. There is no migration path for existing installs of Holochain, and startup errors would be expected if the data state is not cleared. \#5748
- Add peer metadata store in `holochain_state` that wraps the database added in `holochain_data`. \#5748
- Remove the custom `ConductorStoreError` and `ConductorStoreResult` from `holochain_state`, use the `StateQueryError` and `StateQueryResult` instead.
- Switch from `serde_yaml` to `yaml_serde`, to stay with the actively supported fork of the now deprecated library.

## [holochain\_cascade-0.7.0-dev.24](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.24)

## [holochain\_conductor\_config-0.7.0-dev.23](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.23)

## [holochain\_test\_wasm\_common-0.7.0-dev.16](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_wasm\_test\_utils-0.7.0-dev.24](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.24)

## [holochain\_websocket-0.7.0-dev.23](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.23)

## [hdk-0.7.0-dev.16](crates/hdk/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_p2p-0.7.0-dev.24](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.24)

## [holochain\_state-0.7.0-dev.24](crates/holochain_state/CHANGELOG.md#0.7.0-dev.24)

## [holochain\_data-0.7.0-dev.13](crates/holochain_data/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_conductor\_api-0.7.0-dev.23](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.23)

## [holochain\_types-0.7.0-dev.23](crates/holochain_types/CHANGELOG.md#0.7.0-dev.23)

## [holochain\_keystore-0.7.0-dev.15](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_sqlite-0.7.0-dev.19](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.19)

## [mr\_bundle-0.7.0-dev.2](crates/mr_bundle/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_zome\_types-0.7.0-dev.15](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.15)

# 20260504.004108

## [hcterm-0.7.0-dev.23](crates/hcterm/CHANGELOG.md#0.7.0-dev.23)

## [holochain\_cli-0.7.0-dev.23](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.23)

## [holochain\_cli\_bundle-0.7.0-dev.22](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.22)

## [holochain\_cli\_client-0.7.0-dev.23](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.23)

## [holochain\_cli\_sandbox-0.7.0-dev.23](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.23)

## [holochain\_client-0.9.0-dev.23](crates/holochain_client/CHANGELOG.md#0.9.0-dev.23)

## [holochain-0.7.0-dev.23](crates/holochain/CHANGELOG.md#0.7.0-dev.23)

- Added the per-DNA DHT v2 database schema and skeleton read/write API surface in `holochain_data`, with transitional DHT v2 domain types exposed across the Holochain type crates (`holochain_integrity_types`, `holochain_zome_types`, `holochain_types`). \#5743
- **BREAKING CHANGE** Switch from WAMR to Wasmi as the interpreter backend. This is a temporary change and Wasmi will also be replaced. Please do not use it.
- **BREAKING CHANGE** Upgrade Wasmer from version 6 to 7, Kitsune2 from 0.4.x to 0.5.x, holochain\_serialized\_bytes to 0.0.57, Lair from 0.6.x to 0.7.x
- **BREAKING CHANGE** Rename feature flags for Wasmer. The `wasmer_sys` feature flag is now `wasmer-sys-cranelift`. There is an additional `wasmer-sys-llvm` option. The `wasmer_wamr` feature flag is replaced by a roughly equivalent `wasmer-wasmi` feature flag which has fewer build-time requirements. The two control flags for wasmer have been renamed too, so `error_as_host` has become `error-as-host` and `wasmer_debug_memory` has become `wasmer-debug-memory`.
- It’s no longer the case that the Wasmer backends are disallowed from being enabled together. You must enable at least one but if you build with multiple enabled, then the conductor will pick one at runtime. You can also configure which one to pick with the new `wasm_backend` conductor configuration option. It accepts `"cranelift"`, `"LLVM"` or `"wasmi"`.

## [holochain\_cascade-0.7.0-dev.23](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.23)

## [holochain\_conductor\_config-0.7.0-dev.22](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.22)

## [holochain\_test\_wasm\_common-0.7.0-dev.15](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_wasm\_test\_utils-0.7.0-dev.23](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.23)

## [holochain\_websocket-0.7.0-dev.22](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.22)

## [hdk-0.7.0-dev.15](crates/hdk/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_p2p-0.7.0-dev.23](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.23)

## [hdi-0.8.0-dev.11](crates/hdi/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_state-0.7.0-dev.23](crates/holochain_state/CHANGELOG.md#0.7.0-dev.23)

## [hdk\_derive-0.7.0-dev.11](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_data-0.7.0-dev.12](crates/holochain_data/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_conductor\_api-0.7.0-dev.22](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.22)

## [holochain\_state\_types-0.7.0-dev.11](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_types-0.7.0-dev.22](crates/holochain_types/CHANGELOG.md#0.7.0-dev.22)

## [holochain\_keystore-0.7.0-dev.14](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_sqlite-0.7.0-dev.18](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_zome\_types-0.7.0-dev.14](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_integrity\_types-0.7.0-dev.11](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_nonce-0.7.0-dev.2](crates/holochain_nonce/CHANGELOG.md#0.7.0-dev.2)

## [holo\_hash-0.7.0-dev.9](crates/holo_hash/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_timestamp-0.7.0-dev.1](crates/holochain_timestamp/CHANGELOG.md#0.7.0-dev.1)

## [fixt-0.7.0-dev.1](crates/fixt/CHANGELOG.md#0.7.0-dev.1)

# 20260427.003100

## [hcterm-0.7.0-dev.22](crates/hcterm/CHANGELOG.md#0.7.0-dev.22)

## [holochain\_cli-0.7.0-dev.22](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.22)

## [holochain\_cli\_bundle-0.7.0-dev.21](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_cli\_client-0.7.0-dev.22](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.22)

## [holochain\_cli\_sandbox-0.7.0-dev.22](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.22)

## [holochain\_client-0.9.0-dev.22](crates/holochain_client/CHANGELOG.md#0.9.0-dev.22)

## [holochain-0.7.0-dev.22](crates/holochain/CHANGELOG.md#0.7.0-dev.22)

- **BREAKING CHANGE** switch from `holochain_sqlite`/`holochain_state` for the conductor database, to the new store defined by `holochain_data`. There is no migration path for existing installs of Holochain, and startup errors would be expected if the data state is not cleared.

## [holochain\_cascade-0.7.0-dev.22](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.22)

## [holochain\_conductor\_config-0.7.0-dev.21](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_test\_wasm\_common-0.7.0-dev.14](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_wasm\_test\_utils-0.7.0-dev.22](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.22)

## [holochain\_websocket-0.7.0-dev.21](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.21)

## [hdk-0.7.0-dev.14](crates/hdk/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_p2p-0.7.0-dev.22](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.22)

## [holochain\_state-0.7.0-dev.22](crates/holochain_state/CHANGELOG.md#0.7.0-dev.22)

## [holochain\_data-0.7.0-dev.11](crates/holochain_data/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_conductor\_api-0.7.0-dev.21](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_types-0.7.0-dev.21](crates/holochain_types/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_keystore-0.7.0-dev.13](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_sqlite-0.7.0-dev.17](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_zome\_types-0.7.0-dev.13](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.13)

# 20260420.002833

## [hcterm-0.7.0-dev.21](crates/hcterm/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_cli-0.7.0-dev.21](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_cli\_bundle-0.7.0-dev.20](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_cli\_client-0.7.0-dev.21](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_cli\_sandbox-0.7.0-dev.21](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_client-0.9.0-dev.21](crates/holochain_client/CHANGELOG.md#0.9.0-dev.21)

## [holochain-0.7.0-dev.21](crates/holochain/CHANGELOG.md#0.7.0-dev.21)

- **BREAKING CHANGE** `ChainFilter` is now defined via constructors `take`, `until_hash`, `until_timestamp` instead of composable builder chaining.
- **BREAKING CHANGE** `must_get_agent_activity` error responses have changed:
  - If the ChainFilter has a `LimitConditions::Take(0)`, then the error is now a `CascadeError::InvalidInput`.
- **BREAKING CHANGE** `must_get_agent_activity` responses have changed:
  - Activity results now follow the chain down from the provided `chain_top` hash, any forked actions are excluded.
  - If the filter is `UntilHash` and that hash is not found the response is `MustGetAgentActivityResponse::UntilHashMissing`. This includes when the hash is on a dropped fork.
  - If the filter is `UntilHash` with an until hash that has a sequence number greater than that of the ChainFilter `chain_top` action sequence, the response is `MustGetAgentActivityResponse::UntilHashAfterChainHead`.
  - If the filter is `UntilTimestamp` and no action is found with a timestamp less than the provided timestamp and the genesis actions are not found to be after the timestamp, then the response is `MustGetAgentActivityResponse::UntilTimestampIndeterminate`. This is to ensure that responses are always deterministic.
  - If the filter is `UntilTimestamp` with a timestamp greater than the ChainFilter `chain_top` action timestamp, the response is `MustGetAgentActivityResponse::UntilTimestampGreaterThanChainHead`.
  - If the filter is `ToGenesis` and the chain does not reach genesis, the response is `MustGetAgentActivityResponse::IncompleteChain`.
  - If the filter is `Take(n)` and fewer than `n` actions are available and the chain does not reach genesis, the response is `MustGetAgentActivityResponse::IncompleteChain`. Previously this could return `Activity` if no gaps were detected, but completeness cannot be guaranteed without reaching genesis.
- Refactored `must_get_agent_activity` implementation to improve code clarity and correctness. \#5689

## [holochain\_cascade-0.7.0-dev.21](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_conductor\_config-0.7.0-dev.20](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_test\_wasm\_common-0.7.0-dev.13](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_wasm\_test\_utils-0.7.0-dev.21](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_websocket-0.7.0-dev.20](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.20)

## [hdk-0.7.0-dev.13](crates/hdk/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_conductor\_api-0.7.0-dev.20](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_p2p-0.7.0-dev.21](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.21)

## [hdi-0.8.0-dev.10](crates/hdi/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_state-0.7.0-dev.21](crates/holochain_state/CHANGELOG.md#0.7.0-dev.21)

## [hdk\_derive-0.7.0-dev.10](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_data-0.7.0-dev.10](crates/holochain_data/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_state\_types-0.7.0-dev.10](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_types-0.7.0-dev.20](crates/holochain_types/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_keystore-0.7.0-dev.12](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_sqlite-0.7.0-dev.16](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_zome\_types-0.7.0-dev.12](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_integrity\_types-0.7.0-dev.10](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.10)

# 20260413.002758

## [hcterm-0.7.0-dev.20](crates/hcterm/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_cli-0.7.0-dev.20](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_cli\_bundle-0.7.0-dev.19](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_cli\_client-0.7.0-dev.20](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_cli\_sandbox-0.7.0-dev.20](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_client-0.9.0-dev.20](crates/holochain_client/CHANGELOG.md#0.9.0-dev.20)

## [holochain-0.7.0-dev.20](crates/holochain/CHANGELOG.md#0.7.0-dev.20)

- When Holochain attempts to prepare validation receipts but the author of the data has not been recently online, by being present in our peer store, then clear the receipt request and skip attempting to send. The author may request validation receipts again by republishing their content.

## [holochain\_cascade-0.7.0-dev.20](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_conductor\_config-0.7.0-dev.19](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_metrics-0.7.0-dev.6](crates/holochain_metrics/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_wasm\_test\_utils-0.7.0-dev.20](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_websocket-0.7.0-dev.19](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_conductor\_api-0.7.0-dev.19](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_p2p-0.7.0-dev.20](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_state-0.7.0-dev.20](crates/holochain_state/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_data-0.7.0-dev.9](crates/holochain_data/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_types-0.7.0-dev.19](crates/holochain_types/CHANGELOG.md#0.7.0-dev.19)

# 20260406.002553

## [hcterm-0.7.0-dev.19](crates/hcterm/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_cli-0.7.0-dev.19](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_cli\_bundle-0.7.0-dev.18](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_cli\_client-0.7.0-dev.19](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_cli\_sandbox-0.7.0-dev.19](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_client-0.9.0-dev.19](crates/holochain_client/CHANGELOG.md#0.9.0-dev.19)

## [holochain-0.7.0-dev.19](crates/holochain/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_cascade-0.7.0-dev.19](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_conductor\_config-0.7.0-dev.18](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_wasm\_test\_utils-0.7.0-dev.19](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_websocket-0.7.0-dev.18](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_conductor\_api-0.7.0-dev.18](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_p2p-0.7.0-dev.19](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_state-0.7.0-dev.19](crates/holochain_state/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_data-0.7.0-dev.8](crates/holochain_data/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_types-0.7.0-dev.18](crates/holochain_types/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_sqlite-0.7.0-dev.15](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.15)

# 20260330.002514

## [hcterm-0.7.0-dev.18](crates/hcterm/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_cli-0.7.0-dev.18](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_cli\_bundle-0.7.0-dev.17](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_cli\_client-0.7.0-dev.18](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_cli\_sandbox-0.7.0-dev.18](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_client-0.9.0-dev.18](crates/holochain_client/CHANGELOG.md#0.9.0-dev.18)

## [holochain-0.7.0-dev.18](crates/holochain/CHANGELOG.md#0.7.0-dev.18)

- **BREAKING CHANGE:** Split combined auth material into auth material for bootstrap service and auth material for relay service.

## [holochain\_cascade-0.7.0-dev.18](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_conductor\_config-0.7.0-dev.17](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_metrics-0.7.0-dev.5](crates/holochain_metrics/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_test\_wasm\_common-0.7.0-dev.12](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_wasm\_test\_utils-0.7.0-dev.18](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_websocket-0.7.0-dev.17](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.17)

## [hdk-0.7.0-dev.12](crates/hdk/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_conductor\_api-0.7.0-dev.17](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_p2p-0.7.0-dev.18](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.18)

## [hdi-0.8.0-dev.9](crates/hdi/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_state-0.7.0-dev.18](crates/holochain_state/CHANGELOG.md#0.7.0-dev.18)

## [hdk\_derive-0.7.0-dev.9](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_data-0.7.0-dev.7](crates/holochain_data/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_state\_types-0.7.0-dev.9](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_types-0.7.0-dev.17](crates/holochain_types/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_keystore-0.7.0-dev.11](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_sqlite-0.7.0-dev.14](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_zome\_types-0.7.0-dev.11](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_integrity\_types-0.7.0-dev.9](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.9)

## [holo\_hash-0.7.0-dev.8](crates/holo_hash/CHANGELOG.md#0.7.0-dev.8)

# 20260323.002355

## [hcterm-0.7.0-dev.17](crates/hcterm/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_cli-0.7.0-dev.17](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_cli\_bundle-0.7.0-dev.16](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_cli\_client-0.7.0-dev.17](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_cli\_sandbox-0.7.0-dev.17](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_client-0.9.0-dev.17](crates/holochain_client/CHANGELOG.md#0.9.0-dev.17)

## [holochain-0.7.0-dev.17](crates/holochain/CHANGELOG.md#0.7.0-dev.17)

- All influxive metrics modes now automatically stamp a `host` tag on every emitted metric, defaulting to the OS hostname. Override with the `HOLOCHAIN_INFLUXIVE_HOST_TAG` environment variable. \#5686
- Fix an issue with the Holochain configuration schema generation which caused a panic. This is now properly tested to prevent regressions. \#5683

## [holochain\_cascade-0.7.0-dev.17](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_conductor\_config-0.7.0-dev.16](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_metrics-0.7.0-dev.4](crates/holochain_metrics/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_test\_wasm\_common-0.7.0-dev.11](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_wasm\_test\_utils-0.7.0-dev.17](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_websocket-0.7.0-dev.16](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.16)

## [hdk-0.7.0-dev.11](crates/hdk/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_conductor\_api-0.7.0-dev.16](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_p2p-0.7.0-dev.17](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.17)

## [hdi-0.8.0-dev.8](crates/hdi/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_state-0.7.0-dev.17](crates/holochain_state/CHANGELOG.md#0.7.0-dev.17)

## [hdk\_derive-0.7.0-dev.8](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_data-0.7.0-dev.6](crates/holochain_data/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_state\_types-0.7.0-dev.8](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_types-0.7.0-dev.16](crates/holochain_types/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_keystore-0.7.0-dev.10](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_sqlite-0.7.0-dev.13](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_zome\_types-0.7.0-dev.10](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_integrity\_types-0.7.0-dev.8](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.8)

## [holo\_hash-0.7.0-dev.7](crates/holo_hash/CHANGELOG.md#0.7.0-dev.7)

# 20260316.002412

## [hcterm-0.7.0-dev.16](crates/hcterm/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_cli-0.7.0-dev.16](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_cli\_bundle-0.7.0-dev.15](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_cli\_client-0.7.0-dev.16](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_cli\_sandbox-0.7.0-dev.16](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_client-0.9.0-dev.16](crates/holochain_client/CHANGELOG.md#0.9.0-dev.16)

## [holochain-0.7.0-dev.16](crates/holochain/CHANGELOG.md#0.7.0-dev.16)

- Record new OpenTelemetry metrics covering conductor, ribosome, network, cascade, and keystore operations.
- Update kitsune2 dependencies to `0.4.0-dev.4`.
  - Implements new required `OpStore::query_total_op_count` method, counting integrated ops across both the DHT and cache databases.
  - Adds `GossipStateSummary::local_op_count` field to the gossip state summary.
  - **BREAKING** Adds `HolochainP2pConfig::get_db_cache` callback (required when constructing the p2p config) to supply the cache database handle per space.

## [holochain\_cascade-0.7.0-dev.16](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_conductor\_config-0.7.0-dev.15](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_metrics-0.7.0-dev.3](crates/holochain_metrics/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_test\_wasm\_common-0.7.0-dev.10](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_wasm\_test\_utils-0.7.0-dev.16](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_websocket-0.7.0-dev.15](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.15)

## [hdk-0.7.0-dev.10](crates/hdk/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_conductor\_api-0.7.0-dev.15](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_p2p-0.7.0-dev.16](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.16)

## [hdi-0.8.0-dev.7](crates/hdi/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_state-0.7.0-dev.16](crates/holochain_state/CHANGELOG.md#0.7.0-dev.16)

## [hdk\_derive-0.7.0-dev.7](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_data-0.7.0-dev.5](crates/holochain_data/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_state\_types-0.7.0-dev.7](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_types-0.7.0-dev.15](crates/holochain_types/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_keystore-0.7.0-dev.9](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_sqlite-0.7.0-dev.12](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_zome\_types-0.7.0-dev.9](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_integrity\_types-0.7.0-dev.7](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.7)

## [holo\_hash-0.7.0-dev.6](crates/holo_hash/CHANGELOG.md#0.7.0-dev.6)

# 20260309.002048

## [hcterm-0.7.0-dev.15](crates/hcterm/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_cli-0.7.0-dev.15](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_cli\_bundle-0.7.0-dev.14](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_cli\_client-0.7.0-dev.15](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_cli\_sandbox-0.7.0-dev.15](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_client-0.9.0-dev.15](crates/holochain_client/CHANGELOG.md#0.9.0-dev.15)

## [holochain-0.7.0-dev.15](crates/holochain/CHANGELOG.md#0.7.0-dev.15)

- Update kitsune2 dependencies to `0.4.0-dev.3`. \#5673
- Rewrite influxive metric collection using OpenTelemetry SDK. \#5666
- Fixed an issue where the `on_signal` method of the client `AppWebsocket` would not handle signals for cloned cells correctly. Since Holochain now outputs signals only on connections associated with the app where they are emitted, filtering in the client is no longer necessary. \#5672

## [holochain\_cascade-0.7.0-dev.15](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_conductor\_config-0.7.0-dev.14](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_metrics-0.7.0-dev.2](crates/holochain_metrics/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_test\_wasm\_common-0.7.0-dev.9](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_wasm\_test\_utils-0.7.0-dev.15](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_websocket-0.7.0-dev.14](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.14)

## [hdk-0.7.0-dev.9](crates/hdk/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_conductor\_api-0.7.0-dev.14](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_p2p-0.7.0-dev.15](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.15)

## [hdi-0.8.0-dev.6](crates/hdi/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_state-0.7.0-dev.15](crates/holochain_state/CHANGELOG.md#0.7.0-dev.15)

## [hdk\_derive-0.7.0-dev.6](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_data-0.7.0-dev.4](crates/holochain_data/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_state\_types-0.7.0-dev.6](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_types-0.7.0-dev.14](crates/holochain_types/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_keystore-0.7.0-dev.8](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_sqlite-0.7.0-dev.11](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_zome\_types-0.7.0-dev.8](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_integrity\_types-0.7.0-dev.6](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.6)

## [holo\_hash-0.7.0-dev.5](crates/holo_hash/CHANGELOG.md#0.7.0-dev.5)

# 20260302.002017

## [hcterm-0.7.0-dev.14](crates/hcterm/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_cli-0.7.0-dev.14](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_cli\_bundle-0.7.0-dev.13](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_cli\_client-0.7.0-dev.14](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_cli\_sandbox-0.7.0-dev.14](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_client-0.9.0-dev.14](crates/holochain_client/CHANGELOG.md#0.9.0-dev.14)

## [holochain-0.7.0-dev.14](crates/holochain/CHANGELOG.md#0.7.0-dev.14)

- Import influxive crates from https://github.com/holochain/influxive into monorepo and update their dependencies.
- **BREAKING CHANGE** Remove implicit features created by enabling optional crates: \#5663
  - For `holo_hash`, the `serde` and `serde_bytes` features are removed, please use `serialization` instead.
  - For `holo_hash`, the `rusqlite` feature has been removed, please use `sqlite` or `sqlite-encrypted` instead.
  - For `holochain_trace`, the `tokio` and `shrinkwraprs` features are removed, please use `channels` instead.
  - For `holochain_util`, the `tokio` feature is removed, please use `tokio_helper` instead.
  - For `holochain_util`, the `rpassword` and `sodoken` features are removed, please use `pw` instead.
  - For `holochain_metrics`, the `influxive` feature is removed and now cannot be disabled.
  - For `holochain`, the `metrics_influxive` feature is removed and metrics are now only controlled with configuration.
  - For `holochain_nonce`, the `subtle-encoding` feature has been renamed to `full`.
  - For `hdi`, the `tracing` and `tracing-core` features have been removed, please use `trace` instead.
  - For `holochain_integrity_types`, the `subtle-encoding` feature has been removed, please use `full` instead.
  - For `holochain_zome_types`, the `serde_yaml` feature has been removed, please use `properties` instead.
  - For `holochain_zome_types`, the `shrinkwraprs`, `derive_builder`, and `num_enum` features have been removed; they were implicit features of the `full-dna-def` and `full` features respectively.
  - For `holochain_p2p`, the `kitsune2_transport_iroh` feature has been removed, please use `transport-iroh` instead.
  - For `holochain_sqlite`, the `holochain_util` feature has been removed; the dependency is now unconditionally enabled.

## [holochain\_cascade-0.7.0-dev.14](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_conductor\_config-0.7.0-dev.13](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_metrics-0.7.0-dev.1](crates/holochain_metrics/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_test\_wasm\_common-0.7.0-dev.8](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_wasm\_test\_utils-0.7.0-dev.14](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_websocket-0.7.0-dev.13](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.13)

## [hdk-0.7.0-dev.8](crates/hdk/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_conductor\_api-0.7.0-dev.13](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_p2p-0.7.0-dev.14](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.14)

## [influxive-0.0.6-dev.0](crates/influxive/CHANGELOG.md#0.0.6-dev.0)

## [hdi-0.8.0-dev.5](crates/hdi/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_state-0.7.0-dev.14](crates/holochain_state/CHANGELOG.md#0.7.0-dev.14)

## [hdk\_derive-0.7.0-dev.5](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_data-0.7.0-dev.3](crates/holochain_data/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_state\_types-0.7.0-dev.5](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_types-0.7.0-dev.13](crates/holochain_types/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_keystore-0.7.0-dev.7](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_sqlite-0.7.0-dev.10](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.10)

## [mr\_bundle-0.7.0-dev.1](crates/mr_bundle/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_trace-0.7.0-dev.1](crates/holochain_trace/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_zome\_types-0.7.0-dev.7](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_integrity\_types-0.7.0-dev.5](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_nonce-0.7.0-dev.1](crates/holochain_nonce/CHANGELOG.md#0.7.0-dev.1)

## [holo\_hash-0.7.0-dev.4](crates/holo_hash/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_secure\_primitive-0.7.0-dev.1](crates/holochain_secure_primitive/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_util-0.7.0-dev.1](crates/holochain_util/CHANGELOG.md#0.7.0-dev.1)

# 20260223.112802

## [hcterm-0.7.0-dev.13](crates/hcterm/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_cli-0.7.0-dev.13](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_cli\_bundle-0.7.0-dev.12](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_cli\_client-0.7.0-dev.13](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_cli\_sandbox-0.7.0-dev.13](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_client-0.9.0-dev.13](crates/holochain_client/CHANGELOG.md#0.9.0-dev.13)

## [holochain-0.7.0-dev.13](crates/holochain/CHANGELOG.md#0.7.0-dev.13)

- Stabilized chain fork warrants that were previously behind the `unstable-warrants` feature; the feature has now been removed. \#5641

## [holochain\_cascade-0.7.0-dev.13](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_conductor\_config-0.7.0-dev.12](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_test\_wasm\_common-0.7.0-dev.7](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_wasm\_test\_utils-0.7.0-dev.13](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_websocket-0.7.0-dev.12](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.12)

## [hdk-0.7.0-dev.7](crates/hdk/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_conductor\_api-0.7.0-dev.12](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_p2p-0.7.0-dev.13](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_state-0.7.0-dev.13](crates/holochain_state/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_chc-0.4.0-dev.13](crates/holochain_chc/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_data-0.7.0-dev.2](crates/holochain_data/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_types-0.7.0-dev.12](crates/holochain_types/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_keystore-0.7.0-dev.6](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_sqlite-0.7.0-dev.9](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_zome\_types-0.7.0-dev.6](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.6)

# 20260216.002130

## [hcterm-0.7.0-dev.12](crates/hcterm/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_cli-0.7.0-dev.12](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_cli\_client-0.7.0-dev.12](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_cli\_sandbox-0.7.0-dev.12](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_client-0.9.0-dev.12](crates/holochain_client/CHANGELOG.md#0.9.0-dev.12)

### Added

- Added `CallZomeOptions` struct and `call_zome_with_options` / `signed_call_zome_with_options` methods to `AppWebsocket` to allow configuring a per-call timeout for zome calls. [\#5644](https://github.com/holochain/holochain/pull/5644)

## [holochain-0.7.0-dev.12](crates/holochain/CHANGELOG.md#0.7.0-dev.12)

- **BREAKING CHANGE** The `Spaces` struct now contains dedicated `wasm_store`, `dna_def_store`, and `entry_def_store` fields instead of directly exposing the underlying `wasm_db`. These are using the new WASM database from `holochain_data` under the hood. There is no migration path from an existing installation to this version.

## [holochain\_cascade-0.7.0-dev.12](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_wasm\_test\_utils-0.7.0-dev.12](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_p2p-0.7.0-dev.12](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_state-0.7.0-dev.12](crates/holochain_state/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_chc-0.4.0-dev.12](crates/holochain_chc/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_data-0.7.0-dev.1](crates/holochain_data/CHANGELOG.md#0.7.0-dev.1)

# 20260209.002210

## [hcterm-0.7.0-dev.11](crates/hcterm/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_cli-0.7.0-dev.11](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_cli\_bundle-0.7.0-dev.11](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_cli\_client-0.7.0-dev.11](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_cli\_sandbox-0.7.0-dev.11](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_client-0.9.0-dev.11](crates/holochain_client/CHANGELOG.md#0.9.0-dev.11)

## [holochain-0.7.0-dev.11](crates/holochain/CHANGELOG.md#0.7.0-dev.11)

- Added `deny_unknown_fields` to conductor configuration structs to improve UX by rejecting configurations with typos or obsolete fields. This helps catch configuration errors early. \#5455

## [holochain\_cascade-0.7.0-dev.11](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_conductor\_config-0.7.0-dev.11](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_wasm\_test\_utils-0.7.0-dev.11](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_websocket-0.7.0-dev.11](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_conductor\_api-0.7.0-dev.11](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_p2p-0.7.0-dev.11](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_state-0.7.0-dev.11](crates/holochain_state/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_chc-0.4.0-dev.11](crates/holochain_chc/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_types-0.7.0-dev.11](crates/holochain_types/CHANGELOG.md#0.7.0-dev.11)

# 20260202.002113

## [hcterm-0.7.0-dev.10](crates/hcterm/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_cli-0.7.0-dev.10](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_cli\_bundle-0.7.0-dev.10](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_cli\_client-0.7.0-dev.10](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_cli\_sandbox-0.7.0-dev.10](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_client-0.9.0-dev.10](crates/holochain_client/CHANGELOG.md#0.9.0-dev.10)

## [holochain-0.7.0-dev.10](crates/holochain/CHANGELOG.md#0.7.0-dev.10)

- Rename `SweetConductor::from_standard_config` to `SweetConductor::standard`.
- Rename `SweetConductorBatch::from_standard_config_rendezvous` to `SweetConductorBatch::standard`.
- Fix: DbKind display implementation now properly includes the associated CellId or DnaHash of the database, instead of escaped rust code.

## [holochain\_cascade-0.7.0-dev.10](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_conductor\_config-0.7.0-dev.10](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_wasm\_test\_utils-0.7.0-dev.10](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_websocket-0.7.0-dev.10](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_conductor\_api-0.7.0-dev.10](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_p2p-0.7.0-dev.10](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_state-0.7.0-dev.10](crates/holochain_state/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_chc-0.4.0-dev.10](crates/holochain_chc/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_types-0.7.0-dev.10](crates/holochain_types/CHANGELOG.md#0.7.0-dev.10)

## [holochain\_sqlite-0.7.0-dev.8](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.8)

# 20260126.001830

## [hcterm-0.7.0-dev.9](crates/hcterm/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_cli-0.7.0-dev.9](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_cli\_bundle-0.7.0-dev.9](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_cli\_client-0.7.0-dev.9](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_cli\_sandbox-0.7.0-dev.9](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_client-0.9.0-dev.9](crates/holochain_client/CHANGELOG.md#0.9.0-dev.9)

## [holochain-0.7.0-dev.9](crates/holochain/CHANGELOG.md#0.7.0-dev.9)

- **BREAKING CHANGE** `ConductorConfig` now includes a field `incoming_request_concurrency_limit` for specifying the number of incoming authority requests that will be handled concurrently. Additional requests will be dropped. This limit only applies to incoming requests to `get`, `get_links`, `count_links`, `get_agent_activity`, `must_get_agent_activity`.
- **BREAKING CHANGE** `ConductorConfig` now includes an optional field `db_max_readers` for overriding the maximum number of read connections per database.
- Remove `mem_bootstrap` from `HolochainP2pConfig`. Either a locally spawned bootstrap server or no bootstrap service at all should be used for testing.
- Remove `SweetConductor::from_standard_config`. It used a WAN bootstrap and relay service. A locally spawned server is used instead. The new default for `SweetConductor` is `standard()`.
- **BREAKING** Dumping network stats with the admin and app APIs now returns a consistent response type of `HolochainTransportStats` where previously they returned `ApiTransportStats` and `TransportStats` respectively. The app response was missing blocked message counts. The Holochain type also converts `Space` values into `DnaHash` values for easier use in app code. \#5611

## [holochain\_cascade-0.7.0-dev.9](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_conductor\_config-0.7.0-dev.9](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_wasm\_test\_utils-0.7.0-dev.9](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_websocket-0.7.0-dev.9](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_conductor\_api-0.7.0-dev.9](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_p2p-0.7.0-dev.9](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_state-0.7.0-dev.9](crates/holochain_state/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_chc-0.4.0-dev.9](crates/holochain_chc/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_types-0.7.0-dev.9](crates/holochain_types/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_sqlite-0.7.0-dev.7](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.7)

# 20260119.001810

## [hcterm-0.7.0-dev.8](crates/hcterm/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_cli-0.7.0-dev.8](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_cli\_bundle-0.7.0-dev.8](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_cli\_client-0.7.0-dev.8](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_cli\_sandbox-0.7.0-dev.8](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_client-0.9.0-dev.8](crates/holochain_client/CHANGELOG.md#0.9.0-dev.8)

## [holochain-0.7.0-dev.8](crates/holochain/CHANGELOG.md#0.7.0-dev.8)

- Locally authored data is now only published after it has been integrated. This resolves a race condition where remote conductors might fail to fetch published ops by id because they haven’t been integrated locally yet. \#5545
- **BREAKING CHANGE**: `Conductor` function `install_app_with_manifest` is now behind the `test_utils` feature, as it was intended only for use by tests.
- Fix: Conductor `shutdown` function now removes all running cells.
- Fix: Ensure that only the `holochain_p2p` function `join` creates a kitsune2 space. Previously all `holochain_p2p` requests would create a kitsune2 space if it did not exist, which caused a race where workflows could recreate a removed kitsune space after Conductor shutdown.
- CI: Run windows test workflow on windows 2025 runners. \#5594
- **BREAKING CHANGE**: Remove features for tx5 transport variants `datachannel-vendored` and `backend-libdatachannel`. The only supported tx5 transport is `backend-go-pion` now.
- **BREAKING CHANGE**: Default to iroh transport for all binaries.
- Revert to iroh’s public relay server URL `https://use1-1.relay.n0.iroh-canary.iroh.link./` in the conductor config.
- Delete deprecated block targets to block a node by its ID or a DNA of a node.
- Remove unusable block variant `CellBlockReason::App`.
- Reinstate tests that ensure publish and gossip doesn’t contact blocked nodes.
- Expanded `GetOptions` with network control fields (`remote_agent_count`, `timeout_ms`) to give developers finer-grained control over network requests. The cascade now respects these options when making network calls. \#5422
- **BREAKING CHANGE**: `GetOptions` fields are now private with getter methods. Code that accessed `options.strategy` directly must now use `options.strategy()`. \#5422
- **BREAKING CHANGE**: `get_agent_activity` function now requires a fourth parameter `GetOptions`. \#5422
- **BREAKING CHANGE** Test utility `await_consistency` has been renamed to `await_consistency_s`. The function `await_consistency` now has a hard-coded 60 second timeout and should always be used by default to reduce test flakiness.
- Set default iroh relay server to `dev-test-bootstrap2-iroh-relay.holochain.org`.
- Run test workflow for all platforms with iroh transport. One job to test tx5 on Ubuntu is kept in the workflow.
- **BREAKING CHANGE**: Completely removed `block_agent` and `unblock_agent` host and HDK functions from Holochain. Blocking is a system-level behavior, triggered by warrants, not application-level logic. Any WASM that references these host functions will fail to instantiate. Applications must be recompiled without calls to these functions. \[\#5518\]

## [holochain\_cascade-0.7.0-dev.8](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_conductor\_config-0.7.0-dev.8](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_test\_wasm\_common-0.7.0-dev.6](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_wasm\_test\_utils-0.7.0-dev.8](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_websocket-0.7.0-dev.8](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.8)

## [hdk-0.7.0-dev.6](crates/hdk/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_conductor\_api-0.7.0-dev.8](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_p2p-0.7.0-dev.8](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_state-0.7.0-dev.8](crates/holochain_state/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_chc-0.4.0-dev.8](crates/holochain_chc/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_types-0.7.0-dev.8](crates/holochain_types/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_keystore-0.7.0-dev.5](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_sqlite-0.7.0-dev.6](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_zome\_types-0.7.0-dev.5](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.5)

# 20260112.002450

## [hc\_service\_check-0.4.0-dev.2](crates/hc_service_check/CHANGELOG.md#0.4.0-dev.2)

## [hcterm-0.7.0-dev.7](crates/hcterm/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_cli-0.7.0-dev.7](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_cli\_bundle-0.7.0-dev.7](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_cli\_client-0.7.0-dev.7](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_cli\_sandbox-0.7.0-dev.7](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_client-0.9.0-dev.7](crates/holochain_client/CHANGELOG.md#0.9.0-dev.7)

## [holochain-0.7.0-dev.7](crates/holochain/CHANGELOG.md#0.7.0-dev.7)

- Update kitsune2 to v0.4.0-dev.2, which includes the iroh relay integration with the bootstrap server.
- Crates `holochain_cli_client` and `holochain_client` now have features to set which network transport is compiled in (tx5 or iroh).
- **BREAKING CHANGE** Feature `mock_network` was removed from crate `holochain_p2p`. It was only referencing `test_utils`, so instead `test_utils` should be used directly.
- **BREAKING CHANGE** Add `GetStrategy` field to \[`Anchor`\] struct to allow users to specify whether anchor operations should use network or local-only fetching. The \[`Anchor`\] struct now has a `strategy` field with serde default, and a `with_strategy()` builder method. New functions `anchor_with_strategy()`, `list_anchor_type_addresses_with_strategy()`, `list_anchor_addresses_with_strategy()`, and `list_anchor_tags_with_strategy()` have been added to the HDK to support this functionality. Additionally, an `AnchorExt` trait has been added to convert \[`Anchor`\] directly to \[`TypedPath`\] while preserving the strategy. Applications can now configure anchors to use local-only fetching by calling `.with_strategy(GetStrategy::Local)` on an \[`Anchor`\]. This complements the similar change to \[`TypedPath`\]. \#5471
- **BREAKING CHANGE** Add `GetStrategy` field to `TypedPath` to allow users to specify whether path operations should use network or local-only fetching. The `GetStrategy` enum has been moved from `holochain_zome_types` to `holochain_integrity_types` and re-exported for backward compatibility. Applications can now configure paths to use local-only fetching by calling `.with_strategy(GetStrategy::Local)` on a TypedPath. \#5471
- **BREAKING CHANGE**: Removed `block_agent` and `unblock_agent` functions from the HDK. These functions were behind the `unstable-functions` feature flag and have been removed as blocking should be a system-level behavior triggered by warrants, not application-level logic. The host functions remain as no-ops for backward compatibility with existing apps. Applications using these functions should remove the calls - they will succeed but have no effect. \[\#5518\]

## [holochain\_cascade-0.7.0-dev.7](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_conductor\_config-0.7.0-dev.7](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_test\_wasm\_common-0.7.0-dev.5](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_wasm\_test\_utils-0.7.0-dev.7](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_websocket-0.7.0-dev.7](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.7)

## [hdk-0.7.0-dev.5](crates/hdk/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_conductor\_api-0.7.0-dev.7](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_p2p-0.7.0-dev.7](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.7)

## [hdi-0.8.0-dev.4](crates/hdi/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_state-0.7.0-dev.7](crates/holochain_state/CHANGELOG.md#0.7.0-dev.7)

## [hdk\_derive-0.7.0-dev.4](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_chc-0.4.0-dev.7](crates/holochain_chc/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_state\_types-0.7.0-dev.4](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_types-0.7.0-dev.7](crates/holochain_types/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_keystore-0.7.0-dev.4](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_sqlite-0.7.0-dev.5](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_zome\_types-0.7.0-dev.4](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_integrity\_types-0.7.0-dev.4](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.4)

## [holo\_hash-0.7.0-dev.3](crates/holo_hash/CHANGELOG.md#0.7.0-dev.3)

# 20260105.001833

## [hc\_service\_check-0.4.0-dev.1](crates/hc_service_check/CHANGELOG.md#0.4.0-dev.1)

## [hcterm-0.7.0-dev.6](crates/hcterm/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_cli-0.7.0-dev.6](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_cli\_bundle-0.7.0-dev.6](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_cli\_client-0.7.0-dev.6](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_cli\_sandbox-0.7.0-dev.6](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_client-0.9.0-dev.6](crates/holochain_client/CHANGELOG.md#0.9.0-dev.6)

## [holochain-0.7.0-dev.6](crates/holochain/CHANGELOG.md#0.7.0-dev.6)

- Fix: Limit concurrency when starting many cells at once to prevent resource exhaustion. Starting cells is now limited to 5 concurrent cell creation operations and 10 concurrent network join operations. This improves startup reliability for conductors managing large numbers of cells.
- Replace the `do_callback!` private macro with a `do_callback` generic function. This change should not affect the user as the macro, now function, is only used internally in the `real_ribosome` module. \#5529
- **BREAKING CHANGE** Add `GetStrategy` field to `TypedPath` to allow users to specify whether path operations should use network or local-only fetching. The `GetStrategy` enum has been moved from `holochain_zome_types` to `holochain_integrity_types` and re-exported for backward compatibility. Applications can now configure paths to use local-only fetching by calling `.with_strategy(GetStrategy::Local)` on a TypedPath. \#5471
- Fix: `EnableCloneCell` now works consistently when called with either `CloneId` or `DnaHash` on already-enabled clones. Previously, using a `DnaHash` would fail with `CloneCellNotFound` while using a `CloneId` would succeed. \#5519
- **BREAKING CHANGE** Removed the `InstalledAppCommon` function `get_disabled_clone_id`. \#5519
- Removed the unnecessary `hc_stress_test` helper module, its integration test, and example binaries now that performance testing lives in the `holochain/wind-tunnel` repository.
- Conductor now overrides the Cell bootstrap and signal urls if specified in the app manifest [5524](https://github.com/holochain/holochain/pull/5524).

## [holochain\_cascade-0.7.0-dev.6](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_conductor\_config-0.7.0-dev.6](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_test\_wasm\_common-0.7.0-dev.4](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_wasm\_test\_utils-0.7.0-dev.6](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_websocket-0.7.0-dev.6](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.6)

## [hdk-0.7.0-dev.4](crates/hdk/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_conductor\_api-0.7.0-dev.6](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_p2p-0.7.0-dev.6](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.6)

## [hdi-0.8.0-dev.3](crates/hdi/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_state-0.7.0-dev.6](crates/holochain_state/CHANGELOG.md#0.7.0-dev.6)

## [hdk\_derive-0.7.0-dev.3](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_chc-0.4.0-dev.6](crates/holochain_chc/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_state\_types-0.7.0-dev.3](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_types-0.7.0-dev.6](crates/holochain_types/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_keystore-0.7.0-dev.3](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_sqlite-0.7.0-dev.4](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_zome\_types-0.7.0-dev.3](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_integrity\_types-0.7.0-dev.3](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.3)

## [holo\_hash-0.7.0-dev.2](crates/holo_hash/CHANGELOG.md#0.7.0-dev.2)

# 20251229.001810

## [hcterm-0.7.0-dev.5](crates/hcterm/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_cli-0.7.0-dev.5](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_cli\_bundle-0.7.0-dev.5](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_cli\_client-0.7.0-dev.5](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_cli\_sandbox-0.7.0-dev.5](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_client-0.9.0-dev.5](crates/holochain_client/CHANGELOG.md#0.9.0-dev.5)

## [holochain-0.7.0-dev.5](crates/holochain/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_cascade-0.7.0-dev.5](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_conductor\_config-0.7.0-dev.5](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_test\_wasm\_common-0.7.0-dev.3](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_wasm\_test\_utils-0.7.0-dev.5](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_websocket-0.7.0-dev.5](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.5)

## [hdk-0.7.0-dev.3](crates/hdk/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_conductor\_api-0.7.0-dev.5](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_p2p-0.7.0-dev.5](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_state-0.7.0-dev.5](crates/holochain_state/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_chc-0.4.0-dev.5](crates/holochain_chc/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_types-0.7.0-dev.5](crates/holochain_types/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_sqlite-0.7.0-dev.3](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.3)

# 20251222.001720

## [hcterm-0.7.0-dev.4](crates/hcterm/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_cli-0.7.0-dev.4](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_cli\_bundle-0.7.0-dev.4](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_cli\_client-0.7.0-dev.4](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_cli\_sandbox-0.7.0-dev.4](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_client-0.9.0-dev.4](crates/holochain_client/CHANGELOG.md#0.9.0-dev.4)

## [holochain-0.7.0-dev.4](crates/holochain/CHANGELOG.md#0.7.0-dev.4)

- CI: Allow test workflow to pass when tests of the feature `wasmer_wamr` fail. WAMR is not actively used, so investigating flaky tests on WAMR is not a priority. \#5523
- Docs: Outline process for updating all Holochain tooling in an issue template. \#5472.
- CI: Run windows test workflow on Depot.dev runners for improved performance. \#5473
- **BREAKING CHANGE** Refactor: The `ConductorConfig` field `request_timeout_s` has moved into the `NetworkConfig`, so is now available at the sub-field `network.request_timeout_s`.
- **BREAKING CHANGE** Feat: The advanced network configuration field `network.advanced.transportTx5.timeoutS` is now automatically set to 1/2 of the `NetworkConfig` field `request_timeout_s`. It specifies the timeout for a single transport message (request or response).
- **BREAKING CHANGE** Feat: The advanced network configuration field `network.advanced.transportTx5.webrtcConnectTimeoutS` is now automatically set to 3/8 of the `NetworkConfig` field `request_timeout_s`. It specifies the timeout for attempting to establish a webrtc connection before falling back to a relay connection.
- Added feature `transport-iroh` for using Iroh as network transport backend.
- **BREAKING CHANGE** Renamed features `backend-libdatachannel` to `transport-tx5-backend-libdatachannel`, `backend-go-pion` to `transport-tx5-backend-go-pion`, `datachannel-vendored` to `transport-tx5-datachannel-vendored`.

## [holochain\_cascade-0.7.0-dev.4](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_conductor\_config-0.7.0-dev.4](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_test\_wasm\_common-0.7.0-dev.2](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_wasm\_test\_utils-0.7.0-dev.4](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_websocket-0.7.0-dev.4](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.4)

## [hdk-0.7.0-dev.2](crates/hdk/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_conductor\_api-0.7.0-dev.4](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_p2p-0.7.0-dev.4](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.4)

## [hdi-0.8.0-dev.2](crates/hdi/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_state-0.7.0-dev.4](crates/holochain_state/CHANGELOG.md#0.7.0-dev.4)

## [hdk\_derive-0.7.0-dev.2](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_chc-0.4.0-dev.4](crates/holochain_chc/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_state\_types-0.7.0-dev.2](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_types-0.7.0-dev.4](crates/holochain_types/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_keystore-0.7.0-dev.2](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_sqlite-0.7.0-dev.2](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_zome\_types-0.7.0-dev.2](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_integrity\_types-0.7.0-dev.2](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.2)

## [holo\_hash-0.7.0-dev.1](crates/holo_hash/CHANGELOG.md#0.7.0-dev.1)

# 20251208.144306

## [hcterm-0.7.0-dev.3](crates/hcterm/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_cli-0.7.0-dev.3](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_cli\_bundle-0.7.0-dev.3](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_cli\_client-0.7.0-dev.3](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_cli\_sandbox-0.7.0-dev.3](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_client-0.9.0-dev.3](crates/holochain_client/CHANGELOG.md#0.9.0-dev.3)

## [holochain-0.7.0-dev.3](crates/holochain/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_cascade-0.7.0-dev.3](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_conductor\_config-0.7.0-dev.3](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_wasm\_test\_utils-0.7.0-dev.3](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_websocket-0.7.0-dev.3](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_conductor\_api-0.7.0-dev.3](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_p2p-0.7.0-dev.3](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_state-0.7.0-dev.3](crates/holochain_state/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_chc-0.4.0-dev.3](crates/holochain_chc/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_types-0.7.0-dev.3](crates/holochain_types/CHANGELOG.md#0.7.0-dev.3)

# 20251208.002326

## [hcterm-0.7.0-dev.2](crates/hcterm/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_cli-0.7.0-dev.2](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_cli\_bundle-0.7.0-dev.2](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_cli\_client-0.7.0-dev.2](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_cli\_sandbox-0.7.0-dev.2](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_client-0.9.0-dev.2](crates/holochain_client/CHANGELOG.md#0.9.0-dev.2)

## [holochain-0.7.0-dev.2](crates/holochain/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_cascade-0.7.0-dev.2](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_conductor\_config-0.7.0-dev.2](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_wasm\_test\_utils-0.7.0-dev.2](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_websocket-0.7.0-dev.2](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_conductor\_api-0.7.0-dev.2](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_p2p-0.7.0-dev.2](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_state-0.7.0-dev.2](crates/holochain_state/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_chc-0.4.0-dev.2](crates/holochain_chc/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_types-0.7.0-dev.2](crates/holochain_types/CHANGELOG.md#0.7.0-dev.2)

# 20251201.001926

## [hcterm-0.7.0-dev.1](crates/hcterm/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_cli-0.7.0-dev.1](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_cli\_bundle-0.7.0-dev.1](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_cli\_client-0.7.0-dev.1](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_cli\_sandbox-0.7.0-dev.1](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_client-0.9.0-dev.1](crates/holochain_client/CHANGELOG.md#0.9.0-dev.1)

## [holochain-0.7.0-dev.1](crates/holochain/CHANGELOG.md#0.7.0-dev.1)

- Removed unused `holochain_mock_hdi` crate that was never completed. \#5484
- Removed unused `hc_demo_cli` crate.
- Remove the unused generic type parameter `A` from `Record`, which was always `SignedActionHashed`. \#5483

## [holochain\_cascade-0.7.0-dev.1](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_conductor\_config-0.7.0-dev.1](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_test\_wasm\_common-0.7.0-dev.1](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_wasm\_test\_utils-0.7.0-dev.1](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_websocket-0.7.0-dev.1](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.1)

## [hdk-0.7.0-dev.1](crates/hdk/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_conductor\_api-0.7.0-dev.1](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_p2p-0.7.0-dev.1](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.1)

## [hdi-0.8.0-dev.1](crates/hdi/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_state-0.7.0-dev.1](crates/holochain_state/CHANGELOG.md#0.7.0-dev.1)

## [hdk\_derive-0.7.0-dev.1](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_chc-0.4.0-dev.1](crates/holochain_chc/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_state\_types-0.7.0-dev.1](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_types-0.7.0-dev.1](crates/holochain_types/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_keystore-0.7.0-dev.1](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_sqlite-0.7.0-dev.1](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_zome\_types-0.7.0-dev.1](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_integrity\_types-0.7.0-dev.1](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.1)

# 20251124.001659

## [hc\_service\_check-0.4.0-dev.0](crates/hc_service_check/CHANGELOG.md#0.4.0-dev.0)

## [hcterm-0.7.0-dev.0](crates/hcterm/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_cli-0.7.0-dev.0](crates/holochain_cli/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_cli\_bundle-0.7.0-dev.0](crates/holochain_cli_bundle/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_cli\_client-0.7.0-dev.0](crates/holochain_cli_client/CHANGELOG.md#0.7.0-dev.0)

- Create the initial version of the `holochain_cli_client` crate, which is based on the previous \`hc-sandbox call functionality. \#5461

## [holochain\_cli\_sandbox-0.7.0-dev.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_client-0.9.0-dev.0](crates/holochain_client/CHANGELOG.md#0.9.0-dev.0)

## [holochain-0.7.0-dev.0](crates/holochain/CHANGELOG.md#0.7.0-dev.0)

- *BREAKING CHANGE* Unrecognized fields in app and webapp manifests are now rejected. This helps prevent typos and stray fields that have been left behind after manifest schema changes. \#5467
- Refactor: Use production transport for all tests instead of in-memory implementations. \#5442

## [holochain\_cascade-0.7.0-dev.0](crates/holochain_cascade/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_conductor\_config-0.7.0-dev.0](crates/holochain_conductor_config/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_metrics-0.7.0-dev.0](crates/holochain_metrics/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_test\_wasm\_common-0.7.0-dev.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_wasm\_test\_utils-0.7.0-dev.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_websocket-0.7.0-dev.0](crates/holochain_websocket/CHANGELOG.md#0.7.0-dev.0)

## [hdk-0.7.0-dev.0](crates/hdk/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_conductor\_api-0.7.0-dev.0](crates/holochain_conductor_api/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_p2p-0.7.0-dev.0](crates/holochain_p2p/CHANGELOG.md#0.7.0-dev.0)

## [hdi-0.8.0-dev.0](crates/hdi/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_state-0.7.0-dev.0](crates/holochain_state/CHANGELOG.md#0.7.0-dev.0)

## [hdk\_derive-0.7.0-dev.0](crates/hdk_derive/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_chc-0.4.0-dev.0](crates/holochain_chc/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_state\_types-0.7.0-dev.0](crates/holochain_state_types/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_types-0.7.0-dev.0](crates/holochain_types/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_keystore-0.7.0-dev.0](crates/holochain_keystore/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_sqlite-0.7.0-dev.0](crates/holochain_sqlite/CHANGELOG.md#0.7.0-dev.0)

## [mr\_bundle-0.7.0-dev.0](crates/mr_bundle/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_trace-0.7.0-dev.0](crates/holochain_trace/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_zome\_types-0.7.0-dev.0](crates/holochain_zome_types/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_integrity\_types-0.7.0-dev.0](crates/holochain_integrity_types/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_nonce-0.7.0-dev.0](crates/holochain_nonce/CHANGELOG.md#0.7.0-dev.0)

## [holo\_hash-0.7.0-dev.0](crates/holo_hash/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_secure\_primitive-0.7.0-dev.0](crates/holochain_secure_primitive/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_timestamp-0.7.0-dev.0](crates/holochain_timestamp/CHANGELOG.md#0.7.0-dev.0)

## [fixt-0.7.0-dev.0](crates/fixt/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_util-0.7.0-dev.0](crates/holochain_util/CHANGELOG.md#0.7.0-dev.0)

# 20251119.115654

## [hc\_service\_check-0.3.0](crates/hc_service_check/CHANGELOG.md#0.3.0)

## [hcterm-0.6.0](crates/hcterm/CHANGELOG.md#0.6.0)

## [holochain\_cli-0.6.0](crates/holochain_cli/CHANGELOG.md#0.6.0)

## [holochain\_cli\_bundle-0.6.0](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0)

## [holochain\_cli\_sandbox-0.6.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0)

## [holochain\_client-0.8.0](crates/holochain_client/CHANGELOG.md#0.8.0)

## [holochain-0.6.0](crates/holochain/CHANGELOG.md#0.6.0)

- Add metrics to record incoming notify requests [\#5451](https://github.com/holochain/holochain/pull/5451)

## [holochain\_cascade-0.6.0](crates/holochain_cascade/CHANGELOG.md#0.6.0)

## [holochain\_conductor\_config-0.6.0](crates/holochain_conductor_config/CHANGELOG.md#0.6.0)

## [holochain\_metrics-0.6.0](crates/holochain_metrics/CHANGELOG.md#0.6.0)

## [holochain\_test\_wasm\_common-0.6.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0)

## [holochain\_wasm\_test\_utils-0.6.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0)

## [holochain\_websocket-0.6.0](crates/holochain_websocket/CHANGELOG.md#0.6.0)

## [hdk-0.6.0](crates/hdk/CHANGELOG.md#0.6.0)

## [holochain\_conductor\_api-0.6.0](crates/holochain_conductor_api/CHANGELOG.md#0.6.0)

## [holochain\_p2p-0.6.0](crates/holochain_p2p/CHANGELOG.md#0.6.0)

## [hdi-0.7.0](crates/hdi/CHANGELOG.md#0.7.0)

## [holochain\_state-0.6.0](crates/holochain_state/CHANGELOG.md#0.6.0)

## [hdk\_derive-0.6.0](crates/hdk_derive/CHANGELOG.md#0.6.0)

## [holochain\_chc-0.3.0](crates/holochain_chc/CHANGELOG.md#0.3.0)

## [holochain\_state\_types-0.6.0](crates/holochain_state_types/CHANGELOG.md#0.6.0)

## [holochain\_types-0.6.0](crates/holochain_types/CHANGELOG.md#0.6.0)

## [holochain\_keystore-0.6.0](crates/holochain_keystore/CHANGELOG.md#0.6.0)

## [holochain\_sqlite-0.6.0](crates/holochain_sqlite/CHANGELOG.md#0.6.0)

## [mr\_bundle-0.6.0](crates/mr_bundle/CHANGELOG.md#0.6.0)

## [holochain\_trace-0.6.0](crates/holochain_trace/CHANGELOG.md#0.6.0)

## [holochain\_zome\_types-0.6.0](crates/holochain_zome_types/CHANGELOG.md#0.6.0)

## [holochain\_integrity\_types-0.6.0](crates/holochain_integrity_types/CHANGELOG.md#0.6.0)

## [holochain\_nonce-0.6.0](crates/holochain_nonce/CHANGELOG.md#0.6.0)

## [holo\_hash-0.6.0](crates/holo_hash/CHANGELOG.md#0.6.0)

## [holochain\_secure\_primitive-0.6.0](crates/holochain_secure_primitive/CHANGELOG.md#0.6.0)

## [holochain\_timestamp-0.6.0](crates/holochain_timestamp/CHANGELOG.md#0.6.0)

## [fixt-0.6.0](crates/fixt/CHANGELOG.md#0.6.0)

## [holochain\_util-0.6.0](crates/holochain_util/CHANGELOG.md#0.6.0)

# 20251117.215043

## [hcterm-0.6.0-rc.2](crates/hcterm/CHANGELOG.md#0.6.0-rc.2)

## [holochain\_cli-0.6.0-rc.2](crates/holochain_cli/CHANGELOG.md#0.6.0-rc.2)

## [holochain\_cli\_bundle-0.6.0-rc.2](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-rc.2)

## [holochain\_cli\_sandbox-0.6.0-rc.2](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-rc.2)

## [holochain\_client-0.8.0-rc.2](crates/holochain_client/CHANGELOG.md#0.8.0-rc.2)

## [holochain-0.6.0-rc.2](crates/holochain/CHANGELOG.md#0.6.0-rc.2)

- Feat: Upgrade Kitsune2 to v0.3.2 \#5449
- Fix panic if a DNA bundle is provided to Holochain with missing resources. \#5446

## [holochain\_cascade-0.6.0-rc.2](crates/holochain_cascade/CHANGELOG.md#0.6.0-rc.2)

## [holochain\_conductor\_config-0.6.0-rc.2](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-rc.2)

## [holochain\_wasm\_test\_utils-0.6.0-rc.2](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-rc.2)

## [holochain\_websocket-0.6.0-rc.2](crates/holochain_websocket/CHANGELOG.md#0.6.0-rc.2)

## [holochain\_conductor\_api-0.6.0-rc.2](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-rc.2)

## [holochain\_p2p-0.6.0-rc.2](crates/holochain_p2p/CHANGELOG.md#0.6.0-rc.2)

## [holochain\_state-0.6.0-rc.2](crates/holochain_state/CHANGELOG.md#0.6.0-rc.2)

## [holochain\_chc-0.3.0-rc.2](crates/holochain_chc/CHANGELOG.md#0.3.0-rc.2)

## [holochain\_types-0.6.0-rc.2](crates/holochain_types/CHANGELOG.md#0.6.0-rc.2)

# 20251111.005741

## [hcterm-0.6.0-rc.1](crates/hcterm/CHANGELOG.md#0.6.0-rc.1)

## [holochain\_cli-0.6.0-rc.1](crates/holochain_cli/CHANGELOG.md#0.6.0-rc.1)

## [holochain\_cli\_bundle-0.6.0-rc.1](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-rc.1)

## [holochain\_cli\_sandbox-0.6.0-rc.1](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-rc.1)

## [holochain\_client-0.8.0-rc.1](crates/holochain_client/CHANGELOG.md#0.8.0-rc.1)

## [holochain-0.6.0-rc.1](crates/holochain/CHANGELOG.md#0.6.0-rc.1)

- Chore: Upgrade to Kitsune2 v0.3.1 \#5440
- Test: Test that blocks are enforced for incoming network get requests and gossip. \#5344

## [holochain\_cascade-0.6.0-rc.1](crates/holochain_cascade/CHANGELOG.md#0.6.0-rc.1)

## [holochain\_conductor\_config-0.6.0-rc.1](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-rc.1)

## [holochain\_wasm\_test\_utils-0.6.0-rc.1](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-rc.1)

## [holochain\_websocket-0.6.0-rc.1](crates/holochain_websocket/CHANGELOG.md#0.6.0-rc.1)

## [holochain\_conductor\_api-0.6.0-rc.1](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-rc.1)

## [holochain\_p2p-0.6.0-rc.1](crates/holochain_p2p/CHANGELOG.md#0.6.0-rc.1)

## [holochain\_state-0.6.0-rc.1](crates/holochain_state/CHANGELOG.md#0.6.0-rc.1)

## [holochain\_chc-0.3.0-rc.1](crates/holochain_chc/CHANGELOG.md#0.3.0-rc.1)

## [holochain\_types-0.6.0-rc.1](crates/holochain_types/CHANGELOG.md#0.6.0-rc.1)

## [holochain\_sqlite-0.6.0-rc.1](crates/holochain_sqlite/CHANGELOG.md#0.6.0-rc.1)

# 20251105.193427

## [hc\_service\_check-0.3.0-rc.0](crates/hc_service_check/CHANGELOG.md#0.3.0-rc.0)

## [hcterm-0.6.0-rc.0](crates/hcterm/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_cli-0.6.0-rc.0](crates/holochain_cli/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_cli\_bundle-0.6.0-rc.0](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_cli\_sandbox-0.6.0-rc.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_client-0.8.0-rc.0](crates/holochain_client/CHANGELOG.md#0.8.0-rc.0)

## [holochain-0.6.0-rc.0](crates/holochain/CHANGELOG.md#0.6.0-rc.0)

- Update to release version of Kitsune2 v0.3.0. \#5429
- Stabilize invalid op warrants, no longer behind the `unstable-warrants` feature flag. \#5418

## [holochain\_cascade-0.6.0-rc.0](crates/holochain_cascade/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_conductor\_config-0.6.0-rc.0](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_metrics-0.6.0-rc.0](crates/holochain_metrics/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_test\_wasm\_common-0.6.0-rc.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_wasm\_test\_utils-0.6.0-rc.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_websocket-0.6.0-rc.0](crates/holochain_websocket/CHANGELOG.md#0.6.0-rc.0)

## [hdk-0.6.0-rc.0](crates/hdk/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_conductor\_api-0.6.0-rc.0](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_p2p-0.6.0-rc.0](crates/holochain_p2p/CHANGELOG.md#0.6.0-rc.0)

## [hdi-0.7.0-rc.0](crates/hdi/CHANGELOG.md#0.7.0-rc.0)

## [holochain\_state-0.6.0-rc.0](crates/holochain_state/CHANGELOG.md#0.6.0-rc.0)

## [hdk\_derive-0.6.0-rc.0](crates/hdk_derive/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_chc-0.3.0-rc.0](crates/holochain_chc/CHANGELOG.md#0.3.0-rc.0)

## [holochain\_state\_types-0.6.0-rc.0](crates/holochain_state_types/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_types-0.6.0-rc.0](crates/holochain_types/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_keystore-0.6.0-rc.0](crates/holochain_keystore/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_sqlite-0.6.0-rc.0](crates/holochain_sqlite/CHANGELOG.md#0.6.0-rc.0)

## [mr\_bundle-0.6.0-rc.0](crates/mr_bundle/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_trace-0.6.0-rc.0](crates/holochain_trace/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_zome\_types-0.6.0-rc.0](crates/holochain_zome_types/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_integrity\_types-0.6.0-rc.0](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_nonce-0.6.0-rc.0](crates/holochain_nonce/CHANGELOG.md#0.6.0-rc.0)

## [holo\_hash-0.6.0-rc.0](crates/holo_hash/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_secure\_primitive-0.6.0-rc.0](crates/holochain_secure_primitive/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_timestamp-0.6.0-rc.0](crates/holochain_timestamp/CHANGELOG.md#0.6.0-rc.0)

## [fixt-0.6.0-rc.0](crates/fixt/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_util-0.6.0-rc.0](crates/holochain_util/CHANGELOG.md#0.6.0-rc.0)

# 20251105.001147

## [hcterm-0.6.0-dev.33](crates/hcterm/CHANGELOG.md#0.6.0-dev.33)

## [holochain\_cli-0.6.0-dev.33](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.33)

## [holochain\_cli\_bundle-0.6.0-dev.33](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.33)

## [holochain\_cli\_sandbox-0.6.0-dev.33](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.33)

## [holochain\_client-0.8.0-dev.30](crates/holochain_client/CHANGELOG.md#0.8.0-dev.30)

## [holochain-0.6.0-dev.33](crates/holochain/CHANGELOG.md#0.6.0-dev.33)

- **BREAKING CHANGE** Build: Upgrade to latest Kitsune2 release v0.3.0-dev.4 (changes `AdminResponse::DumpNetworkStats`) \#5353
- **BREAKING CHANGE** `AdminRequest::DumpNetworkStats` now returns `ApiTransportStats`. Existing top-level fields are nested under `transport_stats`. \#5353
- Fix: Make sure peers that were marked unresponsive are not marked responsive again until their agent info expiration timestamp or a new agent info is received. \#5423

## [holochain\_cascade-0.6.0-dev.33](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.33)

## [holochain\_conductor\_config-0.6.0-dev.33](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.33)

## [holochain\_test\_wasm\_common-0.6.0-dev.25](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.25)

## [holochain\_wasm\_test\_utils-0.6.0-dev.33](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.33)

## [holochain\_websocket-0.6.0-dev.33](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.33)

## [hdk-0.6.0-dev.25](crates/hdk/CHANGELOG.md#0.6.0-dev.25)

## [holochain\_conductor\_api-0.6.0-dev.33](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.33)

## [holochain\_p2p-0.6.0-dev.33](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.33)

## [hdi-0.7.0-dev.22](crates/hdi/CHANGELOG.md#0.7.0-dev.22)

## [holochain\_state-0.6.0-dev.33](crates/holochain_state/CHANGELOG.md#0.6.0-dev.33)

## [hdk\_derive-0.6.0-dev.21](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_chc-0.3.0-dev.33](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.33)

## [holochain\_state\_types-0.6.0-dev.21](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_types-0.6.0-dev.33](crates/holochain_types/CHANGELOG.md#0.6.0-dev.33)

## [holochain\_keystore-0.6.0-dev.24](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.24)

## [holochain\_sqlite-0.6.0-dev.31](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.31)

## [holochain\_zome\_types-0.6.0-dev.24](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.24)

## [holochain\_integrity\_types-0.6.0-dev.21](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.21)

## [holo\_hash-0.6.0-dev.18](crates/holo_hash/CHANGELOG.md#0.6.0-dev.18)

# 20251103.100646

## [hcterm-0.6.0-dev.32](crates/hcterm/CHANGELOG.md#0.6.0-dev.32)

## [holochain\_cli-0.6.0-dev.32](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.32)

## [holochain\_cli\_bundle-0.6.0-dev.32](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.32)

## [holochain\_cli\_sandbox-0.6.0-dev.32](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.32)

## [holochain\_client-0.8.0-dev.29](crates/holochain_client/CHANGELOG.md#0.8.0-dev.29)

## [holochain-0.6.0-dev.32](crates/holochain/CHANGELOG.md#0.6.0-dev.32)

- Feat: Add a new cli argument `--target-arc-factor` to `hc-sandbox generate network` for overriding the generated conductor config setting `network.target_arc_factor`.
- Fix an issue where delete links could not be found in the database unless the create link that they deleted was also present. Now, when getting links, all relevant deletes from the base are fetched and used to filter the currently available list of links. \#5421
- Add missing `UpdateInput::new` method. The other input types have a `new` constructor method already. \#5420
- Fix an issue where `RegisterUpdatedRecord` ops would be cached with their basis hash set to the entry hash instead of the action hash. This made it impossible for Holochain to return updates when getting record details. \#5420
- Fix an issue where `get_details` would avoid going to the network if the requested record already existed, even if the current caller wasn’t an authority and needed to fetch updates and deletes from the network. \#5420
- Avoid issuing duplicate warrants for invalid actions during app validation by checking for existing warrants before creating new ones. \#5352
- Remove `get_meta` from `holochain_p2p` and related code, which was never implemented.

## [holochain\_cascade-0.6.0-dev.32](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.32)

## [holochain\_conductor\_config-0.6.0-dev.32](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.32)

## [holochain\_test\_wasm\_common-0.6.0-dev.24](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.24)

## [holochain\_wasm\_test\_utils-0.6.0-dev.32](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.32)

## [holochain\_websocket-0.6.0-dev.32](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.32)

## [hdk-0.6.0-dev.24](crates/hdk/CHANGELOG.md#0.6.0-dev.24)

## [holochain\_conductor\_api-0.6.0-dev.32](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.32)

## [holochain\_p2p-0.6.0-dev.32](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.32)

## [hdi-0.7.0-dev.21](crates/hdi/CHANGELOG.md#0.7.0-dev.21)

## [holochain\_state-0.6.0-dev.32](crates/holochain_state/CHANGELOG.md#0.6.0-dev.32)

## [hdk\_derive-0.6.0-dev.20](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_chc-0.3.0-dev.32](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.32)

## [holochain\_state\_types-0.6.0-dev.20](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_types-0.6.0-dev.32](crates/holochain_types/CHANGELOG.md#0.6.0-dev.32)

## [holochain\_keystore-0.6.0-dev.23](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_sqlite-0.6.0-dev.30](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.30)

## [holochain\_zome\_types-0.6.0-dev.23](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_integrity\_types-0.6.0-dev.20](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.20)

# 20251029.001150

## [hcterm-0.6.0-dev.31](crates/hcterm/CHANGELOG.md#0.6.0-dev.31)

## [holochain\_cli-0.6.0-dev.31](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.31)

## [holochain\_cli\_bundle-0.6.0-dev.31](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.31)

## [holochain\_cli\_sandbox-0.6.0-dev.31](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.31)

## [holochain\_client-0.8.0-dev.28](crates/holochain_client/CHANGELOG.md#0.8.0-dev.28)

## [holochain-0.6.0-dev.31](crates/holochain/CHANGELOG.md#0.6.0-dev.31)

- Feat: Insert warrants discovered during host function `get_agent_activity` into DHT database for validation and integration. \#5387
- Refactor: `get_agent_activity` uses two queries to select actions and warrants from the database. There was a legacy query which selected both from when warrants were stored in the Action table. \#5390
- Refactor: `retrieve` in the cascade only returns a record if it is complete. For actions with an associated entry, the entry must be included if it is public. If it is not present or private, `retrieve` returns `None`, where before it would return the record without the entry. `retrieve` is also renamed to `retrieve_public_record`. \#5385
- Fix: Make sure that warrants in the DHT database are always queried filtered by valid status in tests. \#5389
- Remove the restriction on using action type, entry type, and entry hash filters with bounded queries using the `query` host function. \#5384
- Implementation and test blocking of agents who issue invalid warrants. \#5358

## [holochain\_cascade-0.6.0-dev.31](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.31)

## [holochain\_conductor\_config-0.6.0-dev.31](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.31)

## [holochain\_test\_wasm\_common-0.6.0-dev.23](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_wasm\_test\_utils-0.6.0-dev.31](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.31)

## [holochain\_websocket-0.6.0-dev.31](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.31)

## [hdk-0.6.0-dev.23](crates/hdk/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_conductor\_api-0.6.0-dev.31](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.31)

## [holochain\_p2p-0.6.0-dev.31](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.31)

## [hdi-0.7.0-dev.20](crates/hdi/CHANGELOG.md#0.7.0-dev.20)

## [holochain\_state-0.6.0-dev.31](crates/holochain_state/CHANGELOG.md#0.6.0-dev.31)

## [hdk\_derive-0.6.0-dev.19](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_chc-0.3.0-dev.31](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.31)

## [holochain\_state\_types-0.6.0-dev.19](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_types-0.6.0-dev.31](crates/holochain_types/CHANGELOG.md#0.6.0-dev.31)

## [holochain\_keystore-0.6.0-dev.22](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.22)

## [holochain\_sqlite-0.6.0-dev.29](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.29)

## [holochain\_zome\_types-0.6.0-dev.22](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.22)

## [holochain\_integrity\_types-0.6.0-dev.19](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.19)

## [holo\_hash-0.6.0-dev.17](crates/holo_hash/CHANGELOG.md#0.6.0-dev.17)

# 20251022.135454

## [hcterm-0.6.0-dev.30](crates/hcterm/CHANGELOG.md#0.6.0-dev.30)

## [holochain\_cli-0.6.0-dev.30](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.30)

## [holochain\_cli\_bundle-0.6.0-dev.30](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.30)

## [holochain\_cli\_sandbox-0.6.0-dev.30](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.30)

## [holochain\_client-0.8.0-dev.27](crates/holochain_client/CHANGELOG.md#0.8.0-dev.27)

## [holochain-0.6.0-dev.30](crates/holochain/CHANGELOG.md#0.6.0-dev.30)

- Remove the `request_validation_receipt` from `holochain_p2p` and related code. Validation receipts are always requested and the parameter is no longer used. \#5366
- Implement removing a space (app network) when the last local agent leaves. This was already implemented by Kitsune2 but hadn’t yet been integrated into Holochain. \#5351

## [holochain\_cascade-0.6.0-dev.30](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.30)

## [holochain\_conductor\_config-0.6.0-dev.30](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.30)

## [holochain\_wasm\_test\_utils-0.6.0-dev.30](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.30)

## [holochain\_websocket-0.6.0-dev.30](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.30)

## [holochain\_conductor\_api-0.6.0-dev.30](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.30)

## [holochain\_p2p-0.6.0-dev.30](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.30)

## [holochain\_state-0.6.0-dev.30](crates/holochain_state/CHANGELOG.md#0.6.0-dev.30)

## [holochain\_chc-0.3.0-dev.30](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.30)

## [holochain\_types-0.6.0-dev.30](crates/holochain_types/CHANGELOG.md#0.6.0-dev.30)

# 20251015.001251

## [hcterm-0.6.0-dev.29](crates/hcterm/CHANGELOG.md#0.6.0-dev.29)

## [holochain\_cli-0.6.0-dev.29](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.29)

## [holochain\_cli\_bundle-0.6.0-dev.29](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.29)

## [holochain\_cli\_sandbox-0.6.0-dev.29](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.29)

## [holochain\_client-0.8.0-dev.26](crates/holochain_client/CHANGELOG.md#0.8.0-dev.26)

## [holochain-0.6.0-dev.29](crates/holochain/CHANGELOG.md#0.6.0-dev.29)

- Remove a check in `holochain_state` that prevented multiple warrants for the same agent being inserted. Not only are multiple warrant types allowed, but it is expected that multiple authorities will issue warrants for the same agent in parallel before discovering each other’s warrants. Failing to store those warrants would result in inconsistent views of the DHT. \#5342
- **BREAKING CHANGE** Replace `BTreeSet` with `HashSet` in `GrantedFunctions::Listed`. \#5349
- Add a new conductor tuning parameter `disable_self_validation` to disable self-validation of authored data. Intended only for testing warrants. \#5340
- Avoid issuing duplicate warrants for invalid actions during sys validation by checking for existing warrants before creating new ones. \#5337
- Test: Test that blocks are enforced for outgoing network get requests and publish.
- Chore: remove blocks from validation receipt workflow. It’s unclear why blocking was added there. Blocking now happens as part of validation. Validation receipts seem unrelated to blocking.
- Feat: Block authors of invalid ops after validation in the integration workflow.
- Test: Zero arc nodes are being served warrants for `get_agent_activity`.
- **BREAKING CHANGE** Removed unused public SQL queries from `holochain_sqlite`:
  - `ACTIVITY_INTEGRATED_UPPER_BOUND`
  - `ALL_ACTIVITY_AUTHORS`
  - `FETCH_OP_HASHES_P1`
  - `FETCH_OP_HASHES_P2`
  - `FETCH_OP_REGION`
  - `FETCH_OPS_BY_REGION`
  - `FETCH_REGION_OP_HASHES`

## [holochain\_cascade-0.6.0-dev.29](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.29)

## [holochain\_conductor\_config-0.6.0-dev.29](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.29)

## [holochain\_test\_wasm\_common-0.6.0-dev.22](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.22)

## [holochain\_wasm\_test\_utils-0.6.0-dev.29](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.29)

## [holochain\_websocket-0.6.0-dev.29](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.29)

## [hdk-0.6.0-dev.22](crates/hdk/CHANGELOG.md#0.6.0-dev.22)

## [holochain\_conductor\_api-0.6.0-dev.29](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.29)

## [holochain\_p2p-0.6.0-dev.29](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.29)

## [hdi-0.7.0-dev.19](crates/hdi/CHANGELOG.md#0.7.0-dev.19)

## [holochain\_state-0.6.0-dev.29](crates/holochain_state/CHANGELOG.md#0.6.0-dev.29)

## [hdk\_derive-0.6.0-dev.18](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_chc-0.3.0-dev.29](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.29)

## [holochain\_state\_types-0.6.0-dev.18](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_types-0.6.0-dev.29](crates/holochain_types/CHANGELOG.md#0.6.0-dev.29)

## [holochain\_keystore-0.6.0-dev.21](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_sqlite-0.6.0-dev.28](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.28)

## [holochain\_zome\_types-0.6.0-dev.21](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_integrity\_types-0.6.0-dev.18](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.18)

# 20251008.002548

## [hcterm-0.6.0-dev.28](crates/hcterm/CHANGELOG.md#0.6.0-dev.28)

## [holochain\_cli-0.6.0-dev.28](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.28)

## [holochain\_cli\_bundle-0.6.0-dev.28](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.28)

## [holochain\_cli\_sandbox-0.6.0-dev.28](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.28)

## [holochain\_client-0.8.0-dev.25](crates/holochain_client/CHANGELOG.md#0.8.0-dev.25)

## [holochain-0.6.0-dev.28](crates/holochain/CHANGELOG.md#0.6.0-dev.28)

- **BREAKING CHANGE** Removed the hdk host function `version`, which was not implemented.
- **BREAKING CHANGE** Removed the following public functions, types and enum variants that were not implemented or not used:
  - `holochain_cascade`
    - `CascadeError::RecordGroupError`
  - `holochain_integrity_types`
    - `UpdateAction`
    - `DeleteAction`
    - `agent_state_mut`
    - `signature_mut`
    - `WeighInput`
    - `Record::as_entry_mut`
    - `RequiredValidationType`
  - `holochain_sqlite`
    - `_check_migrations`
    - `DatabaseError::EnvironmentDoubleInitialized` \\
    - `DatabaseError::NoPrivateDb`
  - `holochain_state`
    - `SourceChainError::MissingHead`
    - `SourceChainError::MalformedEntry`
    - `SourceChainError::InvalidPreviousAction`
    - `SourceChainError::InvalidLink`
    - `SourceChainError::ScratchNotFresh`
    - `SourceChainError::RecordMissing`
    - `SourceChainError::RecordGroupError`
    - `Scratch::num_actions`
  - `holochain_types`
    - `InstalledCell::into_id`
    - `InstalledCell::into_role_name`
    - `InstalledCell::as_id`
    - `InstalledCell::as_role_name`
    - `AutonomicProcess`
    - `first`
    - `first_ref`
    - `second`
    - `second_ref`
    - `swap2`
    - `transpose`
    - `DhtOpLite::fetch_dependency_hashes`
    - `produce_op_lites_from_record_group`
    - `produce_op_lites_from_parts`
    - `RecordGroupError`
    - `ZomeTypesError::MissingZomeType`
    - `GetLinksResponse`
    - `WireRecord`
    - `RecordGroup`
    - `GetRecordResponse`
    - `RawGetEntryResponse`
    - `FakeProperties`
  - `holochain_zome_types`
    - `DeterministicGetAgentActivityFilter`
    - `DeterministicGetAgentActivityResponse`
    - `InlineZomeError::NoSuchCallback`
    - `EntryDhtStatus::Pending`
    - `EntryDhtStatus::Rejected`
    - `EntryDhtStatus::Abandoned`
    - `EntryDhtStatus::Conflict`
    - `EntryDhtStatus::Withdrawn`
    - `EntryDhtStatus::Purged`
    - `ZomeApiVersion`
  - `holochain`
    - `TaskManagerError::TaskManagerFailedToStart`
    - `TaskManagerClient::stop_all_tasks`
    - `PendingJoinReason`
    - `ConductorApiError::ZomeCallCellMismatch`
    - `EntryDefStoreError::TooManyEntryDefs`
    - `ConductorError::CellNotInitialized`
    - `ConductorError::ConfigError`
    - `ConductorError::AppInterfaceIdCollision`
    - `ConductorError::AppNotRunning`
    - `ConductorError::NoConfigPath`
    - `ConductorError::MissingTrigger`
    - `RibosomeError::InvalidCloneTarget`
    - `check_spam`
    - `ValidationDependencies::get_network_fetched_hashes`
  - `hc_sandbox`
    - `parse_dnas`
  - `holochain_keystore`
    - `spawn_real_or_mock_keystore`
    - `RealOrMockKeystore`
    - `MockLairControl`
  - `hc_demo_cli`
    - `BUILD_MODE`
  - `holochain_chc`
    - `records_from_actions_and_entries`
  - `holochain_util`
    - `run_on`

## [holochain\_cascade-0.6.0-dev.28](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.28)

## [holochain\_conductor\_config-0.6.0-dev.28](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.28)

## [holochain\_test\_wasm\_common-0.6.0-dev.21](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_wasm\_test\_utils-0.6.0-dev.28](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.28)

## [holochain\_websocket-0.6.0-dev.28](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.28)

## [hdk-0.6.0-dev.21](crates/hdk/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_conductor\_api-0.6.0-dev.28](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.28)

## [holochain\_p2p-0.6.0-dev.28](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.28)

## [hdi-0.7.0-dev.18](crates/hdi/CHANGELOG.md#0.7.0-dev.18)

## [holochain\_state-0.6.0-dev.28](crates/holochain_state/CHANGELOG.md#0.6.0-dev.28)

## [hdk\_derive-0.6.0-dev.17](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_chc-0.3.0-dev.28](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.28)

## [holochain\_state\_types-0.6.0-dev.17](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_types-0.6.0-dev.28](crates/holochain_types/CHANGELOG.md#0.6.0-dev.28)

## [holochain\_keystore-0.6.0-dev.20](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_sqlite-0.6.0-dev.27](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.27)

## [mr\_bundle-0.6.0-dev.8](crates/mr_bundle/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_zome\_types-0.6.0-dev.20](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_integrity\_types-0.6.0-dev.17](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.17)

## [holo\_hash-0.6.0-dev.16](crates/holo_hash/CHANGELOG.md#0.6.0-dev.16)

## [fixt-0.6.0-dev.7](crates/fixt/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_util-0.6.0-dev.5](crates/holochain_util/CHANGELOG.md#0.6.0-dev.5)

# 20251003.210036

## [hcterm-0.6.0-dev.27](crates/hcterm/CHANGELOG.md#0.6.0-dev.27)

## [holochain\_cli-0.6.0-dev.27](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.27)

## [holochain\_cli\_bundle-0.6.0-dev.27](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.27)

## [holochain\_cli\_sandbox-0.6.0-dev.27](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.27)

## [holochain\_client-0.8.0-dev.24](crates/holochain_client/CHANGELOG.md#0.8.0-dev.24)

## [holochain-0.6.0-dev.27](crates/holochain/CHANGELOG.md#0.6.0-dev.27)

## [holochain\_cascade-0.6.0-dev.27](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.27)

## [holochain\_conductor\_config-0.6.0-dev.27](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.27)

## [holochain\_wasm\_test\_utils-0.6.0-dev.27](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.27)

## [holochain\_websocket-0.6.0-dev.27](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.27)

## [holochain\_conductor\_api-0.6.0-dev.27](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.27)

## [holochain\_p2p-0.6.0-dev.27](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.27)

## [holochain\_state-0.6.0-dev.27](crates/holochain_state/CHANGELOG.md#0.6.0-dev.27)

## [holochain\_chc-0.3.0-dev.27](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.27)

## [holochain\_types-0.6.0-dev.27](crates/holochain_types/CHANGELOG.md#0.6.0-dev.27)

## [holochain\_sqlite-0.6.0-dev.26](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.26)

# 20251003.142509

## [hcterm-0.6.0-dev.26](crates/hcterm/CHANGELOG.md#0.6.0-dev.26)

## [holochain\_cli-0.6.0-dev.26](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.26)

## [holochain\_cli\_bundle-0.6.0-dev.26](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.26)

## [holochain\_cli\_sandbox-0.6.0-dev.26](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.26)

## [holochain\_client-0.8.0-dev.23](crates/holochain_client/CHANGELOG.md#0.8.0-dev.23)

## [holochain-0.6.0-dev.26](crates/holochain/CHANGELOG.md#0.6.0-dev.26)

## [holochain\_cascade-0.6.0-dev.26](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.26)

- Refactor `merge_bounded_agent_activity_responses` to reduce unnecessary cloning which significantly improves performance ([\#5312](https://github.com/holochain/holochain/pull/5312))

## [holochain\_conductor\_config-0.6.0-dev.26](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.26)

## [holochain\_wasm\_test\_utils-0.6.0-dev.26](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.26)

## [holochain\_websocket-0.6.0-dev.26](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.26)

## [holochain\_conductor\_api-0.6.0-dev.26](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.26)

## [holochain\_p2p-0.6.0-dev.26](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.26)

## [holochain\_state-0.6.0-dev.26](crates/holochain_state/CHANGELOG.md#0.6.0-dev.26)

## [holochain\_chc-0.3.0-dev.26](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.26)

## [holochain\_types-0.6.0-dev.26](crates/holochain_types/CHANGELOG.md#0.6.0-dev.26)

## [holochain\_sqlite-0.6.0-dev.25](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.25)

# 20251002.102845

## [hc\_service\_check-0.3.0-dev.6](crates/hc_service_check/CHANGELOG.md#0.3.0-dev.6)

## [hcterm-0.6.0-dev.25](crates/hcterm/CHANGELOG.md#0.6.0-dev.25)

## [holochain\_cli-0.6.0-dev.25](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.25)

## [holochain\_cli\_bundle-0.6.0-dev.25](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.25)

## [holochain\_cli\_sandbox-0.6.0-dev.25](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.25)

## [holochain\_client-0.8.0-dev.22](crates/holochain_client/CHANGELOG.md#0.8.0-dev.22)

## [holochain-0.6.0-dev.25](crates/holochain/CHANGELOG.md#0.6.0-dev.25)

- Update the Lair keystore dependency to require 0.6.3, which is not a functional change but eliminates multiple unmaintained dependencies. \#5317
- **BREAKING CHANGE**: Dependency updates mean that Holochain now requires Rust 1.88 or later. \#5317

## [holochain\_cascade-0.6.0-dev.25](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.25)

## [holochain\_conductor\_config-0.6.0-dev.25](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.25)

## [holochain\_test\_wasm\_common-0.6.0-dev.20](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_wasm\_test\_utils-0.6.0-dev.25](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.25)

## [holochain\_websocket-0.6.0-dev.25](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.25)

## [hdk-0.6.0-dev.20](crates/hdk/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_conductor\_api-0.6.0-dev.25](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.25)

## [holochain\_p2p-0.6.0-dev.25](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.25)

- Add index to database field `peer_meta.expires_at` to improve  get query performance ([\#5318](https://github.com/holochain/holochain/pull/5318))

## [hdi-0.7.0-dev.17](crates/hdi/CHANGELOG.md#0.7.0-dev.17)

## [holochain\_state-0.6.0-dev.25](crates/holochain_state/CHANGELOG.md#0.6.0-dev.25)

## [hdk\_derive-0.6.0-dev.16](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_chc-0.3.0-dev.25](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.25)

## [holochain\_state\_types-0.6.0-dev.16](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_types-0.6.0-dev.25](crates/holochain_types/CHANGELOG.md#0.6.0-dev.25)

## [holochain\_keystore-0.6.0-dev.19](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_sqlite-0.6.0-dev.24](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.24)

## [mr\_bundle-0.6.0-dev.7](crates/mr_bundle/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_trace-0.6.0-dev.4](crates/holochain_trace/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_zome\_types-0.6.0-dev.19](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_integrity\_types-0.6.0-dev.16](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_nonce-0.6.0-dev.5](crates/holochain_nonce/CHANGELOG.md#0.6.0-dev.5)

## [holo\_hash-0.6.0-dev.15](crates/holo_hash/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_timestamp-0.6.0-dev.4](crates/holochain_timestamp/CHANGELOG.md#0.6.0-dev.4)

## [fixt-0.6.0-dev.6](crates/fixt/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_util-0.6.0-dev.4](crates/holochain_util/CHANGELOG.md#0.6.0-dev.4)

# 20251001.001313

## [hcterm-0.6.0-dev.24](crates/hcterm/CHANGELOG.md#0.6.0-dev.24)

## [holochain\_cli-0.6.0-dev.24](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.24)

## [holochain\_cli\_bundle-0.6.0-dev.24](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.24)

## [holochain\_cli\_sandbox-0.6.0-dev.24](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.24)

## [holochain\_client-0.8.0-dev.21](crates/holochain_client/CHANGELOG.md#0.8.0-dev.21)

## [holochain-0.6.0-dev.24](crates/holochain/CHANGELOG.md#0.6.0-dev.24)

- Switch from the unmaintained `structopt` library to the maintained `clap` library in the Holochain conductor CLI. \#5316
- **BREAKING CHANGE**: Remove the NetId hash types from the `holo_hash` crate. These were added speculatively and are not used for anything. \#5306
- Remove the NetIdHash types from the `holo_hash` crate. These were added speculatively and are not used for anything. \#5306
- Permit `must_get_valid_record` to retrieve data from the network when called from a coordinator zome. \#5304
- Remove agents from peer store when they are blocked.
- Refactor HDK call `block_agent` to use `HolochainP2pActor::block`.

## [holochain\_cascade-0.6.0-dev.24](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.24)

## [holochain\_conductor\_config-0.6.0-dev.24](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.24)

## [holochain\_metrics-0.6.0-dev.4](crates/holochain_metrics/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_test\_wasm\_common-0.6.0-dev.19](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_wasm\_test\_utils-0.6.0-dev.24](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.24)

## [holochain\_websocket-0.6.0-dev.24](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.24)

## [hdk-0.6.0-dev.19](crates/hdk/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_conductor\_api-0.6.0-dev.24](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.24)

## [holochain\_p2p-0.6.0-dev.24](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.24)

## [hdi-0.7.0-dev.16](crates/hdi/CHANGELOG.md#0.7.0-dev.16)

## [holochain\_state-0.6.0-dev.24](crates/holochain_state/CHANGELOG.md#0.6.0-dev.24)

## [hdk\_derive-0.6.0-dev.15](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_chc-0.3.0-dev.24](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.24)

## [holochain\_state\_types-0.6.0-dev.15](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_types-0.6.0-dev.24](crates/holochain_types/CHANGELOG.md#0.6.0-dev.24)

## [holochain\_keystore-0.6.0-dev.18](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_sqlite-0.6.0-dev.23](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_trace-0.6.0-dev.3](crates/holochain_trace/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_zome\_types-0.6.0-dev.18](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_integrity\_types-0.6.0-dev.15](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_nonce-0.6.0-dev.4](crates/holochain_nonce/CHANGELOG.md#0.6.0-dev.4)

## [holo\_hash-0.6.0-dev.14](crates/holo_hash/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_secure\_primitive-0.6.0-dev.2](crates/holochain_secure_primitive/CHANGELOG.md#0.6.0-dev.2)

## [fixt-0.6.0-dev.5](crates/fixt/CHANGELOG.md#0.6.0-dev.5)

# 20250924.001733

## [hcterm-0.6.0-dev.23](crates/hcterm/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_cli-0.6.0-dev.23](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_cli\_bundle-0.6.0-dev.23](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_cli\_sandbox-0.6.0-dev.23](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_client-0.8.0-dev.20](crates/holochain_client/CHANGELOG.md#0.8.0-dev.20)

## [holochain-0.6.0-dev.23](crates/holochain/CHANGELOG.md#0.6.0-dev.23)

- Support binding admin and app websocket interfaces on designated listen addresses. \#5271
- Remove obsolete kitsune\_p2p types that were used with the previous version of kitsune.
- Add tests for filtered `AgentInfo` calls. \#5293

## [holochain\_cascade-0.6.0-dev.23](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_conductor\_config-0.6.0-dev.23](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_test\_wasm\_common-0.6.0-dev.18](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_wasm\_test\_utils-0.6.0-dev.23](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_websocket-0.6.0-dev.23](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.23)

## [hdk-0.6.0-dev.18](crates/hdk/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_conductor\_api-0.6.0-dev.23](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_p2p-0.6.0-dev.23](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_state-0.6.0-dev.23](crates/holochain_state/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_chc-0.3.0-dev.23](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.23)

## [holochain\_types-0.6.0-dev.23](crates/holochain_types/CHANGELOG.md#0.6.0-dev.23)

## [holochain\_keystore-0.6.0-dev.17](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_sqlite-0.6.0-dev.22](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.22)

## [holochain\_zome\_types-0.6.0-dev.17](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.17)

# 20250917.001123

## [hcterm-0.6.0-dev.22](crates/hcterm/CHANGELOG.md#0.6.0-dev.22)

## [holochain\_cli-0.6.0-dev.22](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.22)

## [holochain\_cli\_bundle-0.6.0-dev.22](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.22)

## [holochain\_cli\_sandbox-0.6.0-dev.22](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.22)

## [holochain\_client-0.8.0-dev.19](crates/holochain_client/CHANGELOG.md#0.8.0-dev.19)

## [holochain-0.6.0-dev.22](crates/holochain/CHANGELOG.md#0.6.0-dev.22)

- Add query `are_all_blocked`, taking a vector of `BlockTargetId`s, to `holochain_state`.
- Upgrade to kitsune2 0.3.0.
- Deprecate `BlockTarget::NodeDna` and `BlockTarget::Node`. These block variants are not currently respected and will be removed with the 0.6.0 minor release.

## [holochain\_cascade-0.6.0-dev.22](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.22)

## [holochain\_conductor\_config-0.6.0-dev.22](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.22)

## [holochain\_metrics-0.6.0-dev.3](crates/holochain_metrics/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_test\_wasm\_common-0.6.0-dev.17](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_wasm\_test\_utils-0.6.0-dev.22](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.22)

## [holochain\_websocket-0.6.0-dev.22](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.22)

## [hdk-0.6.0-dev.17](crates/hdk/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_conductor\_api-0.6.0-dev.22](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.22)

## [holochain\_p2p-0.6.0-dev.22](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.22)

## [hdi-0.7.0-dev.15](crates/hdi/CHANGELOG.md#0.7.0-dev.15)

## [holochain\_state-0.6.0-dev.22](crates/holochain_state/CHANGELOG.md#0.6.0-dev.22)

## [hdk\_derive-0.6.0-dev.14](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_chc-0.3.0-dev.22](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.22)

## [holochain\_state\_types-0.6.0-dev.14](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_types-0.6.0-dev.22](crates/holochain_types/CHANGELOG.md#0.6.0-dev.22)

## [holochain\_keystore-0.6.0-dev.16](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_sqlite-0.6.0-dev.21](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.21)

- fix: ensure panic hook prints payload information. [\#5282](https://github.com/holochain/holochain/issues/5282)

## [holochain\_zome\_types-0.6.0-dev.16](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_integrity\_types-0.6.0-dev.14](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.14)

## [holo\_hash-0.6.0-dev.13](crates/holo_hash/CHANGELOG.md#0.6.0-dev.13)

# 20250910.001116

## [hcterm-0.6.0-dev.21](crates/hcterm/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_cli-0.6.0-dev.21](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_cli\_bundle-0.6.0-dev.21](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_cli\_sandbox-0.6.0-dev.21](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_client-0.8.0-dev.18](crates/holochain_client/CHANGELOG.md#0.8.0-dev.18)

## [holochain-0.6.0-dev.21](crates/holochain/CHANGELOG.md#0.6.0-dev.21)

- Validate warrants in the sys validation workflow. \#5249
- Upgrade `syn` to `2.0` and `darling` to `0.21.3`. \#4446
- Mark `schedule` host fn as stable in code. \#5240
- Upgrade `strum` and `strum_macros` to `0.27.x`. \#4447
- Add tests for scheduling persisted functions across multiple cells.
- Remove unused enum variant `Infallible` from `StateMutationError`. \#5270

## [holochain\_cascade-0.6.0-dev.21](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_conductor\_config-0.6.0-dev.21](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_test\_wasm\_common-0.6.0-dev.16](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_wasm\_test\_utils-0.6.0-dev.21](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_websocket-0.6.0-dev.21](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.21)

## [hdk-0.6.0-dev.16](crates/hdk/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_conductor\_api-0.6.0-dev.21](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_p2p-0.6.0-dev.21](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.21)

## [hdi-0.7.0-dev.14](crates/hdi/CHANGELOG.md#0.7.0-dev.14)

## [holochain\_state-0.6.0-dev.21](crates/holochain_state/CHANGELOG.md#0.6.0-dev.21)

## [hdk\_derive-0.6.0-dev.13](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_chc-0.3.0-dev.21](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.21)

## [holochain\_state\_types-0.6.0-dev.13](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_types-0.6.0-dev.21](crates/holochain_types/CHANGELOG.md#0.6.0-dev.21)

## [holochain\_keystore-0.6.0-dev.15](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_sqlite-0.6.0-dev.20](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_zome\_types-0.6.0-dev.15](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_integrity\_types-0.6.0-dev.13](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.13)

## [holo\_hash-0.6.0-dev.12](crates/holo_hash/CHANGELOG.md#0.6.0-dev.12)

## [fixt-0.6.0-dev.4](crates/fixt/CHANGELOG.md#0.6.0-dev.4)

# 20250903.151756

## [hcterm-0.6.0-dev.20](crates/hcterm/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_cli-0.6.0-dev.20](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_cli\_bundle-0.6.0-dev.20](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_cli\_sandbox-0.6.0-dev.20](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_client-0.8.0-dev.17](crates/holochain_client/CHANGELOG.md#0.8.0-dev.17)

## [holochain-0.6.0-dev.20](crates/holochain/CHANGELOG.md#0.6.0-dev.20)

- Add a new `copy_cached_op_to_dht` function to `holochain_state`. \#5252
- Add a new function `get_dht_op_validation_state` to `holochain_state` for checking the state of a DHT op. \#5246
- Fix a reference to a method that no longer exists in the conductor documentation `list_dnas` -\> `list_dna_hashes`. \#5245
- Remove generic type parameters in `SysValDeps` and related types that are always used with the default types. \#5245
- Add tests for `publish_query` to ensure that chain ops and warrant ops pending publish are counted correctly.

## [holochain\_cascade-0.6.0-dev.20](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_conductor\_config-0.6.0-dev.20](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_wasm\_test\_utils-0.6.0-dev.20](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_websocket-0.6.0-dev.20](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_conductor\_api-0.6.0-dev.20](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_p2p-0.6.0-dev.20](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_state-0.6.0-dev.20](crates/holochain_state/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_chc-0.3.0-dev.20](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.20)

## [holochain\_types-0.6.0-dev.20](crates/holochain_types/CHANGELOG.md#0.6.0-dev.20)

## [holochain\_sqlite-0.6.0-dev.19](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.19)

# 20250827.001211

## [hcterm-0.6.0-dev.19](crates/hcterm/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_cli-0.6.0-dev.19](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_cli\_bundle-0.6.0-dev.19](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_cli\_sandbox-0.6.0-dev.19](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_client-0.8.0-dev.16](crates/holochain_client/CHANGELOG.md#0.8.0-dev.16)

## [holochain-0.6.0-dev.19](crates/holochain/CHANGELOG.md#0.6.0-dev.19)

- Changed holochain\_metrics dashboards to match available metrics.
- Internal refactor to remove the `same_dht` field of `SysValDeps`. This field was redundant because the `SysValDeps` are always for the same DHT as the cell they are part of. \#5243
- **BREAKING CHANGE**: The agent activity response has been changed to return warrants as a `Vec<SignedWarrant>` instead of a `Vec<Warrant>`. This change ensures that warrant integrity can be checked and discovered warrants can be validated. Note that this also affects the HDK’s `get_agent_activity` function which will now also return `SignedWarrant`s instead of `Warrant`s. \#5237
- **BREAKING CHANGE**: Move `ChainOpType` from `holochain_types` to `holochain_zome_types`. \#5236
- **BREAKING CHANGE**: Remove the `SysValDeps` typedef and use instead `Vec<ActionHash>` in the few places that was used. \#5236
- **BREAKING CHANGE**: Modify the fields of `ChainIntegrityWarrant::ChainIntegrityWarrant` to add a `ChainOpType` field which allows just one op type to be validated when checking the warrant. \#5236
- Changed `schedule` host fn unit tests to integration tests.
- **BREAKING CHANGE**: Deprecate `AppManifest::UseExisting`. For late binding, update the coordinators of a DNA. For calling cells of other apps, bridge calls can be used.
- Fix: Unschedule already scheduled persisted functions on error or when the schedule is set to `None`.
- Refactor: When representative agent is missing, skip app validation workflow instead of panicking.
- Fix: Return an error with an `Invalid` result from `must_get_valid_record` when a record that is invalid is found. Previously the error returned indicated `UnresolvedDependencies`.

## [holochain\_cascade-0.6.0-dev.19](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_conductor\_config-0.6.0-dev.19](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_metrics-0.6.0-dev.2](crates/holochain_metrics/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_test\_wasm\_common-0.6.0-dev.15](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_wasm\_test\_utils-0.6.0-dev.19](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_websocket-0.6.0-dev.19](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.19)

## [hdk-0.6.0-dev.15](crates/hdk/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_conductor\_api-0.6.0-dev.19](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_p2p-0.6.0-dev.19](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.19)

## [hdi-0.7.0-dev.13](crates/hdi/CHANGELOG.md#0.7.0-dev.13)

## [holochain\_state-0.6.0-dev.19](crates/holochain_state/CHANGELOG.md#0.6.0-dev.19)

## [hdk\_derive-0.6.0-dev.12](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_chc-0.3.0-dev.19](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.19)

## [holochain\_state\_types-0.6.0-dev.12](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_types-0.6.0-dev.19](crates/holochain_types/CHANGELOG.md#0.6.0-dev.19)

## [holochain\_keystore-0.6.0-dev.14](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_sqlite-0.6.0-dev.18](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.18)

## [mr\_bundle-0.6.0-dev.6](crates/mr_bundle/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_trace-0.6.0-dev.2](crates/holochain_trace/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_zome\_types-0.6.0-dev.14](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_integrity\_types-0.6.0-dev.12](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_nonce-0.6.0-dev.3](crates/holochain_nonce/CHANGELOG.md#0.6.0-dev.3)

## [holo\_hash-0.6.0-dev.11](crates/holo_hash/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_timestamp-0.6.0-dev.3](crates/holochain_timestamp/CHANGELOG.md#0.6.0-dev.3)

## [fixt-0.6.0-dev.3](crates/fixt/CHANGELOG.md#0.6.0-dev.3)

# 20250820.001144

## [hc\_service\_check-0.3.0-dev.5](crates/hc_service_check/CHANGELOG.md#0.3.0-dev.5)

## [hcterm-0.6.0-dev.18](crates/hcterm/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_cli-0.6.0-dev.18](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_cli\_bundle-0.6.0-dev.18](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_cli\_sandbox-0.6.0-dev.18](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_client-0.8.0-dev.15](crates/holochain_client/CHANGELOG.md#0.8.0-dev.15)

## [holochain-0.6.0-dev.18](crates/holochain/CHANGELOG.md#0.6.0-dev.18)

- Add support for writing metrics to InfluxDB file on disk.
- Add tests for the `schedule` host fn
- Fix: `hc-sandbox run` dedupes indices before proceeding.
- Update Kitsune2 to 0.2.15 and tx5 to 0.7.1 to get various bugfixes.
- As part of the tx5 update, go-pion has been upgraded to v4, and as part of the Kitsune2 update, there are now features to allow either libdatachannel or go-pion to be used as the WebRTC backend. The default is still libdatachannel.
- **BREAKING CHANGE**: Deprecate `RoleSettings::UseExisting`. For late binding, update the coordinators of a DNA. For calling cells of other apps, bridge calls can be used.
- **BREAKING CHANGE**: Host function `call` returns a specific error when calling another cell by cell ID that cannot be found.

## [holochain\_cascade-0.6.0-dev.18](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_conductor\_config-0.6.0-dev.18](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_metrics-0.6.0-dev.1](crates/holochain_metrics/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_test\_wasm\_common-0.6.0-dev.14](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_wasm\_test\_utils-0.6.0-dev.18](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_websocket-0.6.0-dev.18](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.18)

## [hdk-0.6.0-dev.14](crates/hdk/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_conductor\_api-0.6.0-dev.18](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_p2p-0.6.0-dev.18](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.18)

## [hdi-0.7.0-dev.12](crates/hdi/CHANGELOG.md#0.7.0-dev.12)

## [holochain\_state-0.6.0-dev.18](crates/holochain_state/CHANGELOG.md#0.6.0-dev.18)

## [hdk\_derive-0.6.0-dev.11](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_chc-0.3.0-dev.18](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.18)

## [holochain\_state\_types-0.6.0-dev.11](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_types-0.6.0-dev.18](crates/holochain_types/CHANGELOG.md#0.6.0-dev.18)

## [holochain\_keystore-0.6.0-dev.13](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_sqlite-0.6.0-dev.17](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_zome\_types-0.6.0-dev.13](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_integrity\_types-0.6.0-dev.11](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.11)

## [holo\_hash-0.6.0-dev.10](crates/holo_hash/CHANGELOG.md#0.6.0-dev.10)

# 20250813.001217

## [hcterm-0.6.0-dev.17](crates/hcterm/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_cli-0.6.0-dev.17](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_cli\_bundle-0.6.0-dev.17](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_cli\_sandbox-0.6.0-dev.17](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_client-0.8.0-dev.14](crates/holochain_client/CHANGELOG.md#0.8.0-dev.14)

## [holochain-0.6.0-dev.17](crates/holochain/CHANGELOG.md#0.6.0-dev.17)

- Move the logic of adding `DnaFile`s to the dna files cache upon installing apps in a `SweetConductor` up to the `SweetConductor`’s `install_app()` method to ensure that `DnaFile`s also get added to the cache if the `install_app()` method is being used directly.
- Add an `update_coordinators()` method to the `SweetConductor` that also updates the `DnaFile` associated with the cell whose coordinators got updated in the `SweetConductor`’s dna files cache.
- **BREAKING CHANGE** The field `dna_hash: DnaHash` in the `UpdateCoordinatorsPayload` of the `UpdateCoordinators` admin call is replaced with a field `cell_id: CellId` ([\#5189](https://github.com/holochain/holochain/pull/5189)).
- **BREAKING CHANGE** The admin call `GetDnaDefinition` now takes a `CellId` as argument instead of a `DnaHash` because there can be two identical DNAs for different agents in the conductor and they were not looked up correctly prior to this change ([\#5189](https://github.com/holochain/holochain/pull/5189)).
- Fixed issue [\#2145](https://github.com/holochain/holochain/issues/2145) in ([\#5189](https://github.com/holochain/holochain/pull/5189)) by
  - indexing Ribosomes by cell id instead of by dna hash in the in-memory RibosomeStore
  - indexing DnaFiles by cell id instead of by dna hash in the DnaDef database on disk
  - fixing the update\_coordinators() method in the conductor and the associated SQL query to actually update DnaDef’s in the database if a DnaDef already exists in the database for the given cell id.
- Panic when attempting to bundle a dna from a DnaFile with inline zomes or when attempting to construct a dna manifest from a DnaDef with inline zomes ([\#5185](https://github.com/holochain/holochain/issues/5185)).
- Refactor chain head coordinator related tests to not rely on the ability to install dnas by specifying the `installed_hash` in the manifest only ([\#5185](https://github.com/holochain/holochain/issues/5185)).
- **BREAKING CHANGE** Remove support for installing a dna (as part of an app) only by specifying an `installed_hash` and without bundling the actual dna code ([\#5185](https://github.com/holochain/holochain/issues/5185)).

## [holochain\_cascade-0.6.0-dev.17](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_conductor\_config-0.6.0-dev.17](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_test\_wasm\_common-0.6.0-dev.13](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_wasm\_test\_utils-0.6.0-dev.17](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_websocket-0.6.0-dev.17](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.17)

## [hdk-0.6.0-dev.13](crates/hdk/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_conductor\_api-0.6.0-dev.17](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_p2p-0.6.0-dev.17](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_state-0.6.0-dev.17](crates/holochain_state/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_chc-0.3.0-dev.17](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.17)

## [holochain\_types-0.6.0-dev.17](crates/holochain_types/CHANGELOG.md#0.6.0-dev.17)

## [holochain\_sqlite-0.6.0-dev.16](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.16)

# 20250806.001301

## [hcterm-0.6.0-dev.16](crates/hcterm/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_cli-0.6.0-dev.16](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_cli\_bundle-0.6.0-dev.16](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_cli\_sandbox-0.6.0-dev.16](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_client-0.8.0-dev.13](crates/holochain_client/CHANGELOG.md#0.8.0-dev.13)

## [holochain-0.6.0-dev.16](crates/holochain/CHANGELOG.md#0.6.0-dev.16)

- Removed redundant usages of `register_dna()` in test code and removed unused test utils ([\#5174](https://github.com/holochain/holochain/pull/5174)).
- Fixes the type of the `expires_at` field in `PeerMetaInfo` returned by the admin API from `Timestamp` to `Option<Timestamp>` ([\#5183](https://github.com/holochain/holochain/pull/5183)).
- **BREAKING CHANGE**: The admin call `RegisterDna` has been removed ([\#5175](https://github.com/holochain/holochain/pull/5175))
- As part of the fix below, the Holo hash method `to_k2_op` on a DhtOpHash` has been deprecated and replaced with  `to\_located\_k2\_op\_id\`.
- Fixes a bug where the wrong DhtOp location was reported to Kitsune2. This resulted in conductors not being able to sync with each other. This change can upgrade existing conductors and new data should sync correctly. However, part of the DHT model gets persisted and to fix bad data in the persisted model, the model has to be wiped and rebuilt. This will result in a short startup delay when upgrading to this version. After the first startup, the startup time should be back to normal.

## [holochain\_cascade-0.6.0-dev.16](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_conductor\_config-0.6.0-dev.16](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_test\_wasm\_common-0.6.0-dev.12](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_wasm\_test\_utils-0.6.0-dev.16](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_websocket-0.6.0-dev.16](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.16)

## [hdk-0.6.0-dev.12](crates/hdk/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_conductor\_api-0.6.0-dev.16](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_p2p-0.6.0-dev.16](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.16)

## [hdi-0.7.0-dev.11](crates/hdi/CHANGELOG.md#0.7.0-dev.11)

## [holochain\_state-0.6.0-dev.16](crates/holochain_state/CHANGELOG.md#0.6.0-dev.16)

## [hdk\_derive-0.6.0-dev.10](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.10)

## [holochain\_chc-0.3.0-dev.16](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.16)

## [holochain\_state\_types-0.6.0-dev.10](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.10)

## [holochain\_types-0.6.0-dev.16](crates/holochain_types/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_keystore-0.6.0-dev.12](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_sqlite-0.6.0-dev.15](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_zome\_types-0.6.0-dev.12](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_integrity\_types-0.6.0-dev.10](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.10)

## [holo\_hash-0.6.0-dev.9](crates/holo_hash/CHANGELOG.md#0.6.0-dev.9)

# 20250730.001323

## [hcterm-0.6.0-dev.15](crates/hcterm/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_cli-0.6.0-dev.15](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_cli\_bundle-0.6.0-dev.15](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_cli\_sandbox-0.6.0-dev.15](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_client-0.8.0-dev.12](crates/holochain_client/CHANGELOG.md#0.8.0-dev.12)

## [holochain-0.6.0-dev.15](crates/holochain/CHANGELOG.md#0.6.0-dev.15)

- Replace `Conductor::remove_dangling_cells` method with methods that remove the cells specific to the app and delete their databases.
- **BREAKING CHANGE**: Remove unused field `ConductorBuilder::state`.
- Remove network joining timeout. This used to work with the previous version of kitsune, but now all the `join` call does is to join the local peer store which is a matter of acquiring a write lock on a mutex and doesn’t indicate whether publishing the agent info to the peer store and the bootstrap has been successful.
- **BREAKING CHANGE**: Remove unused function `get_dependency_apps`.
- **BREAKING CHANGE**: Rename `AgentMetaInfo` to `PeerMetaInfo` since the info returns meta data for potentially multiple agents at a given peer URL ([\#5164](https://github.com/holochain/holochain/pull/5164)).

## [holochain\_cascade-0.6.0-dev.15](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_conductor\_config-0.6.0-dev.15](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_wasm\_test\_utils-0.6.0-dev.15](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_websocket-0.6.0-dev.15](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_conductor\_api-0.6.0-dev.15](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_p2p-0.6.0-dev.15](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_state-0.6.0-dev.15](crates/holochain_state/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_chc-0.3.0-dev.15](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.15)

## [holochain\_types-0.6.0-dev.15](crates/holochain_types/CHANGELOG.md#0.6.0-dev.15)

# 20250723.001249

## [hcterm-0.6.0-dev.14](crates/hcterm/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_cli-0.6.0-dev.14](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_cli\_bundle-0.6.0-dev.14](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_cli\_sandbox-0.6.0-dev.14](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_client-0.8.0-dev.11](crates/holochain_client/CHANGELOG.md#0.8.0-dev.11)

## [holochain-0.6.0-dev.14](crates/holochain/CHANGELOG.md#0.6.0-dev.14)

- Refactor conductor methods `enable_app`, `disable_app`, `uninstall_app` and `initialize_conductor` to directly manage cells instead of using state machine code.
- **BREAKING CHANGE**: `AdminRequest::EnableApp` fails when creating the app’s cells fails and returns the first error that occurred. In case of success the enabled app info is returned.
- Remove state machine functions from conductor, which have been replaced by functions that process the necessary steps directly.
- **BREAKING CHANGE**: Use `AppStatus` in favor of `AppInfoStatus` in `AppResponse::AppInfo`.
- Remove app status transition functions and `AppInfoStatus`.
- **BREAKING CHANGE**: Remove types `EnabledApp` and `DisabledApp` in favor of `InstalledApp` to reduce app handling complexity.
- **BREAKING CHANGE**: Replace and remove legacy constructor for `InstalledAppCommon`.

## [holochain\_cascade-0.6.0-dev.14](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_conductor\_config-0.6.0-dev.14](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_test\_wasm\_common-0.6.0-dev.11](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_wasm\_test\_utils-0.6.0-dev.14](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_websocket-0.6.0-dev.14](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.14)

## [hdk-0.6.0-dev.11](crates/hdk/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_conductor\_api-0.6.0-dev.14](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.14)

- Added `AdminRequest::RevokeZomeCallCapability` and `AdminResponse::ZomeCallCapabilityRevoked` to implement an admin API endpoint to revoke capability grants. [Issue 4596](https://github.com/holochain/holochain/issues/4596)
- **BREAKING CHANGE**: Changed the type of `AdminResponse::CapabilityGrantsInfo` to a `Vec<(CellId, Vec<CapGrantInfo>)>` instead of a `HashMap<CellId, Vec<CapGrantInfo>>`; this is to make it work with JSON encoding, which does not support maps with non-string tuple keys.
- **BREAKING CHANGE**: the type of `AdminResponse::ZomeCallCapabilityGranted` has been changed from `()` to `ActionHash`. This has been done to make it easier to know the `ActionHash` of the grant in case you want to revoke it later.

## [holochain\_p2p-0.6.0-dev.14](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.14)

## [hdi-0.7.0-dev.10](crates/hdi/CHANGELOG.md#0.7.0-dev.10)

- **BREAKING CHANGE** [PR \#5129](https://github.com/holochain/holochain/pull/5129): Removed `hash` function from host functions. Use the `hash_action` and `hash_entry` functions from `HDI` instead.

## [holochain\_state-0.6.0-dev.14](crates/holochain_state/CHANGELOG.md#0.6.0-dev.14)

## [hdk\_derive-0.6.0-dev.9](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_chc-0.3.0-dev.14](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.14)

## [holochain\_state\_types-0.6.0-dev.9](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_types-0.6.0-dev.14](crates/holochain_types/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_keystore-0.6.0-dev.11](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_sqlite-0.6.0-dev.14](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.14)

## [holochain\_zome\_types-0.6.0-dev.11](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_integrity\_types-0.6.0-dev.9](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.9)

- **BREAKING**: Rename enum `ChainFilters` to `LimitConditions`
- **BREAKING**: Rename enum variant `LimitConditions::Until` to `LimitConditions:UntilHash`
- **BREAKING**: Add enum variant `UntilTimestamp` to `LimitConditions`
- **BREAKING**: Replace enum variant `LimitConditions::Both` with `LimitConditions::Multiple`

# 20250716.001240

## [hcterm-0.6.0-dev.13](crates/hcterm/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_cli-0.6.0-dev.13](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_cli\_bundle-0.6.0-dev.13](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_cli\_sandbox-0.6.0-dev.13](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_client-0.8.0-dev.10](crates/holochain_client/CHANGELOG.md#0.8.0-dev.10)

## [holochain-0.6.0-dev.13](crates/holochain/CHANGELOG.md#0.6.0-dev.13)

- **BREAKING CHANGE**: Remove `pause_app` and `Paused` state from conductor. Pausing an app was used when enabling an app partially failed and could be re-attempted. Now the app is only enabled if all cells successfully started up.
- **BREAKING CHANGE**: Removed everything related to `started` and `stopped` apps. Instead `enabled` and `disabled` remain as the only two possible states an app can be in after it has been installed.
- **BREAKING CHANGE**: Remove `CellStatus` which used to indicate whether a cell has joined the network or not. Going forward cells that couldn’t join the network will not be kept in conductor state.
- **BREAKING CHANGE**: Remove `generate_test_device_seed` from `ConductorBuilder`. This was a remnant from DPKI.
- Add integration tests for the use of `path`’s and the links created by them. ([\#5114](https://github.com/holochain/holochain/pull/5114))
- **BREAKING CHANGE** Removed an if/else clause in the `Ribosome::new()` impl that lead to inconsistent behavior depending on the number of zomes defined in the dna manifest ([\#5105](https://github.com/holochain/holochain/pull/5105)). This means that **the dependencies field for zomes in the dna manifest is now always mandatory**. Previously, if there was only one single integrity zome in the whole dna, it was implied by the conductor that a coordinator zome would depend on that integrity zome. This is no longer the case.
- Clearer error message if `ScopeLinkedType` or `ScopedEntryDefIndex` cannot be created due to zome dependencies not being specified in the dna manifest ([\#5105](https://github.com/holochain/holochain/pull/5105)).

## [holochain\_cascade-0.6.0-dev.13](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_conductor\_config-0.6.0-dev.13](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_test\_wasm\_common-0.6.0-dev.10](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.10)

## [holochain\_wasm\_test\_utils-0.6.0-dev.13](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_websocket-0.6.0-dev.13](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.13)

## [hdk-0.6.0-dev.10](crates/hdk/CHANGELOG.md#0.6.0-dev.10)

- **BREAKING CHANGE** Fixed [Issue 4575](https://github.com/holochain/holochain/issues/4575):
  - Changed signature for `get_links` and `get_link_details` to take `LinkQuery` and a `GetStrategy` instead of `GetLinksInput` and `base`, `link_type`, `link_tag` and `get_options` respectively. This is to make the API more consistent with the rest of the HDK and to allow for more flexible queries.
  - Renamed `get_link_details` to `get_links_details`; since it actually returns a list of `LinkDetails` instead of a single `LinkDetails`.

## [holochain\_conductor\_api-0.6.0-dev.13](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_p2p-0.6.0-dev.13](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.13)

## [hdi-0.7.0-dev.9](crates/hdi/CHANGELOG.md#0.7.0-dev.9)

## [holochain\_state-0.6.0-dev.13](crates/holochain_state/CHANGELOG.md#0.6.0-dev.13)

### Fixed

- Tracing macro on `source_chain::flush` function was skipping the `network` parameter that was removed, it now skips the new `chc` parameter that replaced the `network` parameter.

## [hdk\_derive-0.6.0-dev.8](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_chc-0.3.0-dev.13](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.13)

## [holochain\_state\_types-0.6.0-dev.8](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_types-0.6.0-dev.13](crates/holochain_types/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_keystore-0.6.0-dev.10](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.10)

## [holochain\_sqlite-0.6.0-dev.13](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_zome\_types-0.6.0-dev.10](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.10)

## [holochain\_integrity\_types-0.6.0-dev.8](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.8)

- [Fixed issue 3606](https://github.com/holochain/holochain/issues/3606): Implemented `action_hash` for `Op`.

## [holo\_hash-0.6.0-dev.8](crates/holo_hash/CHANGELOG.md#0.6.0-dev.8)

# 20250709.001228

## [hcterm-0.6.0-dev.12](crates/hcterm/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_cli-0.6.0-dev.12](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_cli\_bundle-0.6.0-dev.12](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_cli\_sandbox-0.6.0-dev.12](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_client-0.8.0-dev.9](crates/holochain_client/CHANGELOG.md#0.8.0-dev.9)

## [holochain-0.6.0-dev.12](crates/holochain/CHANGELOG.md#0.6.0-dev.12)

- It’s possible to configure an advanced setting for the network layer that shows tracing information about network connectivity and state changes. Rather than having to configure that in Holochain runtimes, it is now automatically enabled when the `NETAUDIT` tracing target is enabled at `WARN` level or lower.
- Test app operations (install/enable/disable/uninstall) with regards to app state and cell state.
- **BREAKING CHANGE**: Remove `start_app` from conductor. Use `enable_app` instead.
- Remove unused field `dna_def` the `HostFnWorkspace` struct ([\#5102](https://github.com/holochain/holochain/pull/5102))
- Replace the `dna_def` field of the `SysValidationWorkspace` with a `dna_hash` field.
- Remove unnecessary uses of `LinkType` and `EntryDefIndex` types

## [holochain\_cascade-0.6.0-dev.12](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_conductor\_config-0.6.0-dev.12](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_test\_wasm\_common-0.6.0-dev.9](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_wasm\_test\_utils-0.6.0-dev.12](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_websocket-0.6.0-dev.12](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.12)

## [hdk-0.6.0-dev.9](crates/hdk/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_conductor\_api-0.6.0-dev.12](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_p2p-0.6.0-dev.12](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.12)

## [hdi-0.7.0-dev.8](crates/hdi/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_state-0.6.0-dev.12](crates/holochain_state/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_chc-0.3.0-dev.12](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.12)

## [holochain\_types-0.6.0-dev.12](crates/holochain_types/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_keystore-0.6.0-dev.9](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_sqlite-0.6.0-dev.12](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_zome\_types-0.6.0-dev.9](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.9)

# 20250702.001217

## [hcterm-0.6.0-dev.11](crates/hcterm/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_cli-0.6.0-dev.11](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_cli\_bundle-0.6.0-dev.11](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_cli\_sandbox-0.6.0-dev.11](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.11)

- Add `hc sandbox call agent-meta-info` command

## [holochain\_client-0.8.0-dev.8](crates/holochain_client/CHANGELOG.md#0.8.0-dev.8)

- Add `agent_meta_info()` call to the `AdminWebsocket` and `AppWebsocket` to retrieve data from the peer meta store for a given agent by their Url [\#5043](https://github.com/holochain/holochain/pull/5043)

## [holochain-0.6.0-dev.11](crates/holochain/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_cascade-0.6.0-dev.11](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_conductor\_config-0.6.0-dev.11](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_test\_wasm\_common-0.6.0-dev.8](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_wasm\_test\_utils-0.6.0-dev.11](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_websocket-0.6.0-dev.11](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.11)

## [hdk-0.6.0-dev.8](crates/hdk/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_conductor\_api-0.6.0-dev.11](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_p2p-0.6.0-dev.11](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.11)

## [hdi-0.7.0-dev.7](crates/hdi/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_state-0.6.0-dev.11](crates/holochain_state/CHANGELOG.md#0.6.0-dev.11)

## [hdk\_derive-0.6.0-dev.7](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_chc-0.3.0-dev.11](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.11)

## [holochain\_state\_types-0.6.0-dev.7](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_types-0.6.0-dev.11](crates/holochain_types/CHANGELOG.md#0.6.0-dev.11)

## [holochain\_keystore-0.6.0-dev.8](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_sqlite-0.6.0-dev.11](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.11)

## [mr\_bundle-0.6.0-dev.5](crates/mr_bundle/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_zome\_types-0.6.0-dev.8](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_integrity\_types-0.6.0-dev.7](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.7)

## [holo\_hash-0.6.0-dev.7](crates/holo_hash/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_util-0.6.0-dev.3](crates/holochain_util/CHANGELOG.md#0.6.0-dev.3)

# 20250625.001242

## [hc\_service\_check-0.3.0-dev.4](crates/hc_service_check/CHANGELOG.md#0.3.0-dev.4)

## [hcterm-0.6.0-dev.10](crates/hcterm/CHANGELOG.md#0.6.0-dev.10)

## [holochain\_cli-0.6.0-dev.10](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.10)

## [holochain\_cli\_bundle-0.6.0-dev.10](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.10)

## [holochain\_cli\_sandbox-0.6.0-dev.10](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.10)

## [holochain\_client-0.8.0-dev.7](crates/holochain_client/CHANGELOG.md#0.8.0-dev.7)

## [holochain-0.6.0-dev.10](crates/holochain/CHANGELOG.md#0.6.0-dev.10)

- Update `AgentInfo` call in `hc-sandbox` to take an optional vector of DNA hashes instead of one optional cell ID, e. g. `hc s call list-agents --dna uhC0kScOJk1aw9a5Kc8jqs0jieGCi4LoeW7vUehsTLvMI455-2hF1 --dna uhC0kScOJk1aw9a5Kc8jqs0jieGCi4LoeW7vUehsTLvMI455-2hF1`.
- Patch `serde_json` to enable byte arrays to be converted to JSON arrays.

## [holochain\_cascade-0.6.0-dev.10](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.10)

## [holochain\_conductor\_config-0.6.0-dev.10](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.10)

## [holochain\_test\_wasm\_common-0.6.0-dev.7](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_wasm\_test\_utils-0.6.0-dev.10](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.10)

## [holochain\_websocket-0.6.0-dev.10](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.10)

## [hdk-0.6.0-dev.7](crates/hdk/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_conductor\_api-0.6.0-dev.10](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.10)

## [holochain\_p2p-0.6.0-dev.10](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.10)

## [hdi-0.7.0-dev.6](crates/hdi/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_state-0.6.0-dev.10](crates/holochain_state/CHANGELOG.md#0.6.0-dev.10)

## [hdk\_derive-0.6.0-dev.6](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_chc-0.3.0-dev.10](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.10)

## [holochain\_state\_types-0.6.0-dev.6](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_types-0.6.0-dev.10](crates/holochain_types/CHANGELOG.md#0.6.0-dev.10)

## [holochain\_keystore-0.6.0-dev.7](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_sqlite-0.6.0-dev.10](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.10)

## [mr\_bundle-0.6.0-dev.4](crates/mr_bundle/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_trace-0.6.0-dev.1](crates/holochain_trace/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_zome\_types-0.6.0-dev.7](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_integrity\_types-0.6.0-dev.6](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_nonce-0.6.0-dev.2](crates/holochain_nonce/CHANGELOG.md#0.6.0-dev.2)

## [holo\_hash-0.6.0-dev.6](crates/holo_hash/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_timestamp-0.6.0-dev.2](crates/holochain_timestamp/CHANGELOG.md#0.6.0-dev.2)

## [fixt-0.6.0-dev.2](crates/fixt/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_util-0.6.0-dev.2](crates/holochain_util/CHANGELOG.md#0.6.0-dev.2)

# 20250618.001210

## [hcterm-0.6.0-dev.9](crates/hcterm/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_cli-0.6.0-dev.9](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_cli\_bundle-0.6.0-dev.9](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_cli\_sandbox-0.6.0-dev.9](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_client-0.8.0-dev.6](crates/holochain_client/CHANGELOG.md#0.8.0-dev.6)

## [holochain-0.6.0-dev.9](crates/holochain/CHANGELOG.md#0.6.0-dev.9)

- Implement new call `get_all_by_key` for `PeerMetaStore`. Adds the call to retrieve all URLs and values for a given key from the store.

- Filter out unresponsive agents when publishing ops. Any URL that is set as unresponsive in the peer meta store will be filtered out when determining the agents near a location to publish to.

- Change versions of `DnaManifest`, `AppManifest` and `WebAppManifest` to `0`.

## [holochain\_cascade-0.6.0-dev.9](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_conductor\_config-0.6.0-dev.9](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_wasm\_test\_utils-0.6.0-dev.9](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_websocket-0.6.0-dev.9](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_conductor\_api-0.6.0-dev.9](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.9)

- Add `request_timeout_s` as a field to `ConductorConfig` which is converted to a `Duration`, from seconds, and passed as the `request_timeout` to `HolochainP2pConfig`. Defaults to 60. ([\#5046](https://github.com/holochain/holochain/pull/5046))

## [holochain\_p2p-0.6.0-dev.9](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.9)

- Calling functions that get data from other agents now try to get from 3 agents in parallel and return the result of the first agent to respond with valid data ([\#5025](https://github.com/holochain/holochain/pull/5025))
- Add `request_timeout` as a field to `HolochainP2pConfig` which is used when sending requests to other agents. Defaults to 60 seconds. ([\#5046](https://github.com/holochain/holochain/pull/5046))

## [holochain\_state-0.6.0-dev.9](crates/holochain_state/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_chc-0.3.0-dev.9](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.9)

## [holochain\_types-0.6.0-dev.9](crates/holochain_types/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_sqlite-0.6.0-dev.9](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.9)

## [mr\_bundle-0.6.0-dev.3](crates/mr_bundle/CHANGELOG.md#0.6.0-dev.3)

# 20250611.001856

## [hcterm-0.6.0-dev.8](crates/hcterm/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_cli-0.6.0-dev.8](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_cli\_bundle-0.6.0-dev.8](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_cli\_sandbox-0.6.0-dev.8](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_client-0.8.0-dev.5](crates/holochain_client/CHANGELOG.md#0.8.0-dev.5)

## [holochain-0.6.0-dev.8](crates/holochain/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_cascade-0.6.0-dev.8](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_conductor\_config-0.6.0-dev.8](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_test\_wasm\_common-0.6.0-dev.6](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_wasm\_test\_utils-0.6.0-dev.8](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_websocket-0.6.0-dev.8](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.8)

## [hdk-0.6.0-dev.6](crates/hdk/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_conductor\_api-0.6.0-dev.8](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_p2p-0.6.0-dev.8](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.8)

## [hdi-0.7.0-dev.5](crates/hdi/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_state-0.6.0-dev.8](crates/holochain_state/CHANGELOG.md#0.6.0-dev.8)

## [hdk\_derive-0.6.0-dev.5](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_chc-0.3.0-dev.8](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.8)

## [holochain\_state\_types-0.6.0-dev.5](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_types-0.6.0-dev.8](crates/holochain_types/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_keystore-0.6.0-dev.6](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_sqlite-0.6.0-dev.8](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.8)

## [mr\_bundle-0.6.0-dev.2](crates/mr_bundle/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_zome\_types-0.6.0-dev.6](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_integrity\_types-0.6.0-dev.5](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_nonce-0.6.0-dev.1](crates/holochain_nonce/CHANGELOG.md#0.6.0-dev.1)

## [holo\_hash-0.6.0-dev.5](crates/holo_hash/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_secure\_primitive-0.6.0-dev.1](crates/holochain_secure_primitive/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_timestamp-0.6.0-dev.1](crates/holochain_timestamp/CHANGELOG.md#0.6.0-dev.1)

## [fixt-0.6.0-dev.1](crates/fixt/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_util-0.6.0-dev.1](crates/holochain_util/CHANGELOG.md#0.6.0-dev.1)

# 20250604.001151

## [hcterm-0.6.0-dev.7](crates/hcterm/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_cli-0.6.0-dev.7](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_cli\_bundle-0.6.0-dev.7](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_cli\_sandbox-0.6.0-dev.7](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_client-0.8.0-dev.4](crates/holochain_client/CHANGELOG.md#0.8.0-dev.4)

## [holochain-0.6.0-dev.7](crates/holochain/CHANGELOG.md#0.6.0-dev.7)

- Add `AgentInfo` call to the conductor’s app interface to retrieve the discovered peers of the app’s various DNAs.
- **Breaking**: admin interface `AgentInfo` call now takes an optional list of DNA hashes to filter by instead of a `CellId`.

## [holochain\_cascade-0.6.0-dev.7](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_conductor\_config-0.6.0-dev.7](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_wasm\_test\_utils-0.6.0-dev.7](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_websocket-0.6.0-dev.7](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_conductor\_api-0.6.0-dev.7](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_p2p-0.6.0-dev.7](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_state-0.6.0-dev.7](crates/holochain_state/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_chc-0.3.0-dev.7](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.7)

## [holochain\_types-0.6.0-dev.7](crates/holochain_types/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_sqlite-0.6.0-dev.7](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.7)

# 20250528.001153

## [hc\_service\_check-0.3.0-dev.3](crates/hc_service_check/CHANGELOG.md#0.3.0-dev.3)

## [hcterm-0.6.0-dev.6](crates/hcterm/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_cli-0.6.0-dev.6](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_cli\_bundle-0.6.0-dev.6](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_cli\_sandbox-0.6.0-dev.6](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_client-0.8.0-dev.3](crates/holochain_client/CHANGELOG.md#0.8.0-dev.3)

## [holochain-0.6.0-dev.6](crates/holochain/CHANGELOG.md#0.6.0-dev.6)

- Bump holochain-wasmer and wasmer to v6.

## [holochain\_cascade-0.6.0-dev.6](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_conductor\_config-0.6.0-dev.6](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_test\_wasm\_common-0.6.0-dev.5](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_wasm\_test\_utils-0.6.0-dev.6](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_websocket-0.6.0-dev.6](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.6)

## [hdk-0.6.0-dev.5](crates/hdk/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_conductor\_api-0.6.0-dev.6](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_p2p-0.6.0-dev.6](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.6)

## [hdi-0.7.0-dev.4](crates/hdi/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_state-0.6.0-dev.6](crates/holochain_state/CHANGELOG.md#0.6.0-dev.6)

## [hdk\_derive-0.6.0-dev.4](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_chc-0.3.0-dev.6](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.6)

## [holochain\_state\_types-0.6.0-dev.4](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_types-0.6.0-dev.6](crates/holochain_types/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_keystore-0.6.0-dev.5](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_sqlite-0.6.0-dev.6](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_zome\_types-0.6.0-dev.5](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_integrity\_types-0.6.0-dev.4](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.4)

## [holo\_hash-0.6.0-dev.4](crates/holo_hash/CHANGELOG.md#0.6.0-dev.4)

# 20250521.001147

## [hcterm-0.6.0-dev.5](crates/hcterm/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_cli-0.6.0-dev.5](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_cli\_bundle-0.6.0-dev.5](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_cli\_sandbox-0.6.0-dev.5](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.5)

- Add `--origin` option to `hc sandbox call` command

## [holochain\_client-0.8.0-dev.2](crates/holochain_client/CHANGELOG.md#0.8.0-dev.2)

- Add `origin` argument to `AdminWebsocket::connect()` and `AppWebsocket::connect()`.

## [holochain-0.6.0-dev.5](crates/holochain/CHANGELOG.md#0.6.0-dev.5)

- Adds the `--origin` option to the `hc sandbox call` command in order to allow making admin calls to deployed conductors with restricted `allowed_origins`.

## [holochain\_cascade-0.6.0-dev.5](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_conductor\_config-0.6.0-dev.5](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_wasm\_test\_utils-0.6.0-dev.5](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_websocket-0.6.0-dev.5](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_conductor\_api-0.6.0-dev.5](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_p2p-0.6.0-dev.5](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_state-0.6.0-dev.5](crates/holochain_state/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_chc-0.3.0-dev.5](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.5)

## [holochain\_types-0.6.0-dev.5](crates/holochain_types/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_sqlite-0.6.0-dev.5](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.5)

# 20250514.001133

## [hc\_service\_check-0.3.0-dev.2](crates/hc_service_check/CHANGELOG.md#0.3.0-dev.2)

## [hcterm-0.6.0-dev.4](crates/hcterm/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_cli-0.6.0-dev.4](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_cli\_bundle-0.6.0-dev.4](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_cli\_sandbox-0.6.0-dev.4](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_client-0.8.0-dev.1](crates/holochain_client/CHANGELOG.md#0.8.0-dev.1)

## [holochain-0.6.0-dev.4](crates/holochain/CHANGELOG.md#0.6.0-dev.4)

- Change `hc-sandbox` to use admin and app clients from the `holochain_client` crate
- Change `hcterm` to use the admin and app websocket clients from `holochain_client` internally
- Reinstate indexes on `DhtOp` tables. With the latest migration script, the indexes were not carried over. \#4970
- Optimize `ChainHeadQuery` for performance. A flame graph analysis revealed that a significant proportion of the CPU time was spent on this query in a test with a high number of entry creates and reads. The query now runs about 30 % faster. \#4971
- Allow queries in `holochain_state` to run without parameters. Previously such queries would not be run against any stores. That is now possible.
- Further optimize `ChainHeadQuery` for performance by removing redundant WHERE clause. Formerly multiple agents on a conductor would share the same authored database, so the chain head had to be determined by agent. Since a refactor every agent has their own authored database, thus the clause is no longer required. \#4974
- Remove unused column `dependency` and related indexes from table `DhtOp`.
- Remove placeholder variant `AppResponse::AppAgentKeyRotated`.

## [holochain\_cascade-0.6.0-dev.4](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_conductor\_config-0.6.0-dev.4](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_test\_wasm\_common-0.6.0-dev.4](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_wasm\_test\_utils-0.6.0-dev.4](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_websocket-0.6.0-dev.4](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.4)

## [hdk-0.6.0-dev.4](crates/hdk/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_conductor\_api-0.6.0-dev.4](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_p2p-0.6.0-dev.4](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.4)

## [hdi-0.7.0-dev.3](crates/hdi/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_state-0.6.0-dev.4](crates/holochain_state/CHANGELOG.md#0.6.0-dev.4)

## [hdk\_derive-0.6.0-dev.3](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_chc-0.3.0-dev.4](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.4)

## [holochain\_state\_types-0.6.0-dev.3](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_types-0.6.0-dev.4](crates/holochain_types/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_keystore-0.6.0-dev.4](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_sqlite-0.6.0-dev.4](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_zome\_types-0.6.0-dev.4](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_integrity\_types-0.6.0-dev.3](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.3)

## [holo\_hash-0.6.0-dev.3](crates/holo_hash/CHANGELOG.md#0.6.0-dev.3)

# 20250507.001140

## [hcterm-0.6.0-dev.3](crates/hcterm/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_cli-0.6.0-dev.3](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_cli\_bundle-0.6.0-dev.3](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_cli\_sandbox-0.6.0-dev.3](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_client-0.8.0-dev.0](crates/holochain_client/CHANGELOG.md#0.8.0-dev.0)

### Added

### Changed

### Fixed

### Removed

## [holochain-0.6.0-dev.3](crates/holochain/CHANGELOG.md#0.6.0-dev.3)

- New feature to permit using a `call` from the `post_commit` hook. This was previously only possible with a `remote_call` to yourself. That no longer works because the networking doesn’t let you “connect” to yourself. This is a shorter and clearer route to the same result. \#4957

## [holochain\_cascade-0.6.0-dev.3](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_conductor\_config-0.6.0-dev.3](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_test\_wasm\_common-0.6.0-dev.3](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_wasm\_test\_utils-0.6.0-dev.3](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_websocket-0.6.0-dev.3](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.3)

## [hdk-0.6.0-dev.3](crates/hdk/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_conductor\_api-0.6.0-dev.3](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_p2p-0.6.0-dev.3](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_state-0.6.0-dev.3](crates/holochain_state/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_chc-0.3.0-dev.3](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.3)

## [holochain\_types-0.6.0-dev.3](crates/holochain_types/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_keystore-0.6.0-dev.3](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_sqlite-0.6.0-dev.3](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_zome\_types-0.6.0-dev.3](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.3)

# 20250430.001138

## [hcterm-0.6.0-dev.2](crates/hcterm/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_cli-0.6.0-dev.2](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.2)

## [holochain-0.6.0-dev.2](crates/holochain/CHANGELOG.md#0.6.0-dev.2)

- Integrate all app validated ops, regardless of type and order
- Remove DHT DB query cache, a premature optimization that made integration complicated and error-prone without any appreciable benefit.
- Fix warrant persistence. Warrants were formerly stored in the Action table, but did not quite fit there. A new Warrant table was created, to which warrants are now written.

## [holochain\_cli\_bundle-0.6.0-dev.2](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_cli\_sandbox-0.6.0-dev.2](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_cascade-0.6.0-dev.2](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_conductor\_config-0.6.0-dev.2](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_test\_wasm\_common-0.6.0-dev.2](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_wasm\_test\_utils-0.6.0-dev.2](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_websocket-0.6.0-dev.2](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.2)

## [hdk-0.6.0-dev.2](crates/hdk/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_conductor\_api-0.6.0-dev.2](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_p2p-0.6.0-dev.2](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.2)

## [hdi-0.7.0-dev.2](crates/hdi/CHANGELOG.md#0.7.0-dev.2)

## [holochain\_state-0.6.0-dev.2](crates/holochain_state/CHANGELOG.md#0.6.0-dev.2)

## [hdk\_derive-0.6.0-dev.2](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_chc-0.3.0-dev.2](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.2)

## [holochain\_state\_types-0.6.0-dev.2](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_types-0.6.0-dev.2](crates/holochain_types/CHANGELOG.md#0.6.0-dev.2)

- **BREAKING CHANGE** Renamed `happ_manifest` field of a web app bundle to `happ`. The field is expected to point to a `.happ` file, not a `happ.yaml`. The name change reflects that.

## [holochain\_keystore-0.6.0-dev.2](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_sqlite-0.6.0-dev.2](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.2)

- Remove queries for filtering out particular ops for integration. Instead use a single query that gets all ops ready to be integrated.

## [holochain\_zome\_types-0.6.0-dev.2](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_integrity\_types-0.6.0-dev.2](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.2)

## [holo\_hash-0.6.0-dev.2](crates/holo_hash/CHANGELOG.md#0.6.0-dev.2)

# 20250423.001128

## [hc\_service\_check-0.3.0-dev.1](crates/hc_service_check/CHANGELOG.md#0.3.0-dev.1)

## [hcterm-0.6.0-dev.1](crates/hcterm/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_cli-0.6.0-dev.1](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.1)

## [holochain-0.6.0-dev.1](crates/holochain/CHANGELOG.md#0.6.0-dev.1)

- Refactor Mr. Bundle which affects the manifest types in `holochain_types`.
- **BREAKING** Existing app bundles cannot be used. You can either rebundle existing happs with `hc-bundle` and the `--raw` flag or issue a new version of your app, packaged for Holochain 0.6.
- Add `signalAllowPlainText: true` to conductor configs generated by `hc-sandbox`
- Remove unused `check_chain_rollback` function from `sys_validation`.
- Remove unused `is_chain_empty` and `action_seq_is_empty` functions from `sys_validation_workflow`.
- Change the system validation workflow to never directly put ops to integrated, instead mark them as awaiting integration.
- Refactor: rename status parameter to stage when setting validation stage
- Refactor sweettest function `await_consistency` after seeing it was not behaving reliably. Rewritten to compare all involved peer DHT databases and check if the sum of all ops has been integrated in all of them.

## [holochain\_cli\_bundle-0.6.0-dev.1](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.1)

- Updated to use the new Mr. Bundle API.
- The ability to include build and bundle WASM modules for iOS that was deprecated in 0.5 has now been removed.
- Schemas may need updating to facilitate this change, including the removed of the `Location` type that supported `bundled` and `path` options.
- It will still be possible to open old bundles with the `--raw` option so that you can unpack them and re-pack them with the new manifest format but please be aware that the hashes of the bundles will change\!

## [holochain\_cli\_sandbox-0.6.0-dev.1](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.1)

- Add `signalAllowPlainText: true` to conductor configs generated by hc sandbox

## [holochain\_cascade-0.6.0-dev.1](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_conductor\_config-0.6.0-dev.1](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_test\_wasm\_common-0.6.0-dev.1](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_wasm\_test\_utils-0.6.0-dev.1](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_websocket-0.6.0-dev.1](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.1)

## [hdk-0.6.0-dev.1](crates/hdk/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_conductor\_api-0.6.0-dev.1](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_p2p-0.6.0-dev.1](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.1)

## [hdi-0.7.0-dev.1](crates/hdi/CHANGELOG.md#0.7.0-dev.1)

## [holochain\_state-0.6.0-dev.1](crates/holochain_state/CHANGELOG.md#0.6.0-dev.1)

## [hdk\_derive-0.6.0-dev.1](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_chc-0.3.0-dev.1](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.1)

## [holochain\_state\_types-0.6.0-dev.1](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_types-0.6.0-dev.1](crates/holochain_types/CHANGELOG.md#0.6.0-dev.1)

- **BREAKING CHANGE** The `Location` field which permitted `bundled` and `path` options has been removed for DNA bundles, app bundles, and webapp bundles. Where you previously used `bundled`, you should now use `path` instead.

## [holochain\_keystore-0.6.0-dev.1](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_sqlite-0.6.0-dev.1](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.1)

## [mr\_bundle-0.6.0-dev.1](crates/mr_bundle/CHANGELOG.md#0.6.0-dev.1)

- Major rework of Mr. Bundle:
  - Collapsed multiple error types into a single `MrBundleError` type.
  - Added context for I/O errors because they’re unusable when you don’t know which file operation might have caused them.
  - Removed `RawBundle`, the purpose it used to fill for working with bundles with an unknown manifest can now be done without a specialized type.
  - Renamed manifest `path` method to `file_name` and changed the return type from `PathBuf` to `&'static str` because that’s how it’s always used.
  - Added a new `generate_resource_ids` method to the `Manifest` type. See documentation for usage.
  - Removed all file system operations from the `Manifest` and `Bundle` types. The same functionality with a simpler interface is now provided by a new `FileSystemBundler` type.
  - The `Bundle` no longer requires complex logic to work with relative paths, so the `new_unchecked` method which bypassed these checks has been removed.
  - Methods that need to accept data as input now prefer `impl std::io::Read` instead of a mixture of `Vec<u8>` and `bytes::Bytes`. `Bytes` can still be passed using its `.reader()` method provided by `bytes::Buf`.
  - The `encode` and `decode` methods of `Bundle` have been renamed to `pack` and `unpack` to better reflect their purpose.
  - The `Location` type has been removed. Although a few Holochain test used the `Path` type, it is not relevant when sharing bundles. The URL type was unimplemented. All resources are now expected to be bundled.

## [holochain\_zome\_types-0.6.0-dev.1](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.1)

- Update types implementing `Manifest` to use the new Mr. Bundle API.
- Where the `Location` type has been removed, the `bundled` field that was most commonly used to include resources has been renamed to `file`.
- The deprecated `dylib` field of a `ZomeManifest` has been removed. Use of this was deprecated in a previous version, and the WAMR runtime is recommended instead.
- Similarly to above, the `preserialized_path` has been removed since it was deprecated and existed to support the `dylib` field.

## [holochain\_integrity\_types-0.6.0-dev.1](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.1)

## [holo\_hash-0.6.0-dev.1](crates/holo_hash/CHANGELOG.md#0.6.0-dev.1)

# 20250416.001135

## [hc\_service\_check-0.3.0-dev.0](crates/hc_service_check/CHANGELOG.md#0.3.0-dev.0)

## [hcterm-0.6.0-dev.0](crates/hcterm/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_cli-0.6.0-dev.0](crates/holochain_cli/CHANGELOG.md#0.6.0-dev.0)

## [holochain-0.6.0-dev.0](crates/holochain/CHANGELOG.md#0.6.0-dev.0)

- Remove unstable feature DPKI and all references to it, including the DPKI conductor service. DPKI was introduced to the codebase prematurely, largely untested, provided only a minimal set of calls to query agent keys and revoke an agent key, and kept causing problems that were disproportionately difficult to debug. If Holochain will be enhanced by agent key management in the future, it will be reimplemented from the ground up.
- Remove all references to Deepkey DNA.
- Remove call to revoke an agent key from the Conductor API. There was no way to update an agent key or create a new key for an agent. The call was a remnant of the intended DPKI feature.
- Remove conductor service interface and app store service stub. The conductor service interface was added primarily to allow DPKI to run as a DNA internal to the conductor.

## [holochain\_cli\_bundle-0.6.0-dev.0](crates/holochain_cli_bundle/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_cli\_sandbox-0.6.0-dev.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_cascade-0.6.0-dev.0](crates/holochain_cascade/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_conductor\_config-0.6.0-dev.0](crates/holochain_conductor_config/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_metrics-0.6.0-dev.0](crates/holochain_metrics/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_test\_wasm\_common-0.6.0-dev.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_wasm\_test\_utils-0.6.0-dev.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_websocket-0.6.0-dev.0](crates/holochain_websocket/CHANGELOG.md#0.6.0-dev.0)

## [hdk-0.6.0-dev.0](crates/hdk/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_conductor\_api-0.6.0-dev.0](crates/holochain_conductor_api/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_p2p-0.6.0-dev.0](crates/holochain_p2p/CHANGELOG.md#0.6.0-dev.0)

- Update to Kitsune2 0.1.2 to get some UX improvements and bug fixes.

## [hdi-0.7.0-dev.0](crates/hdi/CHANGELOG.md#0.7.0-dev.0)

## [holochain\_state-0.6.0-dev.0](crates/holochain_state/CHANGELOG.md#0.6.0-dev.0)

## [hdk\_derive-0.6.0-dev.0](crates/hdk_derive/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_chc-0.3.0-dev.0](crates/holochain_chc/CHANGELOG.md#0.3.0-dev.0)

## [holochain\_state\_types-0.6.0-dev.0](crates/holochain_state_types/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_types-0.6.0-dev.0](crates/holochain_types/CHANGELOG.md#0.6.0-dev.0)

- **BREAKING CHANGE** `AppBundleSource` variant `Bytes(Vec<u8>)` is now `Bytes(bytes::Bytes)`.
- **BREAKING CHANGE** `WebAppBundle::decode`, `DnaBundle::decode`, and `AppBundle::decode` all take a `bytes::Bytes` as input.

## [holochain\_keystore-0.6.0-dev.0](crates/holochain_keystore/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_sqlite-0.6.0-dev.0](crates/holochain_sqlite/CHANGELOG.md#0.6.0-dev.0)

## [mr\_bundle-0.6.0-dev.0](crates/mr_bundle/CHANGELOG.md#0.6.0-dev.0)

- **BREAKING CHANGE** `Bundle::encode` now takes `bytes::Bytes` as input, and `Bundle::decode` now returns `bytes::Bytes`.
- **BREAKING CHANGE** `ResourceBytes(Vec<u8>)` is now `ResourceBytes(bytes::Bytes)`.

## [holochain\_trace-0.6.0-dev.0](crates/holochain_trace/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_zome\_types-0.6.0-dev.0](crates/holochain_zome_types/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_integrity\_types-0.6.0-dev.0](crates/holochain_integrity_types/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_nonce-0.6.0-dev.0](crates/holochain_nonce/CHANGELOG.md#0.6.0-dev.0)

## [holo\_hash-0.6.0-dev.0](crates/holo_hash/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_secure\_primitive-0.6.0-dev.0](crates/holochain_secure_primitive/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_timestamp-0.6.0-dev.0](crates/holochain_timestamp/CHANGELOG.md#0.6.0-dev.0)

## [fixt-0.6.0-dev.0](crates/fixt/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_util-0.6.0-dev.0](crates/holochain_util/CHANGELOG.md#0.6.0-dev.0)

# 20250409.001112

## [hcterm-0.5.0-rc.1](crates/hcterm/CHANGELOG.md#0.5.0-rc.1)

## [holochain\_cli-0.5.0-rc.1](crates/holochain_cli/CHANGELOG.md#0.5.0-rc.1)

## [holochain-0.5.0-rc.1](crates/holochain/CHANGELOG.md#0.5.0-rc.1)

- ***BREAKING*** Kitsune2 Integrated: Holochain has now transitioned from the legacy Kitsune networking implementation, to the new [Kitsune2](https://crates.io/crates/kitsune2). [\#4791](https://github.com/holochain/holochain/pull/4791)
  - breaking protocol changes
  - differences in the networking section of the conductor config
  - changes to agent info encoding
  - transition from hc run-local-services to kitsune2 bootstrap server
  - switch from go pion to libdatachannel as the WebRTC backend. Holochain no longer depends on the go compiler, but has some additional c++ toolchain dependencies (such as cmake).
- Set crypto provider for TLS connections in Holochain binary. This used to produce error when running the binary.

## [holochain\_cli\_bundle-0.5.0-rc.1](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-rc.1)

## [holochain\_cli\_sandbox-0.5.0-rc.1](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-rc.1)

## [holochain\_cascade-0.5.0-rc.1](crates/holochain_cascade/CHANGELOG.md#0.5.0-rc.1)

## [holochain\_conductor\_config-0.5.0-rc.1](crates/holochain_conductor_config/CHANGELOG.md#0.5.0-rc.1)

## [holochain\_conductor\_services-0.4.0-rc.1](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-rc.1)

## [holochain\_wasm\_test\_utils-0.5.0-rc.1](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-rc.1)

## [holochain\_websocket-0.5.0-rc.1](crates/holochain_websocket/CHANGELOG.md#0.5.0-rc.1)

## [holochain\_conductor\_api-0.5.0-rc.1](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-rc.1)

## [holochain\_p2p-0.5.0-rc.1](crates/holochain_p2p/CHANGELOG.md#0.5.0-rc.1)

## [holochain\_state-0.5.0-rc.1](crates/holochain_state/CHANGELOG.md#0.5.0-rc.1)

## [holochain\_chc-0.2.0-rc.1](crates/holochain_chc/CHANGELOG.md#0.2.0-rc.1)

## [holochain\_types-0.5.0-rc.1](crates/holochain_types/CHANGELOG.md#0.5.0-rc.1)

## [holochain\_keystore-0.5.0-rc.1](crates/holochain_keystore/CHANGELOG.md#0.5.0-rc.1)

## [holochain\_sqlite-0.5.0-rc.1](crates/holochain_sqlite/CHANGELOG.md#0.5.0-rc.1)

# 20250404.120841

## [hc\_service\_check-0.2.0-rc.0](crates/hc_service_check/CHANGELOG.md#0.2.0-rc.0)

## [hcterm-0.5.0-rc.0](crates/hcterm/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_cli-0.5.0-rc.0](crates/holochain_cli/CHANGELOG.md#0.5.0-rc.0)

## [holochain-0.5.0-rc.0](crates/holochain/CHANGELOG.md#0.5.0-rc.0)

- Moves the `lineage` field of the dna manifest behind an `unstable-migration` feature.
- The Admin Api call `GetCompatibleCells` is now only available with the `unstable-migration` feature.

## [holochain\_cli\_bundle-0.5.0-rc.0](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_cli\_sandbox-0.5.0-rc.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_cascade-0.5.0-rc.0](crates/holochain_cascade/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_conductor\_config-0.5.0-rc.0](crates/holochain_conductor_config/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_conductor\_services-0.4.0-rc.0](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-rc.0)

## [holochain\_metrics-0.5.0-rc.0](crates/holochain_metrics/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_test\_wasm\_common-0.5.0-rc.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_wasm\_test\_utils-0.5.0-rc.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_websocket-0.5.0-rc.0](crates/holochain_websocket/CHANGELOG.md#0.5.0-rc.0)

## [hc\_deepkey\_sdk-0.8.0-rc.0](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-rc.0)

## [holochain\_conductor\_api-0.5.0-rc.0](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_p2p-0.5.0-rc.0](crates/holochain_p2p/CHANGELOG.md#0.5.0-rc.0)

## [hc\_deepkey\_types-0.9.0-rc.0](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-rc.0)

## [hdk-0.5.0-rc.0](crates/hdk/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_state-0.5.0-rc.0](crates/holochain_state/CHANGELOG.md#0.5.0-rc.0)

## [hdi-0.6.0-rc.0](crates/hdi/CHANGELOG.md#0.6.0-rc.0)

## [holochain\_chc-0.2.0-rc.0](crates/holochain_chc/CHANGELOG.md#0.2.0-rc.0)

## [holochain\_state\_types-0.5.0-rc.0](crates/holochain_state_types/CHANGELOG.md#0.5.0-rc.0)

## [hdk\_derive-0.5.0-rc.0](crates/hdk_derive/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_types-0.5.0-rc.0](crates/holochain_types/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_keystore-0.5.0-rc.0](crates/holochain_keystore/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_sqlite-0.5.0-rc.0](crates/holochain_sqlite/CHANGELOG.md#0.5.0-rc.0)

## [mr\_bundle-0.5.0-rc.0](crates/mr_bundle/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_trace-0.5.0-rc.0](crates/holochain_trace/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_zome\_types-0.5.0-rc.0](crates/holochain_zome_types/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_integrity\_types-0.5.0-rc.0](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_nonce-0.5.0-rc.0](crates/holochain_nonce/CHANGELOG.md#0.5.0-rc.0)

## [holo\_hash-0.5.0-rc.0](crates/holo_hash/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_secure\_primitive-0.5.0-rc.0](crates/holochain_secure_primitive/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_timestamp-0.5.0-rc.0](crates/holochain_timestamp/CHANGELOG.md#0.5.0-rc.0)

## [fixt-0.5.0-rc.0](crates/fixt/CHANGELOG.md#0.5.0-rc.0)

## [holochain\_util-0.5.0-rc.0](crates/holochain_util/CHANGELOG.md#0.5.0-rc.0)

# 20250403.155950

## [hc\_service\_check-0.2.0-dev.13](crates/hc_service_check/CHANGELOG.md#0.2.0-dev.13)

## [hcterm-0.5.0-dev.22](crates/hcterm/CHANGELOG.md#0.5.0-dev.22)

## [holochain\_cli-0.5.0-dev.22](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.22)

## [holochain-0.5.0-dev.22](crates/holochain/CHANGELOG.md#0.5.0-dev.22)

- Update to Lair 0.6.0
- Changed the response format for `DumpNetworkMetrics` and `DumpNetworkStats` to provide information from Kitsune2. \#4816
- Added a new option to the `DumpNetworkMetrics` on the admin interface. That is `include_dht_summary` which will return a summary of the DHT state. \#4816
- Added `DumpNetworkMetrics` and `DumpNetworkStats` to the app interface. Please see the Rust docs for usage. \#4816
- Removed `NetworkInfo` from the app interface, please use `DumpNetworkMetrics` or `DumpNetworkStats` instead. \#4816
- Update `hcterm` to work with bootstrap2 bootstrap servers. By default, it uses `https://dev-test-bootstrap2.holochain.org` as the bootstrap2 server. \#4767
- Update `hc-service-check` to check bootstrap2 servers. By default, it uses `https://dev-test-bootstrap2.holochain.org` as the bootstrap2 server. \#4767
- Remove `hc-run-local-services`, please use `kitsune2-bootstrap-srv` instead.
- Handle empty databases in `StorageInfo` request. Previously, if the database was empty, the request would return an error. \#4756
- Add `DnaHash` to the `DnaStorageInfo` which is part of the `StorageInfo` response.
- The `agent_latest_pubkey` field of `AgentInfo` is put behind the `unstable-dpki` feature flag ([\#4815](https://github.com/holochain/holochain/pull/4815)).

## [holochain\_cli\_bundle-0.5.0-dev.22](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.22)

## [holochain\_cli\_sandbox-0.5.0-dev.22](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.22)

## [holochain\_cascade-0.5.0-dev.22](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.22)

## [holochain\_conductor\_config-0.5.0-dev.9](crates/holochain_conductor_config/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_conductor\_services-0.4.0-dev.22](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.22)

## [holochain\_metrics-0.5.0-dev.2](crates/holochain_metrics/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_test\_wasm\_common-0.5.0-dev.20](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.20)

## [holochain\_wasm\_test\_utils-0.5.0-dev.22](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.22)

## [holochain\_websocket-0.5.0-dev.22](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.22)

## [hc\_deepkey\_sdk-0.8.0-dev.20](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.20)

## [holochain\_conductor\_api-0.5.0-dev.22](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.22)

- Remove unused public type `ScottyPanel`.

## [holochain\_p2p-0.5.0-dev.22](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.22)

## [hc\_deepkey\_types-0.9.0-dev.16](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.16)

## [hdk-0.5.0-dev.20](crates/hdk/CHANGELOG.md#0.5.0-dev.20)

## [holochain\_state-0.5.0-dev.22](crates/holochain_state/CHANGELOG.md#0.5.0-dev.22)

## [hdi-0.6.0-dev.16](crates/hdi/CHANGELOG.md#0.6.0-dev.16)

## [holochain\_chc-0.2.0-dev.22](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.22)

## [holochain\_state\_types-0.5.0-dev.13](crates/holochain_state_types/CHANGELOG.md#0.5.0-dev.13)

## [hdk\_derive-0.5.0-dev.15](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.15)

## [holochain\_types-0.5.0-dev.22](crates/holochain_types/CHANGELOG.md#0.5.0-dev.22)

## [holochain\_keystore-0.5.0-dev.21](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.21)

## [holochain\_sqlite-0.5.0-dev.20](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.20)

## [mr\_bundle-0.5.0-dev.6](crates/mr_bundle/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_zome\_types-0.5.0-dev.18](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.18)

## [holochain\_integrity\_types-0.5.0-dev.13](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-dev.13)

## [holo\_hash-0.5.0-dev.8](crates/holo_hash/CHANGELOG.md#0.5.0-dev.8)

## [fixt-0.5.0-dev.2](crates/fixt/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_util-0.5.0-dev.2](crates/holochain_util/CHANGELOG.md#0.5.0-dev.2)

# 20250303.125144

## [hcterm-0.5.0-dev.21](crates/hcterm/CHANGELOG.md#0.5.0-dev.21)

## [holochain\_cli-0.5.0-dev.21](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.21)

## [holochain-0.5.0-dev.21](crates/holochain/CHANGELOG.md#0.5.0-dev.21)

## [holochain\_cli\_bundle-0.5.0-dev.21](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.21)

## [holochain\_cli\_sandbox-0.5.0-dev.21](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.21)

## [holochain\_cascade-0.5.0-dev.21](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.21)

## [holochain\_conductor\_config-0.5.0-dev.8](crates/holochain_conductor_config/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_conductor\_services-0.4.0-dev.21](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.21)

## [holochain\_wasm\_test\_utils-0.5.0-dev.21](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.21)

## [holochain\_websocket-0.5.0-dev.21](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.21)

## [holochain\_conductor\_api-0.5.0-dev.21](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.21)

## [holochain\_p2p-0.5.0-dev.21](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.21)

## [holochain\_state-0.5.0-dev.21](crates/holochain_state/CHANGELOG.md#0.5.0-dev.21)

## [holochain\_chc-0.2.0-dev.21](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.21)

## [holochain\_types-0.5.0-dev.21](crates/holochain_types/CHANGELOG.md#0.5.0-dev.21)

- **BREAKING CHANGE**: Replace the `Bundle(AppBundle)` variant in `AppBundleSource` with a `Bytes(Vec<u8>)` variant.

## [holochain\_keystore-0.5.0-dev.20](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.20)

# 20250224.160528

## [hc\_service\_check-0.2.0-dev.12](crates/hc_service_check/CHANGELOG.md#0.2.0-dev.12)

## [hcterm-0.5.0-dev.20](crates/hcterm/CHANGELOG.md#0.5.0-dev.20)

## [holochain\_cli-0.5.0-dev.20](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.20)

## [holochain-0.5.0-dev.20](crates/holochain/CHANGELOG.md#0.5.0-dev.20)

## [holochain\_cli\_bundle-0.5.0-dev.20](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.20)

## [holochain\_cli\_run\_local\_services-0.5.0-dev.12](crates/holochain_cli_run_local_services/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_cli\_sandbox-0.5.0-dev.20](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.20)

## [holochain\_cascade-0.5.0-dev.20](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.20)

## [holochain\_conductor\_config-0.5.0-dev.7](crates/holochain_conductor_config/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_conductor\_services-0.4.0-dev.20](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.20)

## [holochain\_metrics-0.5.0-dev.1](crates/holochain_metrics/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_test\_wasm\_common-0.5.0-dev.19](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.19)

## [holochain\_wasm\_test\_utils-0.5.0-dev.20](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.20)

## [holochain\_websocket-0.5.0-dev.20](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.20)

## [hc\_deepkey\_sdk-0.8.0-dev.19](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.19)

## [holochain\_conductor\_api-0.5.0-dev.20](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.20)

## [holochain\_p2p-0.5.0-dev.20](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.20)

## [holochain\_state-0.5.0-dev.20](crates/holochain_state/CHANGELOG.md#0.5.0-dev.20)

## [hdk-0.5.0-dev.19](crates/hdk/CHANGELOG.md#0.5.0-dev.19)

## [holochain\_chc-0.2.0-dev.20](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.20)

## [kitsune\_p2p-0.5.0-dev.13](crates/kitsune_p2p/CHANGELOG.md#0.5.0-dev.13)

## [holochain\_types-0.5.0-dev.20](crates/holochain_types/CHANGELOG.md#0.5.0-dev.20)

## [kitsune\_p2p\_bootstrap\_client-0.5.0-dev.11](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_keystore-0.5.0-dev.19](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.19)

## [holochain\_sqlite-0.5.0-dev.19](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.19)

## [kitsune\_p2p\_bootstrap-0.4.0-dev.11](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.4.0-dev.11)

## [mr\_bundle-0.5.0-dev.5](crates/mr_bundle/CHANGELOG.md#0.5.0-dev.5)

## [holochain\_zome\_types-0.5.0-dev.17](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.17)

# 20250219.004534

## [hc\_service\_check-0.2.0-dev.11](crates/hc_service_check/CHANGELOG.md#0.2.0-dev.11)

## [hcterm-0.5.0-dev.19](crates/hcterm/CHANGELOG.md#0.5.0-dev.19)

## [holochain\_cli-0.5.0-dev.19](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.19)

## [holochain-0.5.0-dev.19](crates/holochain/CHANGELOG.md#0.5.0-dev.19)

- Break dependency from holochain\_state to holochain\_p2p
- remove `serde(flatten)` attributes from certain enum variants of enums used in admin payloads (\#4719), thereby fixing an oversight of \#4616.

## [holochain\_cli\_bundle-0.5.0-dev.19](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.19)

## [holochain\_cli\_run\_local\_services-0.5.0-dev.11](crates/holochain_cli_run_local_services/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_cli\_sandbox-0.5.0-dev.19](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.19)

- Support for the hc sandbox to use the ‘list capability grants’ feature.

## [holochain\_cascade-0.5.0-dev.19](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.19)

## [holochain\_conductor\_config-0.5.0-dev.6](crates/holochain_conductor_config/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_conductor\_services-0.4.0-dev.19](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.19)

## [holochain\_test\_wasm\_common-0.5.0-dev.18](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.18)

## [holochain\_wasm\_test\_utils-0.5.0-dev.19](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.19)

## [holochain\_websocket-0.5.0-dev.19](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.19)

## [hc\_deepkey\_sdk-0.8.0-dev.18](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.18)

## [holochain\_conductor\_api-0.5.0-dev.19](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.19)

## [holochain\_p2p-0.5.0-dev.19](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.19)

- Add implementation of Kitsune2 PeerMetaStore.

## [holochain\_state-0.5.0-dev.19](crates/holochain_state/CHANGELOG.md#0.5.0-dev.19)

## [hc\_deepkey\_types-0.9.0-dev.15](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.15)

## [hdk-0.5.0-dev.18](crates/hdk/CHANGELOG.md#0.5.0-dev.18)

## [holochain\_chc-0.2.0-dev.19](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.19)

## [kitsune\_p2p-0.5.0-dev.12](crates/kitsune_p2p/CHANGELOG.md#0.5.0-dev.12)

## [hdi-0.6.0-dev.15](crates/hdi/CHANGELOG.md#0.6.0-dev.15)

## [holochain\_types-0.5.0-dev.19](crates/holochain_types/CHANGELOG.md#0.5.0-dev.19)

## [kitsune\_p2p\_bootstrap\_client-0.5.0-dev.10](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.5.0-dev.10)

## [hdk\_derive-0.5.0-dev.14](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.14)

- `#[hdk_extern]` validates the annotated function’s return type

## [holochain\_keystore-0.5.0-dev.18](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.18)

## [holochain\_sqlite-0.5.0-dev.18](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.18)

## [kitsune\_p2p\_bootstrap-0.4.0-dev.10](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.4.0-dev.10)

## [mr\_bundle-0.5.0-dev.4](crates/mr_bundle/CHANGELOG.md#0.5.0-dev.4)

- Use `rustls-tls` instead of `native-tls-vendored` in reqwest due to compatibility issue with Android platform

# 20250212.005142

## [hc\_service\_check-0.2.0-dev.10](crates/hc_service_check/CHANGELOG.md#0.2.0-dev.10)

## [hcterm-0.5.0-dev.18](crates/hcterm/CHANGELOG.md#0.5.0-dev.18)

## [holochain\_cli-0.5.0-dev.18](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.18)

## [holochain-0.5.0-dev.18](crates/holochain/CHANGELOG.md#0.5.0-dev.18)

- Change most enums that are exposed via the conductor API to be serialized with `tag = "type"` and `content = "value"` \#4616
- Replace `tiny-keccak` with `sha3` due to dependency on problematic `crunchy` crate
- Prevent “TODO” comments from being rendered in cargo docs.

## [holochain\_cli\_bundle-0.5.0-dev.18](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.18)

## [holochain\_cli\_run\_local\_services-0.5.0-dev.10](crates/holochain_cli_run_local_services/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_cli\_sandbox-0.5.0-dev.18](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.18)

## [holochain\_cascade-0.5.0-dev.18](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.18)

## [holochain\_conductor\_config-0.5.0-dev.5](crates/holochain_conductor_config/CHANGELOG.md#0.5.0-dev.5)

## [holochain\_conductor\_services-0.4.0-dev.18](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_test\_wasm\_common-0.5.0-dev.17](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.17)

## [holochain\_wasm\_test\_utils-0.5.0-dev.18](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.18)

## [holochain\_websocket-0.5.0-dev.18](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.18)

## [hc\_deepkey\_sdk-0.8.0-dev.17](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.17)

## [holochain\_conductor\_api-0.5.0-dev.18](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.18)

## [holochain\_state-0.5.0-dev.18](crates/holochain_state/CHANGELOG.md#0.5.0-dev.18)

## [hc\_deepkey\_types-0.9.0-dev.14](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.14)

## [hdk-0.5.0-dev.17](crates/hdk/CHANGELOG.md#0.5.0-dev.17)

- Prevent “TODO” comments from being rendered in cargo docs.

## [holochain\_p2p-0.5.0-dev.18](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.18)

## [holochain\_state\_types-0.5.0-dev.12](crates/holochain_state_types/CHANGELOG.md#0.5.0-dev.12)

## [hdi-0.6.0-dev.14](crates/hdi/CHANGELOG.md#0.6.0-dev.14)

- Prevent “TODO” comments from being rendered in cargo docs.

## [holochain\_chc-0.2.0-dev.18](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.18)

## [kitsune\_p2p-0.5.0-dev.11](crates/kitsune_p2p/CHANGELOG.md#0.5.0-dev.11)

- Prevent “TODO” comments from being rendered in cargo docs.

## [hdk\_derive-0.5.0-dev.13](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.13)

## [holochain\_types-0.5.0-dev.18](crates/holochain_types/CHANGELOG.md#0.5.0-dev.18)

- Prevent “TODO” comments from being rendered in cargo docs.

## [kitsune\_p2p\_bootstrap\_client-0.5.0-dev.9](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.5.0-dev.9)

## [kitsune\_p2p\_fetch-0.5.0-dev.9](crates/kitsune_p2p_fetch/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_keystore-0.5.0-dev.17](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.17)

## [holochain\_sqlite-0.5.0-dev.17](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.17)

- Prevent “TODO” comments from being rendered in cargo docs.

## [kitsune\_p2p\_bootstrap-0.4.0-dev.9](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_zome\_types-0.5.0-dev.16](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.16)

- Prevent “TODO” comments from being rendered in cargo docs.

## [kitsune\_p2p\_types-0.5.0-dev.9](crates/kitsune_p2p_types/CHANGELOG.md#0.5.0-dev.9)

- Prevent “TODO” comments from being rendered in cargo docs.

## [holochain\_integrity\_types-0.5.0-dev.12](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-dev.12)

- Prevent “TODO” comments from being rendered in cargo docs.

## [holochain\_nonce-0.5.0-dev.2](crates/holochain_nonce/CHANGELOG.md#0.5.0-dev.2)

## [kitsune\_p2p\_block-0.5.0-dev.5](crates/kitsune_p2p_block/CHANGELOG.md#0.5.0-dev.5)

## [kitsune\_p2p\_dht-0.5.0-dev.3](crates/kitsune_p2p_dht/CHANGELOG.md#0.5.0-dev.3)

- Prevent “TODO” comments from being rendered in cargo docs.

## [holo\_hash-0.5.0-dev.7](crates/holo_hash/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_secure\_primitive-0.5.0-dev.1](crates/holochain_secure_primitive/CHANGELOG.md#0.5.0-dev.1)

- Prevent “TODO” comments from being rendered in cargo docs.

## [holochain\_timestamp-0.5.0-dev.1](crates/holochain_timestamp/CHANGELOG.md#0.5.0-dev.1)

## [kitsune\_p2p\_bin\_data-0.5.0-dev.5](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.5.0-dev.5)

## [fixt-0.5.0-dev.1](crates/fixt/CHANGELOG.md#0.5.0-dev.1)

- Prevent “TODO” comments from being rendered in cargo docs.

# 20250205.005133

## [hcterm-0.5.0-dev.17](crates/hcterm/CHANGELOG.md#0.5.0-dev.17)

## [holochain\_cli-0.5.0-dev.17](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.17)

## [holochain-0.5.0-dev.17](crates/holochain/CHANGELOG.md#0.5.0-dev.17)

- added admin\_api capability\_grant\_info for getting a list of grants valid and revoked from the source chain

## [holochain\_cli\_bundle-0.5.0-dev.17](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.17)

## [holochain\_cli\_sandbox-0.5.0-dev.17](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.17)

## [holochain\_cascade-0.5.0-dev.17](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.17)

## [holochain\_conductor\_config-0.5.0-dev.4](crates/holochain_conductor_config/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_conductor\_services-0.4.0-dev.17](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.17)

## [holochain\_test\_wasm\_common-0.5.0-dev.16](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.16)

## [holochain\_wasm\_test\_utils-0.5.0-dev.17](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.17)

## [holochain\_websocket-0.5.0-dev.17](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.17)

## [hc\_deepkey\_sdk-0.8.0-dev.16](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.16)

## [holochain\_conductor\_api-0.5.0-dev.17](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.17)

## [holochain\_state-0.5.0-dev.17](crates/holochain_state/CHANGELOG.md#0.5.0-dev.17)

## [hc\_deepkey\_types-0.9.0-dev.13](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.13)

## [hdk-0.5.0-dev.16](crates/hdk/CHANGELOG.md#0.5.0-dev.16)

## [holochain\_p2p-0.5.0-dev.17](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.17)

## [holochain\_state\_types-0.5.0-dev.11](crates/holochain_state_types/CHANGELOG.md#0.5.0-dev.11)

## [hdi-0.6.0-dev.13](crates/hdi/CHANGELOG.md#0.6.0-dev.13)

## [holochain\_chc-0.2.0-dev.17](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.17)

## [hdk\_derive-0.5.0-dev.12](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_types-0.5.0-dev.17](crates/holochain_types/CHANGELOG.md#0.5.0-dev.17)

## [holochain\_keystore-0.5.0-dev.16](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.16)

## [holochain\_sqlite-0.5.0-dev.16](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.16)

## [holochain\_zome\_types-0.5.0-dev.15](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.15)

## [holochain\_integrity\_types-0.5.0-dev.11](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-dev.11)

# 20250129.004417

## [hcterm-0.5.0-dev.16](crates/hcterm/CHANGELOG.md#0.5.0-dev.16)

## [holochain\_cli-0.5.0-dev.16](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.16)

## [holochain-0.5.0-dev.16](crates/holochain/CHANGELOG.md#0.5.0-dev.16)

- Remove the integration step from the app validation and authored ops workflows. Instead, integration is only handled by the integrate workflow.
- Add integration of `StoreRecord` and `StoreEntry` ops to integrate workflow.
- The integrate workflow now integrates **all** valid `RegisterAddLink` ops instead of only ones that link to a `StoreEntry`.
- Update doc-comment about CreateLink Action
- Fix issue where genesis actions weren’t integrated when others were ready to integrate. When nothing had been integrated yet then we started integration at the value of how many ops were `ready_to_integrate` so if we had other ops that were ready then the range started at them instead of at genesis (index 0).
- Update `await_consistency` test utility function so that it prints every inconsistent agent when it fails instead of just the first one.
- Rename the SQL queries that are used to set `RegisterAddLink` and `RegisterRemoveLink` ops to integrated

## [holochain\_cli\_bundle-0.5.0-dev.16](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.16)

## [holochain\_cli\_sandbox-0.5.0-dev.16](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.16)

- Revert `hc sandbox create` removal

## [holochain\_cascade-0.5.0-dev.16](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.16)

## [holochain\_conductor\_config-0.5.0-dev.3](crates/holochain_conductor_config/CHANGELOG.md#0.5.0-dev.3)

- Add `chc` and `unstable-dpki` feature flags

## [holochain\_conductor\_services-0.4.0-dev.16](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.16)

## [holochain\_test\_wasm\_common-0.5.0-dev.15](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.15)

## [holochain\_wasm\_test\_utils-0.5.0-dev.16](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.16)

## [holochain\_websocket-0.5.0-dev.16](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.16)

## [hc\_deepkey\_sdk-0.8.0-dev.15](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.15)

## [holochain\_conductor\_api-0.5.0-dev.16](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.16)

## [holochain\_state-0.5.0-dev.16](crates/holochain_state/CHANGELOG.md#0.5.0-dev.16)

## [hc\_deepkey\_types-0.9.0-dev.12](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.12)

## [hdk-0.5.0-dev.15](crates/hdk/CHANGELOG.md#0.5.0-dev.15)

## [holochain\_p2p-0.5.0-dev.16](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.16)

## [holochain\_state\_types-0.5.0-dev.10](crates/holochain_state_types/CHANGELOG.md#0.5.0-dev.10)

## [hdi-0.6.0-dev.12](crates/hdi/CHANGELOG.md#0.6.0-dev.12)

## [holochain\_chc-0.2.0-dev.16](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.16)

## [hdk\_derive-0.5.0-dev.11](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_types-0.5.0-dev.16](crates/holochain_types/CHANGELOG.md#0.5.0-dev.16)

## [holochain\_keystore-0.5.0-dev.15](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.15)

## [holochain\_sqlite-0.5.0-dev.15](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.15)

## [holochain\_zome\_types-0.5.0-dev.14](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.14)

## [holochain\_integrity\_types-0.5.0-dev.10](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-dev.10)

# 20250122.005106

## [hc\_service\_check-0.2.0-dev.9](crates/hc_service_check/CHANGELOG.md#0.2.0-dev.9)

## [hcterm-0.5.0-dev.15](crates/hcterm/CHANGELOG.md#0.5.0-dev.15)

## [holochain\_cli-0.5.0-dev.15](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.15)

## [holochain-0.5.0-dev.15](crates/holochain/CHANGELOG.md#0.5.0-dev.15)

- Update `holochain_wasmer_common`.

## [holochain\_cli\_bundle-0.5.0-dev.15](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.15)

- Update `holochain_wasmer_host`

## [holochain\_cli\_run\_local\_services-0.5.0-dev.9](crates/holochain_cli_run_local_services/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_cli\_sandbox-0.5.0-dev.15](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.15)

## [holochain\_cascade-0.5.0-dev.15](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.15)

## [holochain\_conductor\_config-0.5.0-dev.2](crates/holochain_conductor_config/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_conductor\_services-0.4.0-dev.15](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_test\_wasm\_common-0.5.0-dev.14](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.14)

## [holochain\_wasm\_test\_utils-0.5.0-dev.15](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.15)

## [holochain\_websocket-0.5.0-dev.15](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.15)

## [hc\_deepkey\_sdk-0.8.0-dev.14](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.14)

## [holochain\_conductor\_api-0.5.0-dev.15](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.15)

## [holochain\_state-0.5.0-dev.15](crates/holochain_state/CHANGELOG.md#0.5.0-dev.15)

## [hc\_deepkey\_types-0.9.0-dev.11](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.11)

## [hdk-0.5.0-dev.14](crates/hdk/CHANGELOG.md#0.5.0-dev.14)

- Update `holochain_wasmer_guest`.

## [holochain\_p2p-0.5.0-dev.15](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.15)

## [holochain\_state\_types-0.5.0-dev.9](crates/holochain_state_types/CHANGELOG.md#0.5.0-dev.9)

## [hdi-0.6.0-dev.11](crates/hdi/CHANGELOG.md#0.6.0-dev.11)

- Update `holochain_wasmer_guest`

## [holochain\_chc-0.2.0-dev.15](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.15)

## [kitsune\_p2p-0.5.0-dev.10](crates/kitsune_p2p/CHANGELOG.md#0.5.0-dev.10)

## [hdk\_derive-0.5.0-dev.10](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_types-0.5.0-dev.15](crates/holochain_types/CHANGELOG.md#0.5.0-dev.15)

## [kitsune\_p2p\_bootstrap\_client-0.5.0-dev.8](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.5.0-dev.8)

## [kitsune\_p2p\_fetch-0.5.0-dev.8](crates/kitsune_p2p_fetch/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_keystore-0.5.0-dev.14](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.14)

## [holochain\_sqlite-0.5.0-dev.14](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.14)

## [kitsune\_p2p\_bootstrap-0.4.0-dev.8](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.4.0-dev.8)

## [mr\_bundle-0.5.0-dev.3](crates/mr_bundle/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_zome\_types-0.5.0-dev.13](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.13)

- Update `holochain_wasmer_common`.

## [kitsune\_p2p\_types-0.5.0-dev.8](crates/kitsune_p2p_types/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_integrity\_types-0.5.0-dev.9](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_nonce-0.5.0-dev.1](crates/holochain_nonce/CHANGELOG.md#0.5.0-dev.1)

## [kitsune\_p2p\_block-0.5.0-dev.4](crates/kitsune_p2p_block/CHANGELOG.md#0.5.0-dev.4)

## [kitsune\_p2p\_dht-0.5.0-dev.2](crates/kitsune_p2p_dht/CHANGELOG.md#0.5.0-dev.2)

## [holo\_hash-0.5.0-dev.6](crates/holo_hash/CHANGELOG.md#0.5.0-dev.6)

- Update `holochain_wasmer_common`.

## [kitsune\_p2p\_bin\_data-0.5.0-dev.4](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.5.0-dev.4)

## [kitsune\_p2p\_dht\_arc-0.5.0-dev.2](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.5.0-dev.2)

## [kitsune\_p2p\_timestamp-0.5.0-dev.1](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.5.0-dev.1)

# 20250115.130248

## [hc\_service\_check-0.2.0-dev.8](crates/hc_service_check/CHANGELOG.md#0.2.0-dev.8)

## [hcterm-0.5.0-dev.14](crates/hcterm/CHANGELOG.md#0.5.0-dev.14)

## [holochain\_cli-0.5.0-dev.14](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.14)

## [holochain-0.5.0-dev.14](crates/holochain/CHANGELOG.md#0.5.0-dev.14)

- Remove support for x86\_64-darwin in Holonix. This is becoming hard to support in this version of Holonix. If you are relying on support for a mac with an Intel chip then please migrate to the new [Holonix](https://github.com/holochain/holonix?tab=readme-ov-file#holonix)
- Add two new commands to the `hc sandbox` for authenticating and making zome calls to a running conductor. See the sandbox documentation for usage instructions. \#4587
- Update `holochain_wasmer_host`, remove temporary fork of wasmer and update wasmer to 5.x.
- Disable wasmer module caching when using the feature flag `wasmer_wamr`, as caching is not relevevant when wasms are interpreted.
- Add a `--create-config` flag to handle config generation
- Add a `--config-schema` flag to `holochain` that prints out a json schema for the conductor config.

## [holochain\_cli\_bundle-0.5.0-dev.14](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.14)

- Update `holochain_wasmer_host`, remove temporary fork of wasmer and update wasmer to 5.x.

## [holochain\_cli\_run\_local\_services-0.5.0-dev.8](crates/holochain_cli_run_local_services/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_cli\_sandbox-0.5.0-dev.14](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.14)

- **BREAKING** : Config generation moved from `hc sandbox create` to holochain. Use `holochain --create-config` to generate conductor configurations
- Moved config generation code to a new crate `holochain_conductor_config`.

## [holochain\_cascade-0.5.0-dev.14](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.14)

## [holochain\_conductor\_config-0.5.0-dev.1](crates/holochain_conductor_config/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_conductor\_services-0.4.0-dev.14](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_test\_wasm\_common-0.5.0-dev.13](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.13)

## [holochain\_wasm\_test\_utils-0.5.0-dev.14](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.14)

## [holochain\_websocket-0.5.0-dev.14](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.14)

## [hc\_deepkey\_sdk-0.8.0-dev.13](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.13)

## [holochain\_conductor\_api-0.5.0-dev.14](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.14)

## [holochain\_state-0.5.0-dev.14](crates/holochain_state/CHANGELOG.md#0.5.0-dev.14)

## [hc\_deepkey\_types-0.9.0-dev.10](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.10)

## [hdk-0.5.0-dev.13](crates/hdk/CHANGELOG.md#0.5.0-dev.13)

- Update `holochain_wasmer_guest`.

## [holochain\_p2p-0.5.0-dev.14](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.14)

## [holochain\_state\_types-0.5.0-dev.8](crates/holochain_state_types/CHANGELOG.md#0.5.0-dev.8)

## [hdi-0.6.0-dev.10](crates/hdi/CHANGELOG.md#0.6.0-dev.10)

- Update `holochain_wasmer_guest`, remove temporary fork of wasmer and update wasmer to 5.x.

## [holochain\_chc-0.2.0-dev.14](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.14)

## [kitsune\_p2p-0.5.0-dev.9](crates/kitsune_p2p/CHANGELOG.md#0.5.0-dev.9)

## [hdk\_derive-0.5.0-dev.9](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_types-0.5.0-dev.14](crates/holochain_types/CHANGELOG.md#0.5.0-dev.14)

## [kitsune\_p2p\_bootstrap\_client-0.5.0-dev.7](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.5.0-dev.7)

## [kitsune\_p2p\_fetch-0.5.0-dev.7](crates/kitsune_p2p_fetch/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_keystore-0.5.0-dev.13](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.13)

## [holochain\_sqlite-0.5.0-dev.13](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.13)

## [kitsune\_p2p\_bootstrap-0.4.0-dev.7](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.4.0-dev.7)

## [mr\_bundle-0.5.0-dev.2](crates/mr_bundle/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_zome\_types-0.5.0-dev.12](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.12)

- Update `holochain_wasmer_common`.

## [kitsune\_p2p\_types-0.5.0-dev.7](crates/kitsune_p2p_types/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_integrity\_types-0.5.0-dev.8](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-dev.8)

## [kitsune\_p2p\_block-0.5.0-dev.3](crates/kitsune_p2p_block/CHANGELOG.md#0.5.0-dev.3)

## [holo\_hash-0.5.0-dev.5](crates/holo_hash/CHANGELOG.md#0.5.0-dev.5)

- Update `holochain_wasmer_common`.

## [kitsune\_p2p\_bin\_data-0.5.0-dev.3](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_util-0.5.0-dev.1](crates/holochain_util/CHANGELOG.md#0.5.0-dev.1)

# 20250108.004547

## [hcterm-0.5.0-dev.13](crates/hcterm/CHANGELOG.md#0.5.0-dev.13)

## [holochain\_cli-0.5.0-dev.13](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.13)

## [holochain-0.5.0-dev.13](crates/holochain/CHANGELOG.md#0.5.0-dev.13)

- Added LinkTag helper trait functions to go into and out with serialized bytes

## [holochain\_cli\_bundle-0.5.0-dev.13](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.13)

## [holochain\_cli\_sandbox-0.5.0-dev.13](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.13)

## [holochain\_cascade-0.5.0-dev.13](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.13)

## [holochain\_conductor\_api-0.5.0-dev.13](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.13)

## [holochain\_conductor\_services-0.4.0-dev.13](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_test\_wasm\_common-0.5.0-dev.12](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_wasm\_test\_utils-0.5.0-dev.13](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.13)

## [holochain\_websocket-0.5.0-dev.13](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.13)

## [hc\_deepkey\_sdk-0.8.0-dev.12](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.12)

## [holochain\_state-0.5.0-dev.13](crates/holochain_state/CHANGELOG.md#0.5.0-dev.13)

## [hc\_deepkey\_types-0.9.0-dev.9](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.9)

## [hdk-0.5.0-dev.12](crates/hdk/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_p2p-0.5.0-dev.13](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.13)

## [holochain\_state\_types-0.5.0-dev.7](crates/holochain_state_types/CHANGELOG.md#0.5.0-dev.7)

## [hdi-0.6.0-dev.9](crates/hdi/CHANGELOG.md#0.6.0-dev.9)

## [holochain\_chc-0.2.0-dev.13](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.13)

## [hdk\_derive-0.5.0-dev.8](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_types-0.5.0-dev.13](crates/holochain_types/CHANGELOG.md#0.5.0-dev.13)

## [holochain\_keystore-0.5.0-dev.12](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_sqlite-0.5.0-dev.12](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_zome\_types-0.5.0-dev.11](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_integrity\_types-0.5.0-dev.7](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-dev.7)

# 20250101.005800

## [hcterm-0.5.0-dev.12](crates/hcterm/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_cli-0.5.0-dev.12](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.12)

## [holochain-0.5.0-dev.12](crates/holochain/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_cli\_bundle-0.5.0-dev.12](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_cli\_sandbox-0.5.0-dev.12](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_cascade-0.5.0-dev.12](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_conductor\_api-0.5.0-dev.12](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_conductor\_services-0.4.0-dev.12](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_wasm\_test\_utils-0.5.0-dev.12](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_websocket-0.5.0-dev.12](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_state-0.5.0-dev.12](crates/holochain_state/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_p2p-0.5.0-dev.12](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_chc-0.2.0-dev.12](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.12)

## [holochain\_types-0.5.0-dev.12](crates/holochain_types/CHANGELOG.md#0.5.0-dev.12)

# 20241225.004431

## [hcterm-0.5.0-dev.11](crates/hcterm/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_cli-0.5.0-dev.11](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.11)

## [holochain-0.5.0-dev.11](crates/holochain/CHANGELOG.md#0.5.0-dev.11)

- Prevent duplicate calls to `init`. Previously, calling `init` directly would result in 2 calls to `init` if the zome had not been initialised yet and 1 call if the zome had been initialised. Now, calling `init` directly will result in 1 call by the conductor to initialise the zome and all subsequent calls to `init` will return `InitCallbackResult::Pass`. This both fixes surprising behavior and allows `init` to be called directly to initialise a zome if desired.

## [holochain\_cli\_bundle-0.5.0-dev.11](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_cli\_sandbox-0.5.0-dev.11](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_cascade-0.5.0-dev.11](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_conductor\_api-0.5.0-dev.11](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_conductor\_services-0.4.0-dev.11](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_test\_wasm\_common-0.5.0-dev.11](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_wasm\_test\_utils-0.5.0-dev.11](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_websocket-0.5.0-dev.11](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.11)

## [hc\_deepkey\_sdk-0.8.0-dev.11](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.11)

## [holochain\_state-0.5.0-dev.11](crates/holochain_state/CHANGELOG.md#0.5.0-dev.11)

## [hc\_deepkey\_types-0.9.0-dev.8](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.8)

## [hdk-0.5.0-dev.11](crates/hdk/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_p2p-0.5.0-dev.11](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.11)

## [hdi-0.6.0-dev.8](crates/hdi/CHANGELOG.md#0.6.0-dev.8)

## [holochain\_chc-0.2.0-dev.11](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.11)

## [holochain\_types-0.5.0-dev.11](crates/holochain_types/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_keystore-0.5.0-dev.11](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_sqlite-0.5.0-dev.11](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.11)

# 20241218.004735

## [hcterm-0.5.0-dev.10](crates/hcterm/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_cli-0.5.0-dev.10](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.10)

## [holochain-0.5.0-dev.10](crates/holochain/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_cli\_bundle-0.5.0-dev.10](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_cli\_sandbox-0.5.0-dev.10](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_cascade-0.5.0-dev.10](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_conductor\_api-0.5.0-dev.10](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_conductor\_services-0.4.0-dev.10](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_test\_wasm\_common-0.5.0-dev.10](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_wasm\_test\_utils-0.5.0-dev.10](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_websocket-0.5.0-dev.10](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.10)

## [hc\_deepkey\_sdk-0.8.0-dev.10](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.10)

## [holochain\_state-0.5.0-dev.10](crates/holochain_state/CHANGELOG.md#0.5.0-dev.10)

## [hc\_deepkey\_types-0.9.0-dev.7](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.7)

## [hdk-0.5.0-dev.10](crates/hdk/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_p2p-0.5.0-dev.10](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_state\_types-0.5.0-dev.6](crates/holochain_state_types/CHANGELOG.md#0.5.0-dev.6)

## [hdi-0.6.0-dev.7](crates/hdi/CHANGELOG.md#0.6.0-dev.7)

## [holochain\_chc-0.2.0-dev.10](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.10)

## [kitsune\_p2p-0.5.0-dev.8](crates/kitsune_p2p/CHANGELOG.md#0.5.0-dev.8)

## [hdk\_derive-0.5.0-dev.7](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_types-0.5.0-dev.10](crates/holochain_types/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_keystore-0.5.0-dev.10](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_sqlite-0.5.0-dev.10](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_zome\_types-0.5.0-dev.10](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_integrity\_types-0.5.0-dev.6](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-dev.6)

## [holo\_hash-0.5.0-dev.4](crates/holo_hash/CHANGELOG.md#0.5.0-dev.4)

# 20241211.005655

## [hcterm-0.5.0-dev.9](crates/hcterm/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_cli-0.5.0-dev.9](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.9)

## [holochain-0.5.0-dev.9](crates/holochain/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_cli\_bundle-0.5.0-dev.9](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_cli\_sandbox-0.5.0-dev.9](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_cascade-0.5.0-dev.9](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_conductor\_api-0.5.0-dev.9](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_conductor\_services-0.4.0-dev.9](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_test\_wasm\_common-0.5.0-dev.9](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_wasm\_test\_utils-0.5.0-dev.9](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_websocket-0.5.0-dev.9](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.9)

## [hc\_deepkey\_sdk-0.8.0-dev.9](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.9)

## [holochain\_state-0.5.0-dev.9](crates/holochain_state/CHANGELOG.md#0.5.0-dev.9)

## [hc\_deepkey\_types-0.9.0-dev.6](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.6)

## [hdk-0.5.0-dev.9](crates/hdk/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_p2p-0.5.0-dev.9](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_state\_types-0.5.0-dev.5](crates/holochain_state_types/CHANGELOG.md#0.5.0-dev.5)

## [hdi-0.6.0-dev.6](crates/hdi/CHANGELOG.md#0.6.0-dev.6)

## [holochain\_chc-0.2.0-dev.9](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.9)

## [hdk\_derive-0.5.0-dev.6](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_types-0.5.0-dev.9](crates/holochain_types/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_keystore-0.5.0-dev.9](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_sqlite-0.5.0-dev.9](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_zome\_types-0.5.0-dev.9](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_integrity\_types-0.5.0-dev.5](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-dev.5)

# 20241204.005132

## [hc\_service\_check-0.2.0-dev.7](crates/hc_service_check/CHANGELOG.md#0.2.0-dev.7)

## [hcterm-0.5.0-dev.8](crates/hcterm/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_cli-0.5.0-dev.8](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.8)

## [holochain-0.5.0-dev.8](crates/holochain/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_cli\_bundle-0.5.0-dev.8](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_cli\_run\_local\_services-0.5.0-dev.7](crates/holochain_cli_run_local_services/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_cli\_sandbox-0.5.0-dev.8](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_cascade-0.5.0-dev.8](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_conductor\_api-0.5.0-dev.8](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_conductor\_services-0.4.0-dev.8](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_test\_wasm\_common-0.5.0-dev.8](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_wasm\_test\_utils-0.5.0-dev.8](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_websocket-0.5.0-dev.8](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.8)

## [hc\_deepkey\_sdk-0.8.0-dev.8](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.8)

## [holochain\_state-0.5.0-dev.8](crates/holochain_state/CHANGELOG.md#0.5.0-dev.8)

## [hc\_deepkey\_types-0.9.0-dev.5](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.5)

## [hdk-0.5.0-dev.8](crates/hdk/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_p2p-0.5.0-dev.8](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_state\_types-0.5.0-dev.4](crates/holochain_state_types/CHANGELOG.md#0.5.0-dev.4)

## [hdi-0.6.0-dev.5](crates/hdi/CHANGELOG.md#0.6.0-dev.5)

## [holochain\_chc-0.2.0-dev.8](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.8)

## [kitsune\_p2p-0.5.0-dev.7](crates/kitsune_p2p/CHANGELOG.md#0.5.0-dev.7)

## [hdk\_derive-0.5.0-dev.5](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.5)

## [holochain\_types-0.5.0-dev.8](crates/holochain_types/CHANGELOG.md#0.5.0-dev.8)

## [kitsune\_p2p\_bootstrap\_client-0.5.0-dev.6](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.5.0-dev.6)

## [kitsune\_p2p\_fetch-0.5.0-dev.6](crates/kitsune_p2p_fetch/CHANGELOG.md#0.5.0-dev.6)

## [kitsune\_p2p\_mdns-0.5.0-dev.2](crates/kitsune_p2p_mdns/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_keystore-0.5.0-dev.8](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_sqlite-0.5.0-dev.8](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.8)

## [kitsune\_p2p\_bootstrap-0.4.0-dev.6](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_zome\_types-0.5.0-dev.8](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.8)

## [kitsune\_p2p\_types-0.5.0-dev.6](crates/kitsune_p2p_types/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_integrity\_types-0.5.0-dev.4](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-dev.4)

# 20241127.004859

- **BREAKING**: The `InstallAppPayload` now unifies all settings that are per role in a `roles_settings` field and as part of this change adds the option to specify custom modifiers at install time to override the modifiers defined in the dna manifest(s).
- `hc sandbox generate` and `hc sandbox call install-app` now have an additional optional argument `--roles-settings <path>` where a path to a yaml file can be passed to override role settings defined in the dna manifest(s). An example of such a yaml file can be found here: https://github.com/holochain/holochain/tree/develop/crates/hc\_sandbox/tests/fixtures/roles-settings.yaml

## [hcterm-0.5.0-dev.7](crates/hcterm/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_cli-0.5.0-dev.7](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.7)

## [holochain-0.5.0-dev.7](crates/holochain/CHANGELOG.md#0.5.0-dev.7)

- **BREAKING**: The `InstallAppPayload` now unifies all settings that are per role in a `roles_settings` field and as part of this change adds the option to specify custom modifiers at install time to override the modifiers defined in the dna manifest(s).
- Zome call authorization is split into autentication and authorization. Zome calls are authenticated when coming in over the network. The signature must match the hash of the serialized bytes, signed by the provenance of the call, as described above. This applies to zome calls over the App API as well as remote calls. Bridge calls, which are calls that zome call functions can make to other cells on the same conductor, do not require authentication. Authorization through zome call capabilities remains unchanged and is required for any kind of call as before.
- Remove `release-automation` crate from the `cargo update` script. `release-automation` isn’t used externally so compatibility with all dependency versions isn’t required and it often causes the job to fail.

## [holochain\_cli\_bundle-0.5.0-dev.7](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_cli\_sandbox-0.5.0-dev.7](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.7)

- `hc sandbox generate` and `hc sandbox call install-app` now have an additional optional argument `--roles-settings <path>` where a path to a yaml file can be passed to override role settings defined in the dna manifest(s). An example of such a yaml file can be found here: https://github.com/holochain/holochain/tree/develop/crates/hc\_sandbox/tests/fixtures/roles-settings.yaml

## [holochain\_cascade-0.5.0-dev.7](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_conductor\_api-0.5.0-dev.7](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_conductor\_services-0.4.0-dev.7](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_test\_wasm\_common-0.5.0-dev.7](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_wasm\_test\_utils-0.5.0-dev.7](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_websocket-0.5.0-dev.7](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.7)

## [hc\_deepkey\_sdk-0.8.0-dev.7](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.7)

## [holochain\_state-0.5.0-dev.7](crates/holochain_state/CHANGELOG.md#0.5.0-dev.7)

## [hdk-0.5.0-dev.7](crates/hdk/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_p2p-0.5.0-dev.7](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_chc-0.2.0-dev.7](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.7)

## [holochain\_types-0.5.0-dev.7](crates/holochain_types/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_keystore-0.5.0-dev.7](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_sqlite-0.5.0-dev.7](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_zome\_types-0.5.0-dev.7](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.7)

# 20241120.005400

## [hc\_service\_check-0.2.0-dev.6](crates/hc_service_check/CHANGELOG.md#0.2.0-dev.6)

## [hcterm-0.5.0-dev.6](crates/hcterm/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_cli-0.5.0-dev.6](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.6)

## [holochain-0.5.0-dev.6](crates/holochain/CHANGELOG.md#0.5.0-dev.6)

- **BREAKING**: Zome call API `AppRequest::CallZome` takes simple serialized bytes of the zome call parameters and the signature now. Previously client-side serialization of zome call parameters required to exactly match Holochain’s way of serializing, because Holochain re-serialized the parameters to verify the signature. This is no longer the case. The signature is generated for the **hash of the serialized bytes**, using the **SHA2 512-bit** hashing algorithm. In short, zome call params are serialized, then hashed and the hash is signed. The payload of the `CallZome` request is the serialized bytes and the signature. On the Holochain side the serialized bytes of the zome call parameters are hashed with the same SHA2 512-bit algorithm to verify the signature.

## [holochain\_cli\_bundle-0.5.0-dev.6](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_cli\_run\_local\_services-0.5.0-dev.6](crates/holochain_cli_run_local_services/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_cli\_sandbox-0.5.0-dev.6](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_cascade-0.5.0-dev.6](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_conductor\_api-0.5.0-dev.6](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_conductor\_services-0.4.0-dev.6](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_test\_wasm\_common-0.5.0-dev.6](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_wasm\_test\_utils-0.5.0-dev.6](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_websocket-0.5.0-dev.6](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.6)

## [hc\_deepkey\_sdk-0.8.0-dev.6](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.6)

## [holochain\_state-0.5.0-dev.6](crates/holochain_state/CHANGELOG.md#0.5.0-dev.6)

## [hc\_deepkey\_types-0.9.0-dev.4](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.4)

## [hdk-0.5.0-dev.6](crates/hdk/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_p2p-0.5.0-dev.6](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_state\_types-0.5.0-dev.3](crates/holochain_state_types/CHANGELOG.md#0.5.0-dev.3)

## [hdi-0.6.0-dev.4](crates/hdi/CHANGELOG.md#0.6.0-dev.4)

## [holochain\_chc-0.2.0-dev.6](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.6)

## [kitsune\_p2p-0.5.0-dev.6](crates/kitsune_p2p/CHANGELOG.md#0.5.0-dev.6)

## [hdk\_derive-0.5.0-dev.4](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_types-0.5.0-dev.6](crates/holochain_types/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_keystore-0.5.0-dev.6](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_sqlite-0.5.0-dev.6](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_zome\_types-0.5.0-dev.6](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_integrity\_types-0.5.0-dev.3](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-dev.3)

## [holo\_hash-0.5.0-dev.3](crates/holo_hash/CHANGELOG.md#0.5.0-dev.3)

# 20241113.005114

## [hc\_service\_check-0.2.0-dev.5](crates/hc_service_check/CHANGELOG.md#0.2.0-dev.5)

## [hcterm-0.5.0-dev.5](crates/hcterm/CHANGELOG.md#0.5.0-dev.5)

## [holochain\_cli-0.5.0-dev.5](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.5)

## [holochain-0.5.0-dev.5](crates/holochain/CHANGELOG.md#0.5.0-dev.5)

- **BREAKING** Countersigning has been put behind the feature `unstable-countersigning`. Even though in many use cases countersigning is expected to work correctly, it has known problems which can put the source chain into an unrecoverable state. Included in this feature is the HDK function `accept_countersigning_preflight_request` as well as `AppRequest`s related to countersigning and the counersigning workflow itself too. The `unstable-countersigning` feature is included in `unstable-functions`, hence when `unstable-functions` is enabled, so is `unstable-countersigning`.
- **BREAKING** The following HDK functions have been temporarily removed as “unstable”. They can be re-enabled by building Holochain with the “unstable-functions” feature flag:
  - `accept_countersigning_preflight_request`
  - `block_agent`
  - `unblock_agent`
  - `get_agent_key_lineage`
  - `is_same_agent`
  - `schedule`
  - the function `sleep` has been removed entirely because it wasn’t implemented
  - and the HDI function `is_same_agent` Note that installing apps that have been built with an HDK from before this change will not be possible to install on a conductor that has been built without the `unstable-functions` feature. You will get import errors when Holochain tries to compile the WASM. It is valid to install an app that has been compiled without the `unstable-functions` feature onto a conductor which has been compiled with `unstable-functions` but the reverse is not true. \#4371
- Fix a problem with countersigning where it would stay in resolution when entering an unknown state from a restart. This was intended behaviour previously to ensure the agent got a change to get online before giving up on countersigning but it is not necessary now that we consider network errors to be a failed resolution and always retry.

## [holochain\_cli\_bundle-0.5.0-dev.5](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.5)

## [holochain\_cli\_run\_local\_services-0.5.0-dev.5](crates/holochain_cli_run_local_services/CHANGELOG.md#0.5.0-dev.5)

## [holochain\_cli\_sandbox-0.5.0-dev.5](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.5)

## [holochain\_cascade-0.5.0-dev.5](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.5)

## [holochain\_conductor\_api-0.5.0-dev.5](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.5)

## [holochain\_conductor\_services-0.4.0-dev.5](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_test\_wasm\_common-0.5.0-dev.5](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.5)

## [holochain\_wasm\_test\_utils-0.5.0-dev.5](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.5)

## [holochain\_websocket-0.5.0-dev.5](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.5)

## [hc\_deepkey\_sdk-0.8.0-dev.5](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.5)

## [holochain\_state-0.5.0-dev.5](crates/holochain_state/CHANGELOG.md#0.5.0-dev.5)

## [hc\_deepkey\_types-0.9.0-dev.3](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.3)

## [hdk-0.5.0-dev.5](crates/hdk/CHANGELOG.md#0.5.0-dev.5)

## [holochain\_p2p-0.5.0-dev.5](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.5)

## [hdi-0.6.0-dev.3](crates/hdi/CHANGELOG.md#0.6.0-dev.3)

## [holochain\_chc-0.2.0-dev.5](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.5)

## [kitsune\_p2p-0.5.0-dev.5](crates/kitsune_p2p/CHANGELOG.md#0.5.0-dev.5)

## [hdk\_derive-0.5.0-dev.3](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_types-0.5.0-dev.5](crates/holochain_types/CHANGELOG.md#0.5.0-dev.5)

## [kitsune\_p2p\_bootstrap\_client-0.5.0-dev.5](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.5.0-dev.5)

## [kitsune\_p2p\_fetch-0.5.0-dev.5](crates/kitsune_p2p_fetch/CHANGELOG.md#0.5.0-dev.5)

## [holochain\_keystore-0.5.0-dev.5](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.5)

## [holochain\_sqlite-0.5.0-dev.5](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.5)

## [kitsune\_p2p\_bootstrap-0.4.0-dev.5](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.4.0-dev.5)

## [mr\_bundle-0.5.0-dev.1](crates/mr_bundle/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_zome\_types-0.5.0-dev.5](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.5)

## [kitsune\_p2p\_types-0.5.0-dev.5](crates/kitsune_p2p_types/CHANGELOG.md#0.5.0-dev.5)

# 20241106.004411

## [hc\_service\_check-0.2.0-dev.4](crates/hc_service_check/CHANGELOG.md#0.2.0-dev.4)

## [hcterm-0.5.0-dev.4](crates/hcterm/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_cli-0.5.0-dev.4](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.4)

## [holochain-0.5.0-dev.4](crates/holochain/CHANGELOG.md#0.5.0-dev.4)

- **BREAKING**: As the DPKI feature is unstable and incomplete, it is disabled with default cargo features and put behind a feature called `unstable-dpki`. If this feature is specified at compile time, DPKI is enabled by default.
- **BREAKING**: Issuing and persisting warrants is behind a feature `unstable-warrants` now. Warrants have not been tested extensively and there is no way to recover from a warrant. Hence the feature is considered unstable and must be explicitly enabled. Note that once warrants are issued some functions or calls may not work correctly.
- **BREAKING**: Conductor::get\_dna\_definitions now returns an `IndexMap` to ensure consistent ordering.
- Add test to make sure sys validation rejects deleting a delete. Unit tests to get zomes to invoke for app validation were removed for these cases of deleting a delete, because the code path cannot be reached by the system.
- Added a new feature “unstable-sharding” which puts the network sharding behind a feature flag. It will not be possible to configure network sharding unless Holochain is built with this feature enabled. By default, the network tuning parameter `gossip_dynamic_arcs` is ignored, and the parameter `gossip_arc_clamping` must be set to either `"full"` or `"empty"`, the previous default value of `"none"` will prevent the conductor from starting. We intend to stabilise this feature in the future, and it will return to being available without a feature flag. \#4344

## [holochain\_cli\_bundle-0.5.0-dev.4](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_cli\_run\_local\_services-0.5.0-dev.4](crates/holochain_cli_run_local_services/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_cli\_sandbox-0.5.0-dev.4](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_cascade-0.5.0-dev.4](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_conductor\_api-0.5.0-dev.4](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_conductor\_services-0.4.0-dev.4](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_test\_wasm\_common-0.5.0-dev.4](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_wasm\_test\_utils-0.5.0-dev.4](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_websocket-0.5.0-dev.4](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.4)

## [hc\_deepkey\_sdk-0.8.0-dev.4](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.4)

## [holochain\_state-0.5.0-dev.4](crates/holochain_state/CHANGELOG.md#0.5.0-dev.4)

## [hc\_deepkey\_types-0.9.0-dev.2](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.2)

## [hdk-0.5.0-dev.4](crates/hdk/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_p2p-0.5.0-dev.4](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_state\_types-0.5.0-dev.2](crates/holochain_state_types/CHANGELOG.md#0.5.0-dev.2)

## [hdi-0.6.0-dev.2](crates/hdi/CHANGELOG.md#0.6.0-dev.2)

## [holochain\_chc-0.2.0-dev.4](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.4)

## [kitsune\_p2p-0.5.0-dev.4](crates/kitsune_p2p/CHANGELOG.md#0.5.0-dev.4)

- Removed `network_type` from `KitsuneP2pConfig`

## [hdk\_derive-0.5.0-dev.2](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_types-0.5.0-dev.4](crates/holochain_types/CHANGELOG.md#0.5.0-dev.4)

## [kitsune\_p2p\_bootstrap\_client-0.5.0-dev.4](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.5.0-dev.4)

## [kitsune\_p2p\_fetch-0.5.0-dev.4](crates/kitsune_p2p_fetch/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_keystore-0.5.0-dev.4](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_sqlite-0.5.0-dev.4](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.4)

## [kitsune\_p2p\_bootstrap-0.4.0-dev.4](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_zome\_types-0.5.0-dev.4](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.4)

## [kitsune\_p2p\_types-0.5.0-dev.4](crates/kitsune_p2p_types/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_integrity\_types-0.5.0-dev.2](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-dev.2)

## [kitsune\_p2p\_block-0.5.0-dev.2](crates/kitsune_p2p_block/CHANGELOG.md#0.5.0-dev.2)

## [holo\_hash-0.5.0-dev.2](crates/holo_hash/CHANGELOG.md#0.5.0-dev.2)

- **BREAKING** Renamed `from_raw_39_panicky` to `from_raw_39`.
- Added function `try_from_raw_39` which returns an Err instead of panicking.
- Added function `try_from_raw_36_and_type` which returns an Err instead of panicking.

## [kitsune\_p2p\_bin\_data-0.5.0-dev.2](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.5.0-dev.2)

# 20241030.004523

## [hc\_service\_check-0.2.0-dev.3](crates/hc_service_check/CHANGELOG.md#0.2.0-dev.3)

## [hcterm-0.5.0-dev.3](crates/hcterm/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_cli-0.5.0-dev.3](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.3)

## [holochain-0.5.0-dev.3](crates/holochain/CHANGELOG.md#0.5.0-dev.3)

- Use of WasmZome preserialized\_path has been **deprecated**. Please use the wasm interpreter instead.

- Conductor::get\_dna\_definitions now returns an `IndexMap` to ensure consistent ordering.

## [holochain\_cli\_bundle-0.5.0-dev.3](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.3)

- The flag `--dylib-ios` in `hc bundle dna pack` has been **deprecated**. Please use the wasm interpreter instead.

## [holochain\_cli\_run\_local\_services-0.5.0-dev.3](crates/holochain_cli_run_local_services/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_cli\_sandbox-0.5.0-dev.3](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_cascade-0.5.0-dev.3](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_conductor\_api-0.5.0-dev.3](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.3)

- AppInfo field `cell_info` is now an `IndexMap` to ensure consistent ordering.

## [holochain\_conductor\_services-0.4.0-dev.3](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_test\_wasm\_common-0.5.0-dev.3](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_wasm\_test\_utils-0.5.0-dev.3](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_websocket-0.5.0-dev.3](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.3)

## [hc\_deepkey\_sdk-0.8.0-dev.3](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.3)

## [holochain\_state-0.5.0-dev.3](crates/holochain_state/CHANGELOG.md#0.5.0-dev.3)

## [hdk-0.5.0-dev.3](crates/hdk/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_p2p-0.5.0-dev.3](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_chc-0.2.0-dev.3](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.3)

## [kitsune\_p2p-0.5.0-dev.3](crates/kitsune_p2p/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_types-0.5.0-dev.3](crates/holochain_types/CHANGELOG.md#0.5.0-dev.3)

- InstalledAppCommon field `role_assignments` is now an IndexMap to ensure consisent ordering.
- ZomeManifest dylib has been **deprecated**. Please use the wasm interpreter instead.

## [kitsune\_p2p\_bootstrap\_client-0.5.0-dev.3](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.5.0-dev.3)

## [kitsune\_p2p\_fetch-0.5.0-dev.3](crates/kitsune_p2p_fetch/CHANGELOG.md#0.5.0-dev.3)

## [kitsune\_p2p\_mdns-0.5.0-dev.1](crates/kitsune_p2p_mdns/CHANGELOG.md#0.5.0-dev.1)

- Bump libmdns to 0.9.1 to avoid constantly logged warnings of “Address already in use”

## [kitsune\_p2p\_proxy-0.5.0-dev.3](crates/kitsune_p2p_proxy/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_keystore-0.5.0-dev.3](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_sqlite-0.5.0-dev.3](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.3)

## [kitsune\_p2p\_bootstrap-0.4.0-dev.3](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_zome\_types-0.5.0-dev.3](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.3)

- WasmZome preserialized\_path has been **deprecated**. Please use the wasm interpreter instead.

## [kitsune\_p2p\_types-0.5.0-dev.3](crates/kitsune_p2p_types/CHANGELOG.md#0.5.0-dev.3)

# 20241023.004427

## [hc\_service\_check-0.2.0-dev.2](crates/hc_service_check/CHANGELOG.md#0.2.0-dev.2)

## [hcterm-0.5.0-dev.2](crates/hcterm/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_cli-0.5.0-dev.2](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.2)

## [holochain-0.5.0-dev.2](crates/holochain/CHANGELOG.md#0.5.0-dev.2)

- Add App API calls to interact with an unresolvable countersigning session. State of countersigning can be queried with `AppRequest::GetCountersigningSessionState`, an unresolvable session can be abandoned using `AppRequest::AbandonCountersigningSession` or force-published by making `AppRequest::PublishCountersigningSession`. Abandoning and publishing is only possible for sessions that have been through automatic resolution at least once where Holochain has not been able to make a decision. \#4253

## [holochain\_cli\_bundle-0.5.0-dev.2](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_cli\_run\_local\_services-0.5.0-dev.2](crates/holochain_cli_run_local_services/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_cli\_sandbox-0.5.0-dev.2](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_cascade-0.5.0-dev.2](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_conductor\_api-0.5.0-dev.2](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_conductor\_services-0.4.0-dev.2](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_test\_wasm\_common-0.5.0-dev.2](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_wasm\_test\_utils-0.5.0-dev.2](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_websocket-0.5.0-dev.2](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.2)

## [hc\_deepkey\_sdk-0.8.0-dev.2](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.2)

## [holochain\_state-0.5.0-dev.2](crates/holochain_state/CHANGELOG.md#0.5.0-dev.2)

## [hdk-0.5.0-dev.2](crates/hdk/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_p2p-0.5.0-dev.2](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_chc-0.2.0-dev.2](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.2)

## [kitsune\_p2p-0.5.0-dev.2](crates/kitsune_p2p/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_types-0.5.0-dev.2](crates/holochain_types/CHANGELOG.md#0.5.0-dev.2)

## [kitsune\_p2p\_bootstrap\_client-0.5.0-dev.2](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.5.0-dev.2)

## [kitsune\_p2p\_fetch-0.5.0-dev.2](crates/kitsune_p2p_fetch/CHANGELOG.md#0.5.0-dev.2)

## [kitsune\_p2p\_proxy-0.5.0-dev.2](crates/kitsune_p2p_proxy/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_keystore-0.5.0-dev.2](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_sqlite-0.5.0-dev.2](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.2)

## [kitsune\_p2p\_bootstrap-0.4.0-dev.2](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_zome\_types-0.5.0-dev.2](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.2)

## [kitsune\_p2p\_types-0.5.0-dev.2](crates/kitsune_p2p_types/CHANGELOG.md#0.5.0-dev.2)

# 20241016.174505

## [hc\_service\_check-0.2.0-dev.1](crates/hc_service_check/CHANGELOG.md#0.2.0-dev.1)

## [hcterm-0.5.0-dev.1](crates/hcterm/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_cli-0.5.0-dev.1](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.1)

## [holochain-0.5.0-dev.1](crates/holochain/CHANGELOG.md#0.5.0-dev.1)

- AdminRequest::ListApps is now sorted by the new AppInfo field `installed_at`, in descending order
- Return a `RibosomeError` when there is a serialisation error invoking a zome callback. For example, if they have an invalid return type or parameters. This error bubbles-up and causes the zome call to fail, giving nicer errors and removing the panic which crashed the conductor in these situations. \#3803

## [holochain\_cli\_bundle-0.5.0-dev.1](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_cli\_run\_local\_services-0.5.0-dev.1](crates/holochain_cli_run_local_services/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_cli\_sandbox-0.5.0-dev.1](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_cascade-0.5.0-dev.1](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_conductor\_api-0.5.0-dev.1](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.1)

- AppInfo now includes a field `installed_at` with the timestamp that the app was installed

## [holochain\_conductor\_services-0.4.0-dev.1](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_test\_wasm\_common-0.5.0-dev.1](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_wasm\_test\_utils-0.5.0-dev.1](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_websocket-0.5.0-dev.1](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.1)

## [hc\_deepkey\_sdk-0.8.0-dev.1](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.1)

## [holochain\_state-0.5.0-dev.1](crates/holochain_state/CHANGELOG.md#0.5.0-dev.1)

## [hc\_deepkey\_types-0.9.0-dev.1](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.1)

## [hdk-0.5.0-dev.1](crates/hdk/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_p2p-0.5.0-dev.1](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_state\_types-0.5.0-dev.1](crates/holochain_state_types/CHANGELOG.md#0.5.0-dev.1)

## [hdi-0.6.0-dev.1](crates/hdi/CHANGELOG.md#0.6.0-dev.1)

## [holochain\_chc-0.2.0-dev.1](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.1)

## [kitsune\_p2p-0.5.0-dev.1](crates/kitsune_p2p/CHANGELOG.md#0.5.0-dev.1)

## [hdk\_derive-0.5.0-dev.1](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_types-0.5.0-dev.1](crates/holochain_types/CHANGELOG.md#0.5.0-dev.1)

- InstalledAppCommon now includes a field `installed_at` with the timestamp that the app was installed

## [kitsune\_p2p\_bootstrap\_client-0.5.0-dev.1](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.5.0-dev.1)

## [kitsune\_p2p\_fetch-0.5.0-dev.1](crates/kitsune_p2p_fetch/CHANGELOG.md#0.5.0-dev.1)

## [kitsune\_p2p\_proxy-0.5.0-dev.1](crates/kitsune_p2p_proxy/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_keystore-0.5.0-dev.1](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_sqlite-0.5.0-dev.1](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.1)

## [kitsune\_p2p\_bootstrap-0.4.0-dev.1](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_zome\_types-0.5.0-dev.1](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.1)

## [kitsune\_p2p\_types-0.5.0-dev.1](crates/kitsune_p2p_types/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_integrity\_types-0.5.0-dev.1](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-dev.1)

## [kitsune\_p2p\_block-0.5.0-dev.1](crates/kitsune_p2p_block/CHANGELOG.md#0.5.0-dev.1)

## [kitsune\_p2p\_dht-0.5.0-dev.1](crates/kitsune_p2p_dht/CHANGELOG.md#0.5.0-dev.1)

## [holo\_hash-0.5.0-dev.1](crates/holo_hash/CHANGELOG.md#0.5.0-dev.1)

## [kitsune\_p2p\_bin\_data-0.5.0-dev.1](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.5.0-dev.1)

## [kitsune\_p2p\_dht\_arc-0.5.0-dev.1](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_trace-0.5.0-dev.1](crates/holochain_trace/CHANGELOG.md#0.5.0-dev.1)

# 20241009.004404

## [hc\_service\_check-0.2.0-dev.0](crates/hc_service_check/CHANGELOG.md#0.2.0-dev.0)

## [hcterm-0.5.0-dev.0](crates/hcterm/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_cli-0.5.0-dev.0](crates/holochain_cli/CHANGELOG.md#0.5.0-dev.0)

## [holochain-0.5.0-dev.0](crates/holochain/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_cli\_bundle-0.5.0-dev.0](crates/holochain_cli_bundle/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_cli\_run\_local\_services-0.5.0-dev.0](crates/holochain_cli_run_local_services/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_cli\_sandbox-0.5.0-dev.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_cascade-0.5.0-dev.0](crates/holochain_cascade/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_conductor\_api-0.5.0-dev.0](crates/holochain_conductor_api/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_conductor\_services-0.4.0-dev.0](crates/holochain_conductor_services/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_metrics-0.5.0-dev.0](crates/holochain_metrics/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_test\_wasm\_common-0.5.0-dev.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_wasm\_test\_utils-0.5.0-dev.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_websocket-0.5.0-dev.0](crates/holochain_websocket/CHANGELOG.md#0.5.0-dev.0)

## [hc\_deepkey\_sdk-0.8.0-dev.0](crates/hc_deepkey_sdk/CHANGELOG.md#0.8.0-dev.0)

## [holochain\_state-0.5.0-dev.0](crates/holochain_state/CHANGELOG.md#0.5.0-dev.0)

## [hc\_deepkey\_types-0.9.0-dev.0](crates/hc_deepkey_types/CHANGELOG.md#0.9.0-dev.0)

## [hdk-0.5.0-dev.0](crates/hdk/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_p2p-0.5.0-dev.0](crates/holochain_p2p/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_state\_types-0.5.0-dev.0](crates/holochain_state_types/CHANGELOG.md#0.5.0-dev.0)

## [hc\_sleuth-0.5.0-dev.0](crates/hc_sleuth/CHANGELOG.md#0.5.0-dev.0)

## [hdi-0.6.0-dev.0](crates/hdi/CHANGELOG.md#0.6.0-dev.0)

## [holochain\_chc-0.2.0-dev.0](crates/holochain_chc/CHANGELOG.md#0.2.0-dev.0)

## [aitia-0.4.0-dev.0](crates/aitia/CHANGELOG.md#0.4.0-dev.0)

## [hdk\_derive-0.5.0-dev.0](crates/hdk_derive/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_types-0.5.0-dev.0](crates/holochain_types/CHANGELOG.md#0.5.0-dev.0)

## [kitsune\_p2p-0.5.0-dev.0](crates/kitsune_p2p/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_keystore-0.5.0-dev.0](crates/holochain_keystore/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_sqlite-0.5.0-dev.0](crates/holochain_sqlite/CHANGELOG.md#0.5.0-dev.0)

## [kitsune\_p2p\_bootstrap\_client-0.5.0-dev.0](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.5.0-dev.0)

## [kitsune\_p2p\_fetch-0.5.0-dev.0](crates/kitsune_p2p_fetch/CHANGELOG.md#0.5.0-dev.0)

## [kitsune\_p2p\_mdns-0.5.0-dev.0](crates/kitsune_p2p_mdns/CHANGELOG.md#0.5.0-dev.0)

## [kitsune\_p2p\_proxy-0.5.0-dev.0](crates/kitsune_p2p_proxy/CHANGELOG.md#0.5.0-dev.0)

## [mr\_bundle-0.5.0-dev.0](crates/mr_bundle/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_zome\_types-0.5.0-dev.0](crates/holochain_zome_types/CHANGELOG.md#0.5.0-dev.0)

## [kitsune\_p2p\_bootstrap-0.4.0-dev.0](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_integrity\_types-0.5.0-dev.0](crates/holochain_integrity_types/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_nonce-0.5.0-dev.0](crates/holochain_nonce/CHANGELOG.md#0.5.0-dev.0)

## [kitsune\_p2p\_block-0.5.0-dev.0](crates/kitsune_p2p_block/CHANGELOG.md#0.5.0-dev.0)

## [kitsune\_p2p\_types-0.5.0-dev.0](crates/kitsune_p2p_types/CHANGELOG.md#0.5.0-dev.0)

## [holo\_hash-0.5.0-dev.0](crates/holo_hash/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_secure\_primitive-0.5.0-dev.0](crates/holochain_secure_primitive/CHANGELOG.md#0.5.0-dev.0)

## [kitsune\_p2p\_bin\_data-0.5.0-dev.0](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.5.0-dev.0)

## [kitsune\_p2p\_dht-0.5.0-dev.0](crates/kitsune_p2p_dht/CHANGELOG.md#0.5.0-dev.0)

## [fixt-0.5.0-dev.0](crates/fixt/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_util-0.5.0-dev.0](crates/holochain_util/CHANGELOG.md#0.5.0-dev.0)

## [kitsune\_p2p\_dht\_arc-0.5.0-dev.0](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_trace-0.5.0-dev.0](crates/holochain_trace/CHANGELOG.md#0.5.0-dev.0)

## [kitsune\_p2p\_timestamp-0.5.0-dev.0](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.5.0-dev.0)

# 20241002.004426

## [hcterm-0.4.0-dev.28](crates/hcterm/CHANGELOG.md#0.4.0-dev.28)

## [holochain\_cli-0.4.0-dev.28](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.28)

## [holochain-0.4.0-dev.28](crates/holochain/CHANGELOG.md#0.4.0-dev.28)

## [holochain\_cli\_bundle-0.4.0-dev.27](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.27)

## [holochain\_cli\_sandbox-0.4.0-dev.28](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.28)

## [holochain\_cascade-0.4.0-dev.28](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.28)

## [holochain\_conductor\_api-0.4.0-dev.28](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.28)

## [holochain\_conductor\_services-0.3.0-dev.28](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.28)

## [holochain\_wasm\_test\_utils-0.4.0-dev.27](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.27)

## [holochain\_websocket-0.4.0-dev.27](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.27)

## [holochain\_state-0.4.0-dev.28](crates/holochain_state/CHANGELOG.md#0.4.0-dev.28)

## [holochain\_p2p-0.4.0-dev.28](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.28)

## [hc\_sleuth-0.4.0-dev.27](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.27)

## [holochain\_chc-0.1.0-dev.8](crates/holochain_chc/CHANGELOG.md#0.1.0-dev.8)

## [holochain\_types-0.4.0-dev.27](crates/holochain_types/CHANGELOG.md#0.4.0-dev.27)

# 20240926.150323

## [hc\_service\_check-0.1.0-dev.19](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.19)

## [hcterm-0.4.0-dev.27](crates/hcterm/CHANGELOG.md#0.4.0-dev.27)

## [holochain\_cli-0.4.0-dev.27](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.27)

## [holochain-0.4.0-dev.27](crates/holochain/CHANGELOG.md#0.4.0-dev.27)

- HC sandbox: Fix `--no-dpki` option which previously enabled DPKI in the conductor when set, instead of disabling it.
- Remove the out-dated `validation_callback_allow_multiple_identical_agent_activity_fetches` test. Originally, it was to test that an identical op is only fetched from the network once and then looked up in the cache. After a refactor of production code this was no longer the case and so the test was refactored to check that it can fetch from the network multiple times. There can be no guarantee that it will do one over the other so the test is naturally flaky.
- Update the following tests to add a wait for gossip before creating ops. This adds an extra delay and makes sure that the conductors see each other before continuing with the tests.
  - `multi_create_link_validation`
  - `session_rollback_with_chc_enabled`
  - `alice_can_recover_from_a_session_timeout`
  - `should_be_able_to_schedule_functions_during_session`
- Update Makefile default recipe to use the new recipes that build and test the workspace with the feature flags `wasmer_sys` and `wasmer_wamr`. \#4284
- Add support for parsing the lint-level as a set in the Nix holochain module. e.g. `nursery = { level = "allow", priority = -1 }`. \#4284
- Add the `nix/` directory as a watch point for `direnv` so it reloads the `devShell` if a file changes in that directory. \#4284

## [holochain\_cli\_bundle-0.4.0-dev.26](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.26)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.18](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_cli\_sandbox-0.4.0-dev.27](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.27)

## [holochain\_cascade-0.4.0-dev.27](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.27)

## [holochain\_conductor\_api-0.4.0-dev.27](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.27)

## [holochain\_conductor\_services-0.3.0-dev.27](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.27)

## [holochain\_test\_wasm\_common-0.4.0-dev.19](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.19)

## [holochain\_wasm\_test\_utils-0.4.0-dev.26](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.26)

## [holochain\_websocket-0.4.0-dev.26](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.26)

## [hc\_deepkey\_sdk-0.7.0-dev.8](crates/hc_deepkey_sdk/CHANGELOG.md#0.7.0-dev.8)

## [holochain\_state-0.4.0-dev.27](crates/holochain_state/CHANGELOG.md#0.4.0-dev.27)

## [hc\_deepkey\_types-0.8.0-dev.8](crates/hc_deepkey_types/CHANGELOG.md#0.8.0-dev.8)

## [hdk-0.4.0-dev.19](crates/hdk/CHANGELOG.md#0.4.0-dev.19)

## [holochain\_p2p-0.4.0-dev.27](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.27)

## [hc\_sleuth-0.4.0-dev.26](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.26)

## [hdi-0.5.0-dev.17](crates/hdi/CHANGELOG.md#0.5.0-dev.17)

## [holochain\_chc-0.1.0-dev.7](crates/holochain_chc/CHANGELOG.md#0.1.0-dev.7)

## [holochain\_types-0.4.0-dev.26](crates/holochain_types/CHANGELOG.md#0.4.0-dev.26)

## [kitsune\_p2p-0.4.0-dev.23](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.23)

## [holochain\_keystore-0.4.0-dev.24](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.24)

## [holochain\_sqlite-0.4.0-dev.23](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.23)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.16](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.16)

## [kitsune\_p2p\_fetch-0.4.0-dev.15](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.15)

## [kitsune\_p2p\_proxy-0.4.0-dev.15](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.15)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.16](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.16)

## [kitsune\_p2p\_types-0.4.0-dev.15](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.15)

# 20240925.004452

## [hc\_service\_check-0.1.0-dev.18](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.18)

## [hcterm-0.4.0-dev.26](crates/hcterm/CHANGELOG.md#0.4.0-dev.26)

## [holochain\_cli-0.4.0-dev.26](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.26)

## [holochain-0.4.0-dev.26](crates/holochain/CHANGELOG.md#0.4.0-dev.26)

- Countersigning sessions no longer unlock at the end time without checking the outcome. There is a new workflow which will take appropriate actions when the session completes or times out. The majority of the logic is unchanged except for timeouts. If a timeout occurs and Holochain has been up throughout the session then the session will be abandoned. If Holochain crashes or is restarted during the session but is able to recover state from the database, it will attempt to discover what the other participants did. This changes a failure mode that used to be silent to one that will explicitly prevent new writes to your source chain. We are going to provide tooling to resolve this situation in the following change. \#4188
- Internal rework of chain locking logic. This is used when a countersigning session is in progress, to prevent other actions from being committed during the session. There was a race condition where two countersigning sessions being run one after another could result in responses relevant to the first session accidentally unlocking the new session. That effectively meant that on a larger network, countersigning sessions would get cancelled when nothing had actually gone wrong. The rework of locking made fixing the bug simpler, but the key to the fix was in the `countersigning_success` function. That now checks that incoming signatures are actually for the current session. \#4148

## [holochain\_cli\_bundle-0.4.0-dev.25](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.25)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.17](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.17)

## [holochain\_cli\_sandbox-0.4.0-dev.26](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.26)

## [holochain\_cascade-0.4.0-dev.26](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.26)

## [holochain\_conductor\_api-0.4.0-dev.26](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.26)

## [holochain\_conductor\_services-0.3.0-dev.26](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.26)

## [holochain\_test\_wasm\_common-0.4.0-dev.18](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_wasm\_test\_utils-0.4.0-dev.25](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.25)

## [holochain\_websocket-0.4.0-dev.25](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.25)

## [hc\_deepkey\_sdk-0.7.0-dev.7](crates/hc_deepkey_sdk/CHANGELOG.md#0.7.0-dev.7)

## [holochain\_state-0.4.0-dev.26](crates/holochain_state/CHANGELOG.md#0.4.0-dev.26)

## [hc\_deepkey\_types-0.8.0-dev.7](crates/hc_deepkey_types/CHANGELOG.md#0.8.0-dev.7)

## [hdk-0.4.0-dev.18](crates/hdk/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_p2p-0.4.0-dev.26](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.26)

## [holochain\_state\_types-0.4.0-dev.15](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.15)

## [hc\_sleuth-0.4.0-dev.25](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.25)

## [hdi-0.5.0-dev.16](crates/hdi/CHANGELOG.md#0.5.0-dev.16)

## [holochain\_chc-0.1.0-dev.6](crates/holochain_chc/CHANGELOG.md#0.1.0-dev.6)

## [aitia-0.3.0-dev.6](crates/aitia/CHANGELOG.md#0.3.0-dev.6)

## [hdk\_derive-0.4.0-dev.15](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_types-0.4.0-dev.25](crates/holochain_types/CHANGELOG.md#0.4.0-dev.25)

## [kitsune\_p2p-0.4.0-dev.22](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.22)

## [holochain\_keystore-0.4.0-dev.23](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.23)

## [holochain\_sqlite-0.4.0-dev.22](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.22)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.15](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.15)

## [kitsune\_p2p\_fetch-0.4.0-dev.14](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.14)

## [kitsune\_p2p\_mdns-0.4.0-dev.3](crates/kitsune_p2p_mdns/CHANGELOG.md#0.4.0-dev.3)

## [kitsune\_p2p\_proxy-0.4.0-dev.14](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.14)

## [mr\_bundle-0.4.0-dev.8](crates/mr_bundle/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_zome\_types-0.4.0-dev.18](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.18)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.15](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.15)

## [holochain\_integrity\_types-0.4.0-dev.15](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.15)

## [kitsune\_p2p\_block-0.4.0-dev.12](crates/kitsune_p2p_block/CHANGELOG.md#0.4.0-dev.12)

## [kitsune\_p2p\_types-0.4.0-dev.14](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.14)

## [holo\_hash-0.4.0-dev.13](crates/holo_hash/CHANGELOG.md#0.4.0-dev.13)

## [kitsune\_p2p\_bin\_data-0.4.0-dev.12](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.4.0-dev.12)

## [kitsune\_p2p\_dht-0.4.0-dev.10](crates/kitsune_p2p_dht/CHANGELOG.md#0.4.0-dev.10)

## [fixt-0.4.0-dev.4](crates/fixt/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_util-0.4.0-dev.5](crates/holochain_util/CHANGELOG.md#0.4.0-dev.5)

## [kitsune\_p2p\_dht\_arc-0.4.0-dev.10](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_trace-0.4.0-dev.6](crates/holochain_trace/CHANGELOG.md#0.4.0-dev.6)

# 20240918.004220

## [hc\_service\_check-0.1.0-dev.17](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.17)

## [hcterm-0.4.0-dev.25](crates/hcterm/CHANGELOG.md#0.4.0-dev.25)

## [holochain\_cli-0.4.0-dev.25](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.25)

## [holochain-0.4.0-dev.25](crates/holochain/CHANGELOG.md#0.4.0-dev.25)

## [holochain\_cli\_bundle-0.4.0-dev.24](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.24)

- Add feature flags `wasmer_sys` and `wasmer_wamr` to toggle between using the current wasm compiler and the new, experimental wasm interpreter. Bundling pre-compiled and pre-serialized DNAs is not supported in the `wasmer_wamr` feature.

## [holochain\_cli\_run\_local\_services-0.4.0-dev.16](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.16)

## [holochain\_cli\_sandbox-0.4.0-dev.25](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.25)

## [holochain\_cascade-0.4.0-dev.25](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.25)

## [holochain\_conductor\_api-0.4.0-dev.25](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.25)

## [holochain\_conductor\_services-0.3.0-dev.25](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.25)

## [holochain\_test\_wasm\_common-0.4.0-dev.17](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.17)

## [holochain\_wasm\_test\_utils-0.4.0-dev.24](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.24)

## [holochain\_websocket-0.4.0-dev.24](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.24)

## [holochain\_state-0.4.0-dev.25](crates/holochain_state/CHANGELOG.md#0.4.0-dev.25)

## [holochain\_p2p-0.4.0-dev.25](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.25)

## [hc\_sleuth-0.4.0-dev.24](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.24)

## [holochain\_chc-0.1.0-dev.5](crates/holochain_chc/CHANGELOG.md#0.1.0-dev.5)

## [holochain\_state\_types-0.4.0-dev.14](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_types-0.4.0-dev.24](crates/holochain_types/CHANGELOG.md#0.4.0-dev.24)

## [kitsune\_p2p-0.4.0-dev.21](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.21)

## [hc\_deepkey\_sdk-0.7.0-dev.6](crates/hc_deepkey_sdk/CHANGELOG.md#0.7.0-dev.6)

## [holochain\_keystore-0.4.0-dev.22](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.22)

## [holochain\_sqlite-0.4.0-dev.21](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.21)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.14](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.14)

## [kitsune\_p2p\_fetch-0.4.0-dev.13](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.13)

## [kitsune\_p2p\_proxy-0.4.0-dev.13](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.13)

## [hc\_deepkey\_types-0.8.0-dev.6](crates/hc_deepkey_types/CHANGELOG.md#0.8.0-dev.6)

## [hdk-0.4.0-dev.17](crates/hdk/CHANGELOG.md#0.4.0-dev.17)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.14](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.14)

## [hdi-0.5.0-dev.15](crates/hdi/CHANGELOG.md#0.5.0-dev.15)

## [holochain\_zome\_types-0.4.0-dev.17](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.17)

## [kitsune\_p2p\_types-0.4.0-dev.13](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.13)

## [hdk\_derive-0.4.0-dev.14](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_integrity\_types-0.4.0-dev.14](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.14)

## [holo\_hash-0.4.0-dev.12](crates/holo_hash/CHANGELOG.md#0.4.0-dev.12)

# 20240912.222358

## [hcterm-0.4.0-dev.24](crates/hcterm/CHANGELOG.md#0.4.0-dev.24)

## [holochain\_cli-0.4.0-dev.24](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.24)

## [holochain-0.4.0-dev.24](crates/holochain/CHANGELOG.md#0.4.0-dev.24)

- Add `danger_generate_throwaway_device_seed` to allow creation and use of a random device seed for test situations, where a proper device seed is not needed. \#4238
- Add `allow_throwaway_random_dpki_agent_key` to allow creation of a random (unrecoverable) DPKI agent when a device seed is not specified. \#4238
- Fixes issue \#3679 where websocket connections would be closed if a message was received that failed to deserialize. The new behaviour isn’t perfect because you will get a timeout instead, but the websocket will remain open and you can continue to send further valid message. There is another issue to track partial deserialization \#4251 so we can respond with an error message instead of a timeout. \#4252

## [holochain\_cli\_sandbox-0.4.0-dev.24](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.24)

## [holochain\_cascade-0.4.0-dev.24](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.24)

## [holochain\_conductor\_api-0.4.0-dev.24](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.24)

## [holochain\_conductor\_services-0.3.0-dev.24](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.24)

## [holochain\_state-0.4.0-dev.24](crates/holochain_state/CHANGELOG.md#0.4.0-dev.24)

## [holochain\_p2p-0.4.0-dev.24](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.24)

## [holochain\_chc-0.1.0-dev.4](crates/holochain_chc/CHANGELOG.md#0.1.0-dev.4)

# 20240911.004238

- Added an optional `chc_url` cli argument to `holochain_cli_sandbox`
- Made `chc` feature default for `hc-sandbox`

## [hcterm-0.4.0-dev.23](crates/hcterm/CHANGELOG.md#0.4.0-dev.23)

## [holochain\_cli-0.4.0-dev.23](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.23)

## [holochain-0.4.0-dev.23](crates/holochain/CHANGELOG.md#0.4.0-dev.23)

- Fixes issue \#3679 where websocket connections would be closed if a message was received that failed to deserialize. The new behaviour isn’t perfect because you will get a timeout instead, but the websocket will remain open and you can continue to send further valid message. There is another issue to track partial deserialization \#4251 so we can respond with an error message instead of a timeout. \#4252

## [holochain\_cli\_bundle-0.4.0-dev.23](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.23)

## [holochain\_cli\_sandbox-0.4.0-dev.23](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.23)

## [holochain\_cascade-0.4.0-dev.23](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.23)

## [holochain\_conductor\_api-0.4.0-dev.23](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.23)

## [holochain\_conductor\_services-0.3.0-dev.23](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.23)

## [holochain\_wasm\_test\_utils-0.4.0-dev.23](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.23)

## [holochain\_websocket-0.4.0-dev.23](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.23)

## [holochain\_state-0.4.0-dev.23](crates/holochain_state/CHANGELOG.md#0.4.0-dev.23)

## [holochain\_p2p-0.4.0-dev.23](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.23)

## [hc\_sleuth-0.4.0-dev.23](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.23)

## [holochain\_chc-0.1.0-dev.3](crates/holochain_chc/CHANGELOG.md#0.1.0-dev.3)

## [holochain\_types-0.4.0-dev.23](crates/holochain_types/CHANGELOG.md#0.4.0-dev.23)

## [holochain\_keystore-0.4.0-dev.21](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.21)

# 20240904.004824

## [hcterm-0.4.0-dev.22](crates/hcterm/CHANGELOG.md#0.4.0-dev.22)

## [holochain\_cli-0.4.0-dev.22](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.22)

## [holochain-0.4.0-dev.22](crates/holochain/CHANGELOG.md#0.4.0-dev.22)

- `device_seed_lair_tag` is now part of `ConductorConfig`. This was previously a field as part of the optional DPKI config. Now, a device seed should be specified even if not using DPKI. If the device seed is specified, when installing an app without providing an agent key, a new agent key will be generated by deriving a key from the device seed using the total number of apps ever installed as part of the derivation path. If the device seed is not specified, it will not be possible to install an app without specifying an agent key (app installation will error out).
- `allow_throwaway_random_agent_key` can be set in the `InstallAppPayload` to override the aforementioned behavior, allowing an agent key to not be specified even if a device seed is not specified in the conductor. This is a safety mechanism, and should only be used in test situations where the generated agent key is a throwaway and will never need to be recovered.
- Holochain now actually makes use of the device seed, which was previously ignored
- Holochain now makes sure to properly register in DPKI any pregenerated agent key which is provided in app installation, when DPKI is enabled.
- **BREAKING:** Modifies `Action::CloseChain` and `Action::OpenChain` to be able to represent both DNA migrations and Agent migrations:
  - CloseChain can be used on its own, with no forward reference, to make a chain read-only.
  - CloseChain can include a forward reference to either a new AgentPubKey or a new DNA hash, which represent a migration to a new chain. The new chain is expected to begin with a corresponding OpenChain which has a backward reference to the CloseChain action. (This will become a validation rule in future work.)
- Internal rework of `get_agent_activity`. This is not a breaking change for the HDK function of the same name, but it is a breaking change to the previous version of Holochain because the network response for agent activity has been changed. A future change will be made to the HDK function to expose the new functionality. \#4221

## [holochain\_cli\_bundle-0.4.0-dev.22](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.22)

## [holochain\_cli\_sandbox-0.4.0-dev.22](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.22)

## [holochain\_cascade-0.4.0-dev.22](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.22)

## [holochain\_conductor\_api-0.4.0-dev.22](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.22)

## [holochain\_conductor\_services-0.3.0-dev.22](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.22)

## [holochain\_test\_wasm\_common-0.4.0-dev.16](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.16)

## [holochain\_wasm\_test\_utils-0.4.0-dev.22](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.22)

## [holochain\_websocket-0.4.0-dev.22](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.22)

## [holochain\_state-0.4.0-dev.22](crates/holochain_state/CHANGELOG.md#0.4.0-dev.22)

## [holochain\_p2p-0.4.0-dev.22](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.22)

## [hc\_sleuth-0.4.0-dev.22](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.22)

## [holochain\_chc-0.1.0-dev.2](crates/holochain_chc/CHANGELOG.md#0.1.0-dev.2)

## [holochain\_state\_types-0.4.0-dev.13](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_types-0.4.0-dev.22](crates/holochain_types/CHANGELOG.md#0.4.0-dev.22)

## [kitsune\_p2p-0.4.0-dev.20](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.20)

## [hc\_deepkey\_sdk-0.7.0-dev.5](crates/hc_deepkey_sdk/CHANGELOG.md#0.7.0-dev.5)

## [holochain\_keystore-0.4.0-dev.20](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.20)

## [holochain\_sqlite-0.4.0-dev.20](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.20)

## [hc\_deepkey\_types-0.8.0-dev.5](crates/hc_deepkey_types/CHANGELOG.md#0.8.0-dev.5)

## [hdk-0.4.0-dev.16](crates/hdk/CHANGELOG.md#0.4.0-dev.16)

## [hdi-0.5.0-dev.14](crates/hdi/CHANGELOG.md#0.5.0-dev.14)

## [holochain\_zome\_types-0.4.0-dev.16](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.16)

## [hdk\_derive-0.4.0-dev.13](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_nonce-0.4.0-dev.7](crates/holochain_nonce/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_integrity\_types-0.4.0-dev.13](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.13)

# 20240828.004055

## [hcterm-0.4.0-dev.21](crates/hcterm/CHANGELOG.md#0.4.0-dev.21)

## [holochain\_cli-0.4.0-dev.21](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.21)

## [holochain-0.4.0-dev.21](crates/holochain/CHANGELOG.md#0.4.0-dev.21)

- HDK: Add call to get an agent key lineage. A key lineage includes all keys of an agent that have been generated by creating and updating the key.

## [holochain\_cli\_bundle-0.4.0-dev.21](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.21)

## [holochain\_cli\_sandbox-0.4.0-dev.21](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.21)

- Add `no-dpki` subcommand flag to the sandbox `generate` and `create` calls.

## [holochain\_cascade-0.4.0-dev.21](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.21)

## [holochain\_conductor\_api-0.4.0-dev.21](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.21)

## [holochain\_conductor\_services-0.3.0-dev.21](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.21)

## [holochain\_test\_wasm\_common-0.4.0-dev.15](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_wasm\_test\_utils-0.4.0-dev.21](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.21)

## [holochain\_websocket-0.4.0-dev.21](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.21)

## [holochain\_state-0.4.0-dev.21](crates/holochain_state/CHANGELOG.md#0.4.0-dev.21)

## [holochain\_p2p-0.4.0-dev.21](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.21)

## [hc\_sleuth-0.4.0-dev.21](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.21)

## [holochain\_types-0.4.0-dev.21](crates/holochain_types/CHANGELOG.md#0.4.0-dev.21)

## [hc\_deepkey\_sdk-0.7.0-dev.4](crates/hc_deepkey_sdk/CHANGELOG.md#0.7.0-dev.4)

## [holochain\_keystore-0.4.0-dev.19](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.19)

## [holochain\_sqlite-0.4.0-dev.19](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.19)

## [hc\_deepkey\_types-0.8.0-dev.4](crates/hc_deepkey_types/CHANGELOG.md#0.8.0-dev.4)

## [hdk-0.4.0-dev.15](crates/hdk/CHANGELOG.md#0.4.0-dev.15)

## [hdi-0.5.0-dev.13](crates/hdi/CHANGELOG.md#0.5.0-dev.13)

## [holochain\_zome\_types-0.4.0-dev.15](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.15)

# 20240823.100115

## [hc\_service\_check-0.1.0-dev.16](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.16)

## [hcterm-0.4.0-dev.20](crates/hcterm/CHANGELOG.md#0.4.0-dev.20)

## [holochain\_cli-0.4.0-dev.20](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.20)

## [holochain-0.4.0-dev.20](crates/holochain/CHANGELOG.md#0.4.0-dev.20)

- **BREAKING\!** Enables dynamic database encryption. (as opposed to the hard-coded key that was previously being used.) NOTE - this is incompatible with all previous holochain databases, they will not open, and must be deleted. NOTE - this is incompatible with all previous lair databases, they will not open and must be deleted. [\#4198](https://github.com/holochain/holochain/pull/4198)

## [holochain\_cli\_bundle-0.4.0-dev.20](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.20)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.15](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_cli\_sandbox-0.4.0-dev.20](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.20)

## [holochain\_cascade-0.4.0-dev.20](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.20)

## [holochain\_conductor\_api-0.4.0-dev.20](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.20)

## [holochain\_conductor\_services-0.3.0-dev.20](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.20)

## [holochain\_test\_wasm\_common-0.4.0-dev.14](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_wasm\_test\_utils-0.4.0-dev.20](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.20)

## [holochain\_websocket-0.4.0-dev.20](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.20)

## [holochain\_state-0.4.0-dev.20](crates/holochain_state/CHANGELOG.md#0.4.0-dev.20)

## [holochain\_p2p-0.4.0-dev.20](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.20)

## [hc\_sleuth-0.4.0-dev.20](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.20)

## [aitia-0.3.0-dev.5](crates/aitia/CHANGELOG.md#0.3.0-dev.5)

## [holochain\_state\_types-0.4.0-dev.12](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_types-0.4.0-dev.20](crates/holochain_types/CHANGELOG.md#0.4.0-dev.20)

## [kitsune\_p2p-0.4.0-dev.19](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.19)

## [hc\_deepkey\_sdk-0.7.0-dev.3](crates/hc_deepkey_sdk/CHANGELOG.md#0.7.0-dev.3)

## [holochain\_keystore-0.4.0-dev.18](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_sqlite-0.4.0-dev.18](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.18)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.13](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.13)

## [kitsune\_p2p\_fetch-0.4.0-dev.12](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.12)

## [kitsune\_p2p\_proxy-0.4.0-dev.12](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.12)

## [mr\_bundle-0.4.0-dev.7](crates/mr_bundle/CHANGELOG.md#0.4.0-dev.7)

## [hc\_deepkey\_types-0.8.0-dev.3](crates/hc_deepkey_types/CHANGELOG.md#0.8.0-dev.3)

## [hdk-0.4.0-dev.14](crates/hdk/CHANGELOG.md#0.4.0-dev.14)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.13](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.13)

## [hdi-0.5.0-dev.12](crates/hdi/CHANGELOG.md#0.5.0-dev.12)

## [holochain\_zome\_types-0.4.0-dev.14](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.14)

## [kitsune\_p2p\_types-0.4.0-dev.12](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.12)

## [hdk\_derive-0.4.0-dev.12](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_nonce-0.4.0-dev.6](crates/holochain_nonce/CHANGELOG.md#0.4.0-dev.6)

## [kitsune\_p2p\_block-0.4.0-dev.11](crates/kitsune_p2p_block/CHANGELOG.md#0.4.0-dev.11)

## [kitsune\_p2p\_dht-0.4.0-dev.9](crates/kitsune_p2p_dht/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_integrity\_types-0.4.0-dev.12](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.12)

## [kitsune\_p2p\_bin\_data-0.4.0-dev.11](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.4.0-dev.11)

## [holo\_hash-0.4.0-dev.11](crates/holo_hash/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_util-0.4.0-dev.4](crates/holochain_util/CHANGELOG.md#0.4.0-dev.4)

## [kitsune\_p2p\_dht\_arc-0.4.0-dev.9](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_trace-0.4.0-dev.5](crates/holochain_trace/CHANGELOG.md#0.4.0-dev.5)

## [kitsune\_p2p\_timestamp-0.4.0-dev.4](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.4.0-dev.4)

# 20240819.140303

## [hc\_service\_check-0.1.0-dev.15](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.15)

## [hcterm-0.4.0-dev.19](crates/hcterm/CHANGELOG.md#0.4.0-dev.19)

## [holochain\_cli-0.4.0-dev.19](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.19)

## [holochain-0.4.0-dev.19](crates/holochain/CHANGELOG.md#0.4.0-dev.19)

- Adds DPKI support. This is not fully hooked up, so the main implication for this particular implementation is that you must be using the same DPKI implementation as all other nodes on the network that you wish to talk to. If the DPKI version mismatches, you cannot establish connections, and will see so as an error in the logs. This work is in preparation for future work which will make it possible to restore your keys if you lose your device, and to revoke and replace your keys if your device is stolen or compromised.
- Add feature to revoke agent keys. A new call `AdminRequest::RevokeAgentKey` is exposed on the Admin API. Revoking a key for an app will render the key invalid from that moment on and make the source chain of all cells of the app read-only. The key is revoked in the Deepkey service if installed and deleted on all cells’ source chains. No more actions can be written to any of these source chains. Further it will fail to clone a cell of the app.
- App validation workflow: Remove tracking of missing dependencies. Tracking them introduces higher complexity and the possibility of ops under validation to be stuck. The delay before re-triggering app validation is increased to 100-3000 ms, giving the background task that fetches missing dependencies a chance to complete.

## [holochain\_cli\_bundle-0.4.0-dev.19](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.19)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.14](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_cli\_sandbox-0.4.0-dev.19](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.19)

## [holochain\_cascade-0.4.0-dev.19](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.19)

## [holochain\_conductor\_api-0.4.0-dev.19](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.19)

- BREAKING: In the `InstallApp` request, the `agent_key` is now optional. When not specified, an agent key will be provided. This is especially applicable when using DPKI, which requires that all keys are generated rather than externally provided.

## [holochain\_conductor\_services-0.3.0-dev.19](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.19)

## [holochain\_test\_wasm\_common-0.4.0-dev.13](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_wasm\_test\_utils-0.4.0-dev.19](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.19)

## [holochain\_websocket-0.4.0-dev.19](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.19)

## [hdk-0.4.0-dev.13](crates/hdk/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_state-0.4.0-dev.19](crates/holochain_state/CHANGELOG.md#0.4.0-dev.19)

## [hdi-0.5.0-dev.11](crates/hdi/CHANGELOG.md#0.5.0-dev.11)

## [holochain\_p2p-0.4.0-dev.19](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.19)

## [hc\_sleuth-0.4.0-dev.19](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.19)

## [hdk\_derive-0.4.0-dev.11](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.11)

## [aitia-0.3.0-dev.4](crates/aitia/CHANGELOG.md#0.3.0-dev.4)

## [holochain\_state\_types-0.4.0-dev.11](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_types-0.4.0-dev.19](crates/holochain_types/CHANGELOG.md#0.4.0-dev.19)

- `AppRoleAssignment::base_cell_id` has become `AppRoleAssignment::base_dna_hash`, because the agent key will always be the same for every cell in the app, so it’s redundant to include a CellId which contains the same agent key as the app.

## [kitsune\_p2p-0.4.0-dev.18](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_keystore-0.4.0-dev.17](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.17)

## [holochain\_sqlite-0.4.0-dev.17](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.17)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.12](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.12)

## [kitsune\_p2p\_fetch-0.4.0-dev.11](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.11)

## [kitsune\_p2p\_proxy-0.4.0-dev.11](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.11)

## [mr\_bundle-0.4.0-dev.6](crates/mr_bundle/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_zome\_types-0.4.0-dev.13](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.13)

- **BREAKING**: `CloneCellId::CellId` has become `CloneCellId::DnaHash`. Now that it’s required that all cells in an app be installed under the same agent key, and because we don’t yet support sharing cells across apps, the DnaHash is sufficient to identify a clone cell within an app. If we allow cell sharing, this may change.

## [kitsune\_p2p\_bootstrap-0.3.0-dev.12](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.12)

## [holochain\_integrity\_types-0.4.0-dev.11](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_nonce-0.4.0-dev.5](crates/holochain_nonce/CHANGELOG.md#0.4.0-dev.5)

## [kitsune\_p2p\_block-0.4.0-dev.10](crates/kitsune_p2p_block/CHANGELOG.md#0.4.0-dev.10)

## [kitsune\_p2p\_types-0.4.0-dev.11](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.11)

## [holo\_hash-0.4.0-dev.10](crates/holo_hash/CHANGELOG.md#0.4.0-dev.10)

## [kitsune\_p2p\_bin\_data-0.4.0-dev.10](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.4.0-dev.10)

## [kitsune\_p2p\_dht-0.4.0-dev.8](crates/kitsune_p2p_dht/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_util-0.4.0-dev.3](crates/holochain_util/CHANGELOG.md#0.4.0-dev.3)

## [kitsune\_p2p\_dht\_arc-0.4.0-dev.8](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_trace-0.4.0-dev.4](crates/holochain_trace/CHANGELOG.md#0.4.0-dev.4)

## [kitsune\_p2p\_timestamp-0.4.0-dev.3](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.4.0-dev.3)

# 20240815.102626

## [hc\_service\_check-0.1.0-dev.14](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.14)

## [hcterm-0.4.0-dev.18](crates/hcterm/CHANGELOG.md#0.4.0-dev.18)

- Adds a new `hcterm` landing screen to show what args have been provided and how to use the app.
- Fixes the network info screen of `hcterm` to not fetch network info on every render. Instead, it uses a 10s automatic refresh to fetch the network info.

## [holochain\_cli-0.4.0-dev.18](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.18)

## [holochain-0.4.0-dev.18](crates/holochain/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_cli\_bundle-0.4.0-dev.18](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.13](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_cli\_sandbox-0.4.0-dev.18](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_cascade-0.4.0-dev.18](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_conductor\_api-0.4.0-dev.18](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_conductor\_services-0.3.0-dev.18](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.18)

## [holochain\_wasm\_test\_utils-0.4.0-dev.18](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_websocket-0.4.0-dev.18](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_state-0.4.0-dev.18](crates/holochain_state/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_p2p-0.4.0-dev.18](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.18)

## [hc\_sleuth-0.4.0-dev.18](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.18)

## [holochain\_types-0.4.0-dev.18](crates/holochain_types/CHANGELOG.md#0.4.0-dev.18)

## [kitsune\_p2p-0.4.0-dev.17](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.17)

- minor sbd rate limiting fix - tx5 webrtc buffer size fix - tx5 webrtc connection close fix - better tx5 connection tracing [\#4184](https://github.com/holochain/holochain/pull/4184)

## [holochain\_sqlite-0.4.0-dev.16](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.16)

# 20240814.004012

## [hcterm-0.4.0-dev.17](crates/hcterm/CHANGELOG.md#0.4.0-dev.17)

## [holochain\_cli-0.4.0-dev.17](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.17)

## [holochain-0.4.0-dev.17](crates/holochain/CHANGELOG.md#0.4.0-dev.17)

## [holochain\_cli\_bundle-0.4.0-dev.17](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.17)

## [holochain\_cli\_sandbox-0.4.0-dev.17](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.17)

## [holochain\_cascade-0.4.0-dev.17](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.17)

## [holochain\_conductor\_api-0.4.0-dev.17](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.17)

## [holochain\_conductor\_services-0.3.0-dev.17](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.17)

## [holochain\_wasm\_test\_utils-0.4.0-dev.17](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.17)

## [holochain\_websocket-0.4.0-dev.17](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.17)

## [holochain\_state-0.4.0-dev.17](crates/holochain_state/CHANGELOG.md#0.4.0-dev.17)

## [holochain\_p2p-0.4.0-dev.17](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.17)

## [hc\_sleuth-0.4.0-dev.17](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.17)

## [holochain\_types-0.4.0-dev.17](crates/holochain_types/CHANGELOG.md#0.4.0-dev.17)

## [kitsune\_p2p-0.4.0-dev.16](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.16)

## [holochain\_keystore-0.4.0-dev.16](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.16)

# 20240807.004831

## [hcterm-0.4.0-dev.16](crates/hcterm/CHANGELOG.md#0.4.0-dev.16)

## [holochain\_cli-0.4.0-dev.16](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.16)

## [holochain-0.4.0-dev.16](crates/holochain/CHANGELOG.md#0.4.0-dev.16)

- App manifest field `membrane_proofs_deferred` renamed to `allow_deferred_memproofs`, and the semantics are changed accordingly: if this field is set and memproofs are not provided at installation time (i.e. None is used), then the app will go into the deferred memproof state. Otherwise, if the field is set and memproofs are provided, installation will proceed as if the field were not set.
- Adds the [`UseExisting`](https://github.com/holochain/holochain/blob/293d6e775b3f02285b831626c9911802207a8d85/crates/holochain_types/src/app/app_manifest/app_manifest_v1.rs#L155-L165) cell provisioning strategy, an alternative to `Create`, allowing an app to depend on a cell from another installed app. Read the rustdocs for more info on this new type of provisioning.
- New protections are put in place for apps which are depended upon by other apps via `UseExisting`. Any “protected” inter-app dependency will prevent a dependency app from being uninstalled until the dependent app is also uninstalled, or if the `force` parameter is set to true in the `UninstallApp` call.
- CountersigningSuccess signal that is emitted when a countersigning session is successfully completed now includes the
- *BREAKING* Introduced a new workflow error, `IncompleteCommit`. When inline validation fails with missing dependencies. I.e. Validation for actions that are being committed to the source chain during a zome call discovers missing dependencies. The generic `InvalidCommit` is replaced by this new error. That allows the caller to distinguish between errors that are fatal and errors that can be retried. For now, the only retryable error is caused by missing dependencies. \#4129
- Based on the change above, about adding `IncompleteCommit`, a countersigning session will no longer terminate on missing dependencies. You may retry committing the countersigned entry if you get this error. \#4129
- *BREAKING* CountersigningSuccess signal that is emitted when a countersigning session is successfully completed now includes the `app_entry_hash` from the `PreflightRequest` rather than the `EntryHash` that is created when you commit the countersigned entry. This value is easier for clients to get at and use to check that the countersigning session they joined has succeeded. \#4124

## [holochain\_cli\_bundle-0.4.0-dev.16](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.16)

## [holochain\_cli\_sandbox-0.4.0-dev.16](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.16)

## [holochain\_cascade-0.4.0-dev.16](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.16)

## [holochain\_conductor\_api-0.4.0-dev.16](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.16)

## [holochain\_conductor\_services-0.3.0-dev.16](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.16)

## [holochain\_test\_wasm\_common-0.4.0-dev.12](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_wasm\_test\_utils-0.4.0-dev.16](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.16)

## [holochain\_websocket-0.4.0-dev.16](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.16)

## [hdk-0.4.0-dev.12](crates/hdk/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_state-0.4.0-dev.16](crates/holochain_state/CHANGELOG.md#0.4.0-dev.16)

## [holochain\_p2p-0.4.0-dev.16](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.16)

## [hc\_sleuth-0.4.0-dev.16](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.16)

## [holochain\_types-0.4.0-dev.16](crates/holochain_types/CHANGELOG.md#0.4.0-dev.16)

## [kitsune\_p2p-0.4.0-dev.15](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_keystore-0.4.0-dev.15](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_sqlite-0.4.0-dev.15](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_zome\_types-0.4.0-dev.12](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.12)

# 20240731.003232

## [hc\_service\_check-0.1.0-dev.13](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.13)

## [hcterm-0.4.0-dev.15](crates/hcterm/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_cli-0.4.0-dev.15](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.15)

## [holochain-0.4.0-dev.15](crates/holochain/CHANGELOG.md#0.4.0-dev.15)

- *BREAKING* Introduced a new workflow error, `IncompleteCommit`. When inline validation fails with missing dependencies. I.e. Validation for actions that are being committed to the source chain during a zome call discovers missing dependencies. The generic `InvalidCommit` is replaced by this new error. That allows the caller to distinguish between errors that are fatal and errors that can be retried. For now, the only retryable error is caused by missing dependencies. \#4129
- Based on the change above, about adding `IncompleteCommit`, a countersigning session will no longer terminate on missing dependencies. You may retry committing the countersigned entry if you get this error. \#4129
- *BREAKING* CountersigningSuccess signal that is emitted when a countersigning session is successfully completed now includes the `app_entry_hash` from the `PreflightRequest` rather than the `EntryHash` that is created when you commit the countersigned entry. This value is easier for clients to get at and use to check that the countersigning session they joined has succeeded. \#4124

## [holochain\_cli\_bundle-0.4.0-dev.15](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_cli\_sandbox-0.4.0-dev.15](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_cascade-0.4.0-dev.15](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_conductor\_api-0.4.0-dev.15](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_conductor\_services-0.3.0-dev.15](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.15)

## [holochain\_wasm\_test\_utils-0.4.0-dev.15](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_websocket-0.4.0-dev.15](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_state-0.4.0-dev.15](crates/holochain_state/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_p2p-0.4.0-dev.15](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.15)

## [hc\_sleuth-0.4.0-dev.15](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.15)

## [holochain\_types-0.4.0-dev.15](crates/holochain_types/CHANGELOG.md#0.4.0-dev.15)

## [kitsune\_p2p-0.4.0-dev.14](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.14)

# 20240724.004744

## [hc\_service\_check-0.1.0-dev.12](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.12)

## [hcterm-0.4.0-dev.14](crates/hcterm/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_cli-0.4.0-dev.14](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.14)

## [holochain-0.4.0-dev.14](crates/holochain/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_cli\_bundle-0.4.0-dev.14](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_cli\_sandbox-0.4.0-dev.14](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_cascade-0.4.0-dev.14](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_conductor\_api-0.4.0-dev.14](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_conductor\_services-0.3.0-dev.14](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.14)

## [holochain\_wasm\_test\_utils-0.4.0-dev.14](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_websocket-0.4.0-dev.14](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_state-0.4.0-dev.14](crates/holochain_state/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_p2p-0.4.0-dev.14](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.14)

## [hc\_sleuth-0.4.0-dev.14](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_types-0.4.0-dev.14](crates/holochain_types/CHANGELOG.md#0.4.0-dev.14)

## [kitsune\_p2p-0.4.0-dev.13](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_keystore-0.4.0-dev.14](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.14)

## [holochain\_sqlite-0.4.0-dev.14](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.14)

# 20240717.004654

## [hc\_service\_check-0.1.0-dev.11](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.11)

## [hcterm-0.4.0-dev.13](crates/hcterm/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_cli-0.4.0-dev.13](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.13)

## [holochain-0.4.0-dev.13](crates/holochain/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_cli\_bundle-0.4.0-dev.13](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.12](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_cli\_sandbox-0.4.0-dev.13](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_cascade-0.4.0-dev.13](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_conductor\_api-0.4.0-dev.13](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_conductor\_services-0.3.0-dev.13](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.13)

## [holochain\_test\_wasm\_common-0.4.0-dev.11](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_wasm\_test\_utils-0.4.0-dev.13](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_websocket-0.4.0-dev.13](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.13)

## [hdk-0.4.0-dev.11](crates/hdk/CHANGELOG.md#0.4.0-dev.11)

- Added a new HDK function `get_validation_receipts` which can be used to look up validation receipts for an action that you have authored.

## [holochain\_state-0.4.0-dev.13](crates/holochain_state/CHANGELOG.md#0.4.0-dev.13)

## [hdi-0.5.0-dev.10](crates/hdi/CHANGELOG.md#0.5.0-dev.10)

## [holochain\_p2p-0.4.0-dev.13](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.13)

## [hc\_sleuth-0.4.0-dev.13](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.13)

## [hdk\_derive-0.4.0-dev.10](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_state\_types-0.4.0-dev.10](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_types-0.4.0-dev.13](crates/holochain_types/CHANGELOG.md#0.4.0-dev.13)

## [kitsune\_p2p-0.4.0-dev.12](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_keystore-0.4.0-dev.13](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.13)

## [holochain\_sqlite-0.4.0-dev.13](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.13)

- **Breaking**: Shorten paths to database files by removing the name prefix where that prefix matches the directory name. The file extensions have also been removed. For example, an authored database would have been stored at `<root-dir>/authored/authored-<dna-hash>-<agent-key>.sqlite` and will now be stored at `<root-dir>/authored/<dna-hash>-<agent-key>`. This also affects the DHT, cache, agent store and metrics databases. You can work around this being a breaking change by renaming your database files to match the new expected names.

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.11](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.11)

## [kitsune\_p2p\_fetch-0.4.0-dev.10](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.10)

## [kitsune\_p2p\_proxy-0.4.0-dev.10](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_zome\_types-0.4.0-dev.11](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.11)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.11](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.11)

## [holochain\_integrity\_types-0.4.0-dev.10](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.10)

## [kitsune\_p2p\_block-0.4.0-dev.9](crates/kitsune_p2p_block/CHANGELOG.md#0.4.0-dev.9)

## [kitsune\_p2p\_types-0.4.0-dev.10](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.10)

## [holo\_hash-0.4.0-dev.9](crates/holo_hash/CHANGELOG.md#0.4.0-dev.9)

## [kitsune\_p2p\_bin\_data-0.4.0-dev.9](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.4.0-dev.9)

## [fixt-0.4.0-dev.3](crates/fixt/CHANGELOG.md#0.4.0-dev.3)

# 20240710.004628

## [hc\_service\_check-0.1.0-dev.10](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.10)

## [hcterm-0.4.0-dev.12](crates/hcterm/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_cli-0.4.0-dev.12](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.12)

## [holochain-0.4.0-dev.12](crates/holochain/CHANGELOG.md#0.4.0-dev.12)

- When uninstalling an app or removing a clone cell, only some of the data used by that cell was deleted. Now all data is deleted, freeing up disk space.
- Adds a new `DisabledAppReason::NotStartedAfterProvidingMemproofs` variant which effectively allows a new app status, corresponding to the specific state where a UI has just called `AppRequest::ProvideMemproofs`, but the app has not yet been Enabled for the first time.
- Adds a new app interface method `AppRequest::EnableAfterMemproofsProvided`, which allows enabling an app only if the app is in the `AppStatus::Disabled(DisabledAppReason::NotStartedAfterProvidingMemproofs)` state. Attempting to enable the app from other states (other than Running) will fail.
- Adds a `lineage` field to the DNA manifest, which declares forward compatibility for any hash in that list with this DNA
- Adds a `AdminRequest::GetCompatibleCells` method which returns CellId for all installed cells which use a DNA that is forward-compatible with a given DNA hash. This can be used to find a compatible cell for use with the `UseExisting` cell provisioning method (still to be implemented)

## [holochain\_cli\_bundle-0.4.0-dev.12](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.11](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_cli\_sandbox-0.4.0-dev.12](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_cascade-0.4.0-dev.12](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_conductor\_api-0.4.0-dev.12](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_conductor\_services-0.3.0-dev.12](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.12)

## [holochain\_metrics-0.4.0-dev.4](crates/holochain_metrics/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_test\_wasm\_common-0.4.0-dev.10](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_wasm\_test\_utils-0.4.0-dev.12](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_websocket-0.4.0-dev.12](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.12)

## [hdk-0.4.0-dev.10](crates/hdk/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_state-0.4.0-dev.12](crates/holochain_state/CHANGELOG.md#0.4.0-dev.12)

## [hdi-0.5.0-dev.9](crates/hdi/CHANGELOG.md#0.5.0-dev.9)

## [holochain\_p2p-0.4.0-dev.12](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.12)

## [hc\_sleuth-0.4.0-dev.12](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.12)

## [hdk\_derive-0.4.0-dev.9](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_state\_types-0.4.0-dev.9](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_types-0.4.0-dev.12](crates/holochain_types/CHANGELOG.md#0.4.0-dev.12)

## [kitsune\_p2p-0.4.0-dev.11](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_keystore-0.4.0-dev.12](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.12)

## [holochain\_sqlite-0.4.0-dev.12](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.12)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.10](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.10)

## [kitsune\_p2p\_fetch-0.4.0-dev.9](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.9)

## [kitsune\_p2p\_proxy-0.4.0-dev.9](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.9)

## [mr\_bundle-0.4.0-dev.5](crates/mr_bundle/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_zome\_types-0.4.0-dev.10](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.10)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.10](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.10)

## [holochain\_integrity\_types-0.4.0-dev.9](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.9)

## [kitsune\_p2p\_block-0.4.0-dev.8](crates/kitsune_p2p_block/CHANGELOG.md#0.4.0-dev.8)

## [kitsune\_p2p\_types-0.4.0-dev.9](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.9)

## [holo\_hash-0.4.0-dev.8](crates/holo_hash/CHANGELOG.md#0.4.0-dev.8)

## [kitsune\_p2p\_bin\_data-0.4.0-dev.8](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_util-0.4.0-dev.2](crates/holochain_util/CHANGELOG.md#0.4.0-dev.2)

# 20240703.004549

## [hcterm-0.4.0-dev.11](crates/hcterm/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_cli-0.4.0-dev.11](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.11)

## [holochain-0.4.0-dev.11](crates/holochain/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_cli\_bundle-0.4.0-dev.11](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_cli\_sandbox-0.4.0-dev.11](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_cascade-0.4.0-dev.11](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_conductor\_api-0.4.0-dev.11](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_conductor\_services-0.3.0-dev.11](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.11)

## [holochain\_wasm\_test\_utils-0.4.0-dev.11](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_websocket-0.4.0-dev.11](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_state-0.4.0-dev.11](crates/holochain_state/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_p2p-0.4.0-dev.11](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.11)

## [hc\_sleuth-0.4.0-dev.11](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_types-0.4.0-dev.11](crates/holochain_types/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_keystore-0.4.0-dev.11](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.11)

## [holochain\_sqlite-0.4.0-dev.11](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.11)

# 20240626.004529

## [hc\_service\_check-0.1.0-dev.9](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.9)

## [hcterm-0.4.0-dev.10](crates/hcterm/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_cli-0.4.0-dev.10](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.10)

## [holochain-0.4.0-dev.10](crates/holochain/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_cli\_bundle-0.4.0-dev.10](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.10](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_cli\_sandbox-0.4.0-dev.10](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_cascade-0.4.0-dev.10](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_conductor\_api-0.4.0-dev.10](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_conductor\_services-0.3.0-dev.10](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.10)

## [holochain\_test\_wasm\_common-0.4.0-dev.9](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_wasm\_test\_utils-0.4.0-dev.10](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_websocket-0.4.0-dev.10](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.10)

## [hdk-0.4.0-dev.9](crates/hdk/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_state-0.4.0-dev.10](crates/holochain_state/CHANGELOG.md#0.4.0-dev.10)

## [hdi-0.5.0-dev.8](crates/hdi/CHANGELOG.md#0.5.0-dev.8)

## [holochain\_p2p-0.4.0-dev.10](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.10)

## [hc\_sleuth-0.4.0-dev.10](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.10)

## [hdk\_derive-0.4.0-dev.8](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_state\_types-0.4.0-dev.8](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_types-0.4.0-dev.10](crates/holochain_types/CHANGELOG.md#0.4.0-dev.10)

## [kitsune\_p2p-0.4.0-dev.10](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_keystore-0.4.0-dev.10](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.10)

## [holochain\_sqlite-0.4.0-dev.10](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.10)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.9](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.9)

## [kitsune\_p2p\_fetch-0.4.0-dev.8](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.8)

## [kitsune\_p2p\_proxy-0.4.0-dev.8](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.8)

## [mr\_bundle-0.4.0-dev.4](crates/mr_bundle/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_zome\_types-0.4.0-dev.9](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.9)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.9](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.9)

## [holochain\_integrity\_types-0.4.0-dev.8](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.8)

## [kitsune\_p2p\_block-0.4.0-dev.7](crates/kitsune_p2p_block/CHANGELOG.md#0.4.0-dev.7)

## [kitsune\_p2p\_types-0.4.0-dev.8](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.8)

## [holo\_hash-0.4.0-dev.7](crates/holo_hash/CHANGELOG.md#0.4.0-dev.7)

## [kitsune\_p2p\_bin\_data-0.4.0-dev.7](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.4.0-dev.7)

## [kitsune\_p2p\_dht-0.4.0-dev.7](crates/kitsune_p2p_dht/CHANGELOG.md#0.4.0-dev.7)

## [kitsune\_p2p\_dht\_arc-0.4.0-dev.7](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.4.0-dev.7)

# 20240619.004549

## [hc\_service\_check-0.1.0-dev.8](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.8)

## [hcterm-0.4.0-dev.9](crates/hcterm/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_cli-0.4.0-dev.9](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.9)

## [holochain-0.4.0-dev.9](crates/holochain/CHANGELOG.md#0.4.0-dev.9)

- Warrants: When an authority rejects another agent’s authored data, that authority creates a Warrant which is gossiped to the offending agent’s Agent Activity Authority, who then serves that warrant along with any `get_agent_activity` request.
- The `warrants` field of `AgentActivity` is now populated with warrants for that agent.
- Authorities author ChainFork warrants when detecting two actions by the same author with the same `prev_action`

## [holochain\_cli\_bundle-0.4.0-dev.9](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.9](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_cli\_sandbox-0.4.0-dev.9](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.9)

- Add `dump-network-metrics` and `dump-network-stats` to the sandbox admin calls.

## [holochain\_cascade-0.4.0-dev.9](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_conductor\_api-0.4.0-dev.9](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_conductor\_services-0.3.0-dev.9](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.9)

## [holochain\_metrics-0.4.0-dev.3](crates/holochain_metrics/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_test\_wasm\_common-0.4.0-dev.8](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_wasm\_test\_utils-0.4.0-dev.9](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_websocket-0.4.0-dev.9](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.9)

## [hdk-0.4.0-dev.8](crates/hdk/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_state-0.4.0-dev.9](crates/holochain_state/CHANGELOG.md#0.4.0-dev.9)

## [hdi-0.5.0-dev.7](crates/hdi/CHANGELOG.md#0.5.0-dev.7)

## [holochain\_p2p-0.4.0-dev.9](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.9)

## [hc\_sleuth-0.4.0-dev.9](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.9)

## [hdk\_derive-0.4.0-dev.7](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_state\_types-0.4.0-dev.7](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_types-0.4.0-dev.9](crates/holochain_types/CHANGELOG.md#0.4.0-dev.9)

## [kitsune\_p2p-0.4.0-dev.9](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.9)

- Change the default `DbSyncStrategy` from `Fast` to `Resilient` which should reduce database corruptions. You can override this setting in your conductor config if you wish to go faster and are willing to rebuild your database if it gets corrupted. \#4010

## [holochain\_keystore-0.4.0-dev.9](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_sqlite-0.4.0-dev.9](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.9)

## [holochain\_zome\_types-0.4.0-dev.8](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_integrity\_types-0.4.0-dev.7](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.7)

# 20240612.004512

## [hc\_service\_check-0.1.0-dev.7](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.7)

## [hcterm-0.4.0-dev.8](crates/hcterm/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_cli-0.4.0-dev.8](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.8)

## [holochain-0.4.0-dev.8](crates/holochain/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_cli\_bundle-0.4.0-dev.8](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.8](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_cli\_sandbox-0.4.0-dev.8](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_cascade-0.4.0-dev.8](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_conductor\_api-0.4.0-dev.8](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_conductor\_services-0.3.0-dev.8](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.8)

## [holochain\_test\_wasm\_common-0.4.0-dev.7](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_wasm\_test\_utils-0.4.0-dev.8](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_websocket-0.4.0-dev.8](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.8)

## [hdk-0.4.0-dev.7](crates/hdk/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_state-0.4.0-dev.8](crates/holochain_state/CHANGELOG.md#0.4.0-dev.8)

## [hdi-0.5.0-dev.6](crates/hdi/CHANGELOG.md#0.5.0-dev.6)

## [holochain\_p2p-0.4.0-dev.8](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.8)

## [hc\_sleuth-0.4.0-dev.8](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.8)

## [hdk\_derive-0.4.0-dev.6](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_state\_types-0.4.0-dev.6](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_types-0.4.0-dev.8](crates/holochain_types/CHANGELOG.md#0.4.0-dev.8)

## [kitsune\_p2p-0.4.0-dev.8](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.8)

- **BREAKING** Bumped KITSUNE\_PROTOCOL\_VERSION. This *should* have been bumped with https://github.com/holochain/holochain/pull/3842, but better late than never. [\#3984](https://github.com/holochain/holochain/pull/3984)

## [holochain\_keystore-0.4.0-dev.8](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.8)

## [holochain\_sqlite-0.4.0-dev.8](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.8)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.8](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.8)

## [kitsune\_p2p\_fetch-0.4.0-dev.7](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.7)

## [kitsune\_p2p\_proxy-0.4.0-dev.7](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.7)

## [mr\_bundle-0.4.0-dev.3](crates/mr_bundle/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_zome\_types-0.4.0-dev.7](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.7)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.8](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.8)

## [holochain\_integrity\_types-0.4.0-dev.6](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_nonce-0.4.0-dev.4](crates/holochain_nonce/CHANGELOG.md#0.4.0-dev.4)

## [kitsune\_p2p\_block-0.4.0-dev.6](crates/kitsune_p2p_block/CHANGELOG.md#0.4.0-dev.6)

## [kitsune\_p2p\_types-0.4.0-dev.7](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.7)

## [holo\_hash-0.4.0-dev.6](crates/holo_hash/CHANGELOG.md#0.4.0-dev.6)

## [kitsune\_p2p\_bin\_data-0.4.0-dev.6](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.4.0-dev.6)

## [kitsune\_p2p\_dht-0.4.0-dev.6](crates/kitsune_p2p_dht/CHANGELOG.md#0.4.0-dev.6)

## [fixt-0.4.0-dev.2](crates/fixt/CHANGELOG.md#0.4.0-dev.2)

## [kitsune\_p2p\_dht\_arc-0.4.0-dev.6](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.4.0-dev.6)

## [kitsune\_p2p\_timestamp-0.4.0-dev.2](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.4.0-dev.2)

# 20240605.200925

## [hc\_service\_check-0.1.0-dev.6](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.6)

## [hcterm-0.4.0-dev.7](crates/hcterm/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_cli-0.4.0-dev.7](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.7)

## [holochain-0.4.0-dev.7](crates/holochain/CHANGELOG.md#0.4.0-dev.7)

- App manifest now includes a new `membrane_proofs_deferred: bool` field, which allows the membrane proofs for the app’s cells to be provided at a time after installation, allowing the app’s UI to guide the process of creating membrane proofs.
- Adds new `AppStatus::AwaitingMemproofs` to indicate an app which was installed with `membrane_proofs_deferred`
- Adds new app websocket method `ProvideMemproofs` for use with `membrane_proofs_deferred`

## [holochain\_cli\_bundle-0.4.0-dev.7](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.7](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_cli\_sandbox-0.4.0-dev.7](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_cascade-0.4.0-dev.7](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_conductor\_api-0.4.0-dev.7](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_conductor\_services-0.3.0-dev.7](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.7)

## [holochain\_test\_wasm\_common-0.4.0-dev.6](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_wasm\_test\_utils-0.4.0-dev.7](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_websocket-0.4.0-dev.7](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.7)

## [hdk-0.4.0-dev.6](crates/hdk/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_state-0.4.0-dev.7](crates/holochain_state/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_p2p-0.4.0-dev.7](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.7)

## [hc\_sleuth-0.4.0-dev.7](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_types-0.4.0-dev.7](crates/holochain_types/CHANGELOG.md#0.4.0-dev.7)

## [kitsune\_p2p-0.4.0-dev.7](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_keystore-0.4.0-dev.7](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.7)

## [holochain\_sqlite-0.4.0-dev.7](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.7)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.7](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.7)

## [mr\_bundle-0.4.0-dev.2](crates/mr_bundle/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_zome\_types-0.4.0-dev.6](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.6)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.7](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.7)

## [holochain\_nonce-0.4.0-dev.3](crates/holochain_nonce/CHANGELOG.md#0.4.0-dev.3)

# 20240605.004424

## [hc\_service\_check-0.1.0-dev.5](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.5)

## [hcterm-0.4.0-dev.6](crates/hcterm/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_cli-0.4.0-dev.6](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.6)

## [holochain-0.4.0-dev.6](crates/holochain/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_cli\_bundle-0.4.0-dev.6](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.6](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_cli\_sandbox-0.4.0-dev.6](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_cascade-0.4.0-dev.6](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_conductor\_api-0.4.0-dev.6](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.6)

- *BREAKING* Updates holochain to use the new SBD server architecture for WebRTC signaling. If you were previously running your own tx5-signal-srv server for signaling, you will need to switch to [sbd-server](https://crates.io/crates/sbd-server). If you were using the holo-provided `wss://signal.holo.host`, you must switch to `wss://sbd-0.main.infra.holo.host`. See the module level documentation at [/crates/holochain\_conductor\_api/src/config/conductor.rs](/crates/holochain_conductor_api/src/config/conductor.rs) for a commented example holochain conductor configuration file. [\#3842](https://github.com/holochain/holochain/pull/3842)

## [holochain\_conductor\_services-0.3.0-dev.6](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.6)

## [holochain\_metrics-0.4.0-dev.2](crates/holochain_metrics/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_wasm\_test\_utils-0.4.0-dev.6](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_websocket-0.4.0-dev.6](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_state-0.4.0-dev.6](crates/holochain_state/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_p2p-0.4.0-dev.6](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.6)

## [hc\_sleuth-0.4.0-dev.6](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_types-0.4.0-dev.6](crates/holochain_types/CHANGELOG.md#0.4.0-dev.6)

## [kitsune\_p2p-0.4.0-dev.6](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_keystore-0.4.0-dev.6](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.6)

## [holochain\_sqlite-0.4.0-dev.6](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.6)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.6](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.6)

## [kitsune\_p2p\_fetch-0.4.0-dev.6](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.6)

## [kitsune\_p2p\_proxy-0.4.0-dev.6](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.6)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.6](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.6)

## [kitsune\_p2p\_transport\_quic-0.4.0-dev.6](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.4.0-dev.6)

## [kitsune\_p2p\_types-0.4.0-dev.6](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.6)

# 20240529.004721

## [hc\_service\_check-0.1.0-dev.4](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.4)

## [hcterm-0.4.0-dev.5](crates/hcterm/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_cli-0.4.0-dev.5](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.5)

## [holochain-0.4.0-dev.5](crates/holochain/CHANGELOG.md#0.4.0-dev.5)

- Moved the WASM cache from the data directory to a subdirectory of the data directory named `wasm-cache`. Old content won’t be removed and WASMs will have to be recompiled into the new cache. \#3920
- Remove deprecated functions `consistency_10s` and `consistency_60s`. Use `await_consistency` instead.
- Remove deprecated type `SweetEasyInline`. Use `SweetInlineZomes` instead.
- Remove deprecated methods `SweetInlineZomes::callback` and `SweetInlineZomes::integrity_callback`. Use `SweetInlineZomes::function` and `SweetInlineZomes::integrity_function` instead.

## [holochain\_cli\_bundle-0.4.0-dev.5](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.5](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_cli\_sandbox-0.4.0-dev.5](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_cascade-0.4.0-dev.5](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_conductor\_api-0.4.0-dev.5](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_conductor\_services-0.3.0-dev.5](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.5)

## [holochain\_test\_wasm\_common-0.4.0-dev.5](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_wasm\_test\_utils-0.4.0-dev.5](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_websocket-0.4.0-dev.5](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.5)

## [hdk-0.4.0-dev.5](crates/hdk/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_state-0.4.0-dev.5](crates/holochain_state/CHANGELOG.md#0.4.0-dev.5)

- Remove deprecated method `TestDbs::persist`.

## [hdi-0.5.0-dev.5](crates/hdi/CHANGELOG.md#0.5.0-dev.5)

- Remove deprecated type `OpType`. Use `FlatOp` instead.
- Remove deprecated method `Op::to_type`. Use `Op::flattened` instead.

## [holochain\_p2p-0.4.0-dev.5](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.5)

## [hc\_sleuth-0.4.0-dev.5](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.5)

## [hdk\_derive-0.4.0-dev.5](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.5)

## [aitia-0.3.0-dev.3](crates/aitia/CHANGELOG.md#0.3.0-dev.3)

## [holochain\_state\_types-0.4.0-dev.5](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_types-0.4.0-dev.5](crates/holochain_types/CHANGELOG.md#0.4.0-dev.5)

- Remove deprecated type `DhtOpLight`. Use `DhtOpLite` instead.

## [kitsune\_p2p-0.4.0-dev.5](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_keystore-0.4.0-dev.5](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_sqlite-0.4.0-dev.5](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.5)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.5](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.5)

## [kitsune\_p2p\_fetch-0.4.0-dev.5](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.5)

## [kitsune\_p2p\_proxy-0.4.0-dev.5](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_zome\_types-0.4.0-dev.5](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.5)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.5](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.5)

## [kitsune\_p2p\_transport\_quic-0.4.0-dev.5](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_integrity\_types-0.4.0-dev.5](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.5)

## [kitsune\_p2p\_block-0.4.0-dev.5](crates/kitsune_p2p_block/CHANGELOG.md#0.4.0-dev.5)

## [kitsune\_p2p\_types-0.4.0-dev.5](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.5)

## [holo\_hash-0.4.0-dev.5](crates/holo_hash/CHANGELOG.md#0.4.0-dev.5)

## [kitsune\_p2p\_bin\_data-0.4.0-dev.5](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.4.0-dev.5)

## [kitsune\_p2p\_dht-0.4.0-dev.5](crates/kitsune_p2p_dht/CHANGELOG.md#0.4.0-dev.5)

## [kitsune\_p2p\_dht\_arc-0.4.0-dev.5](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.4.0-dev.5)

## [holochain\_trace-0.4.0-dev.3](crates/holochain_trace/CHANGELOG.md#0.4.0-dev.3)

- Remove deprecated flame graph output `FlameTimedConsole`.

# 20240523.125153

## [hc\_service\_check-0.1.0-dev.3](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.3)

## [hcterm-0.4.0-dev.4](crates/hcterm/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_cli-0.4.0-dev.4](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.4)

## [holochain-0.4.0-dev.4](crates/holochain/CHANGELOG.md#0.4.0-dev.4)

- Rename feature `sweetest` in Holochain crate to `sweettest` to match the crate name.
- App validation workflow: Reduce interval to re-trigger when dependencies are missing from 10 seconds to 100-1000 ms, according to number of missing dependencies.

## [holochain\_cli\_bundle-0.4.0-dev.4](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.4](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_cli\_sandbox-0.4.0-dev.4](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_cascade-0.4.0-dev.4](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_conductor\_api-0.4.0-dev.4](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_conductor\_services-0.3.0-dev.4](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.4)

## [holochain\_test\_wasm\_common-0.4.0-dev.4](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_wasm\_test\_utils-0.4.0-dev.4](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_websocket-0.4.0-dev.4](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.4)

## [hdk-0.4.0-dev.4](crates/hdk/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_state-0.4.0-dev.4](crates/holochain_state/CHANGELOG.md#0.4.0-dev.4)

## [hdi-0.5.0-dev.4](crates/hdi/CHANGELOG.md#0.5.0-dev.4)

## [holochain\_p2p-0.4.0-dev.4](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.4)

## [hc\_sleuth-0.4.0-dev.4](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.4)

## [hdk\_derive-0.4.0-dev.4](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_state\_types-0.4.0-dev.4](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_types-0.4.0-dev.4](crates/holochain_types/CHANGELOG.md#0.4.0-dev.4)

## [kitsune\_p2p-0.4.0-dev.4](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.4)

- Fix an issue with delegated publish where delegates were publishing to nodes near the target basis, rather than nodes covering the basis.

## [holochain\_keystore-0.4.0-dev.4](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_sqlite-0.4.0-dev.4](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.4)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.4](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.4)

## [kitsune\_p2p\_fetch-0.4.0-dev.4](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.4)

## [kitsune\_p2p\_mdns-0.4.0-dev.2](crates/kitsune_p2p_mdns/CHANGELOG.md#0.4.0-dev.2)

## [kitsune\_p2p\_proxy-0.4.0-dev.4](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_zome\_types-0.4.0-dev.4](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.4)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.4](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.4)

## [kitsune\_p2p\_transport\_quic-0.4.0-dev.4](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.4.0-dev.4)

## [holochain\_integrity\_types-0.4.0-dev.4](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.4)

## [kitsune\_p2p\_block-0.4.0-dev.4](crates/kitsune_p2p_block/CHANGELOG.md#0.4.0-dev.4)

## [kitsune\_p2p\_types-0.4.0-dev.4](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.4)

## [holo\_hash-0.4.0-dev.4](crates/holo_hash/CHANGELOG.md#0.4.0-dev.4)

## [kitsune\_p2p\_bin\_data-0.4.0-dev.4](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.4.0-dev.4)

## [kitsune\_p2p\_dht-0.4.0-dev.4](crates/kitsune_p2p_dht/CHANGELOG.md#0.4.0-dev.4)

## [kitsune\_p2p\_dht\_arc-0.4.0-dev.4](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.4.0-dev.4)

# 20240515.004441

## [hc\_service\_check-0.1.0-dev.2](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.2)

## [hcterm-0.4.0-dev.3](crates/hcterm/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_cli-0.4.0-dev.3](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.3)

## [holochain-0.4.0-dev.3](crates/holochain/CHANGELOG.md#0.4.0-dev.3)

- App validation workflow: Fix bug where ops were stuck in app validation when multiple ops were requiring the same action or entry hash. Such ops were erroneously filtered out from validation for being marked as ops awaiting hashes and not unmarked as awaiting once the hashes had arrived.

## [holochain\_cli\_bundle-0.4.0-dev.3](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.3](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_cli\_sandbox-0.4.0-dev.3](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_cascade-0.4.0-dev.3](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_conductor\_api-0.4.0-dev.3](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_conductor\_services-0.3.0-dev.3](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.3)

## [holochain\_test\_wasm\_common-0.4.0-dev.3](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_wasm\_test\_utils-0.4.0-dev.3](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_websocket-0.4.0-dev.3](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.3)

## [hdk-0.4.0-dev.3](crates/hdk/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_state-0.4.0-dev.3](crates/holochain_state/CHANGELOG.md#0.4.0-dev.3)

## [hdi-0.5.0-dev.3](crates/hdi/CHANGELOG.md#0.5.0-dev.3)

## [holochain\_p2p-0.4.0-dev.3](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.3)

## [hc\_sleuth-0.4.0-dev.3](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.3)

## [hdk\_derive-0.4.0-dev.3](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.3)

## [aitia-0.3.0-dev.2](crates/aitia/CHANGELOG.md#0.3.0-dev.2)

## [holochain\_state\_types-0.4.0-dev.3](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_types-0.4.0-dev.3](crates/holochain_types/CHANGELOG.md#0.4.0-dev.3)

## [kitsune\_p2p-0.4.0-dev.3](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_keystore-0.4.0-dev.3](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_sqlite-0.4.0-dev.3](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.3)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.3](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.3)

## [kitsune\_p2p\_fetch-0.4.0-dev.3](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.3)

## [kitsune\_p2p\_proxy-0.4.0-dev.3](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_zome\_types-0.4.0-dev.3](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.3)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.3](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.3)

## [kitsune\_p2p\_transport\_quic-0.4.0-dev.3](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_integrity\_types-0.4.0-dev.3](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.3)

## [kitsune\_p2p\_block-0.4.0-dev.3](crates/kitsune_p2p_block/CHANGELOG.md#0.4.0-dev.3)

## [kitsune\_p2p\_types-0.4.0-dev.3](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.3)

## [holo\_hash-0.4.0-dev.3](crates/holo_hash/CHANGELOG.md#0.4.0-dev.3)

## [kitsune\_p2p\_bin\_data-0.4.0-dev.3](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.4.0-dev.3)

## [kitsune\_p2p\_dht-0.4.0-dev.3](crates/kitsune_p2p_dht/CHANGELOG.md#0.4.0-dev.3)

## [kitsune\_p2p\_dht\_arc-0.4.0-dev.3](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.4.0-dev.3)

## [holochain\_trace-0.4.0-dev.2](crates/holochain_trace/CHANGELOG.md#0.4.0-dev.2)

# 20240508.003809

## [hc\_service\_check-0.1.0-dev.1](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.1)

## [hcterm-0.4.0-dev.2](crates/hcterm/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_cli-0.4.0-dev.2](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.2)

## [holochain-0.4.0-dev.2](crates/holochain/CHANGELOG.md#0.4.0-dev.2)

- System validation: Added a new rule that no new actions are allowed following a chain close action.
- App validation workflow: Add module-level documentation.
- Validation: Remove unused type `DhtOpOrder`. This type is superseded by `OpOrder`.

## [holochain\_cli\_bundle-0.4.0-dev.2](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.2](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_cli\_sandbox-0.4.0-dev.2](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_cascade-0.4.0-dev.2](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_conductor\_api-0.4.0-dev.2](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_conductor\_services-0.3.0-dev.2](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.2)

## [holochain\_test\_wasm\_common-0.4.0-dev.2](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_wasm\_test\_utils-0.4.0-dev.2](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_websocket-0.4.0-dev.2](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.2)

## [hdk-0.4.0-dev.2](crates/hdk/CHANGELOG.md#0.4.0-dev.2)

- Adds two new HDK functions `close_chain` and `open_chain` that allow `Action::CloseChain` and `Action::OpenChain` respectively, to be created. These are intended to be used for DNA migrations. There is an example in the Holochain functions tests in ‘migration.rs’ \#3804

## [holochain\_state-0.4.0-dev.2](crates/holochain_state/CHANGELOG.md#0.4.0-dev.2)

## [hdi-0.5.0-dev.2](crates/hdi/CHANGELOG.md#0.5.0-dev.2)

## [holochain\_p2p-0.4.0-dev.2](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.2)

## [hc\_sleuth-0.4.0-dev.2](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.2)

## [hdk\_derive-0.4.0-dev.2](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_state\_types-0.4.0-dev.2](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_types-0.4.0-dev.2](crates/holochain_types/CHANGELOG.md#0.4.0-dev.2)

## [kitsune\_p2p-0.4.0-dev.2](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_keystore-0.4.0-dev.2](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_sqlite-0.4.0-dev.2](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.2)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.2](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.2)

## [kitsune\_p2p\_fetch-0.4.0-dev.2](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.2)

## [kitsune\_p2p\_mdns-0.4.0-dev.1](crates/kitsune_p2p_mdns/CHANGELOG.md#0.4.0-dev.1)

## [kitsune\_p2p\_proxy-0.4.0-dev.2](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_zome\_types-0.4.0-dev.2](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.2)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.2](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.2)

## [kitsune\_p2p\_transport\_quic-0.4.0-dev.2](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_integrity\_types-0.4.0-dev.2](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.2)

## [holochain\_nonce-0.4.0-dev.2](crates/holochain_nonce/CHANGELOG.md#0.4.0-dev.2)

## [kitsune\_p2p\_block-0.4.0-dev.2](crates/kitsune_p2p_block/CHANGELOG.md#0.4.0-dev.2)

## [kitsune\_p2p\_types-0.4.0-dev.2](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.2)

## [holo\_hash-0.4.0-dev.2](crates/holo_hash/CHANGELOG.md#0.4.0-dev.2)

## [kitsune\_p2p\_bin\_data-0.4.0-dev.2](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.4.0-dev.2)

## [kitsune\_p2p\_dht-0.4.0-dev.2](crates/kitsune_p2p_dht/CHANGELOG.md#0.4.0-dev.2)

## [fixt-0.4.0-dev.1](crates/fixt/CHANGELOG.md#0.4.0-dev.1)

## [kitsune\_p2p\_dht\_arc-0.4.0-dev.2](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.4.0-dev.2)

## [kitsune\_p2p\_timestamp-0.4.0-dev.1](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.4.0-dev.1)

# 20240501.152652

## [hc\_service\_check-0.1.0-dev.0](crates/hc_service_check/CHANGELOG.md#0.1.0-dev.0)

## [hcterm-0.4.0-dev.1](crates/hcterm/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_cli-0.4.0-dev.1](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.1)

## [holochain-0.4.0-dev.1](crates/holochain/CHANGELOG.md#0.4.0-dev.1)

- **BREAKING** - Serialization: Update of serialization packages `holochain-serialization` and `holochain-wasmer-*` leads to general message format change for enums. Previously an enum value like

<!-- end list -->

``` rust
enum Enum {
  Variant1,
  Variant2,
}
let value = Enum::Variant1;
```

was serialized as (JSON representation)

``` json
{
  "value": {
    "variant1": null
  }
}
```

Now it serializes to

``` json
{
  "value": "variant1"
}
```

- Adds a new admin interface call `RevokeAppAuthenticationToken` to revoke issued app authentication tokens. \#3765
- App validation workflow: Validate ops in sequence instead of in parallel. Ops validated one after the other have a higher chance of being validated if they depend on earlier ops. When validated in parallel, they potentially needed to await a next workflow run when the dependent op would have been validated.

## [holochain\_cli\_bundle-0.4.0-dev.1](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.1](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_cli\_sandbox-0.4.0-dev.1](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_cascade-0.4.0-dev.1](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_conductor\_api-0.4.0-dev.1](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_conductor\_services-0.3.0-dev.1](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.1)

## [holochain\_metrics-0.4.0-dev.1](crates/holochain_metrics/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_test\_wasm\_common-0.4.0-dev.1](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_wasm\_test\_utils-0.4.0-dev.1](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_websocket-0.4.0-dev.1](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.1)

## [hdk-0.4.0-dev.1](crates/hdk/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_state-0.4.0-dev.1](crates/holochain_state/CHANGELOG.md#0.4.0-dev.1)

## [hdi-0.5.0-dev.1](crates/hdi/CHANGELOG.md#0.5.0-dev.1)

## [holochain\_p2p-0.4.0-dev.1](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.1)

## [hc\_sleuth-0.4.0-dev.1](crates/hc_sleuth/CHANGELOG.md#0.4.0-dev.1)

## [hdk\_derive-0.4.0-dev.1](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.1)

## [aitia-0.3.0-dev.1](crates/aitia/CHANGELOG.md#0.3.0-dev.1)

## [holochain\_state\_types-0.4.0-dev.1](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_types-0.4.0-dev.1](crates/holochain_types/CHANGELOG.md#0.4.0-dev.1)

## [kitsune\_p2p-0.4.0-dev.1](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_keystore-0.4.0-dev.1](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_sqlite-0.4.0-dev.1](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.1)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.1](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.1)

## [kitsune\_p2p\_fetch-0.4.0-dev.1](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.1)

## [kitsune\_p2p\_proxy-0.4.0-dev.1](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.1)

## [mr\_bundle-0.4.0-dev.1](crates/mr_bundle/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_zome\_types-0.4.0-dev.1](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.1)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.1](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.1)

## [kitsune\_p2p\_transport\_quic-0.4.0-dev.1](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_integrity\_types-0.4.0-dev.1](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_nonce-0.4.0-dev.1](crates/holochain_nonce/CHANGELOG.md#0.4.0-dev.1)

## [kitsune\_p2p\_block-0.4.0-dev.1](crates/kitsune_p2p_block/CHANGELOG.md#0.4.0-dev.1)

## [kitsune\_p2p\_types-0.4.0-dev.1](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.1)

## [holo\_hash-0.4.0-dev.1](crates/holo_hash/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_secure\_primitive-0.4.0-dev.1](crates/holochain_secure_primitive/CHANGELOG.md#0.4.0-dev.1)

## [kitsune\_p2p\_bin\_data-0.4.0-dev.1](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.4.0-dev.1)

## [kitsune\_p2p\_dht-0.4.0-dev.1](crates/kitsune_p2p_dht/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_util-0.4.0-dev.1](crates/holochain_util/CHANGELOG.md#0.4.0-dev.1)

## [kitsune\_p2p\_dht\_arc-0.4.0-dev.1](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.4.0-dev.1)

## [holochain\_trace-0.4.0-dev.1](crates/holochain_trace/CHANGELOG.md#0.4.0-dev.1)

# 20240501.004555

## [hcterm-0.4.0-dev.0](crates/hcterm/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_cli-0.4.0-dev.0](crates/holochain_cli/CHANGELOG.md#0.4.0-dev.0)

## [holochain-0.4.0-dev.0](crates/holochain/CHANGELOG.md#0.4.0-dev.0)

- **BREAKING** - Serialization: Update of serialization packages `holochain-serialization` and `holochain-wasmer-*` leads to general message format change for enums. Previously an enum value like

<!-- end list -->

``` rust
enum Enum {
  Variant1,
  Variant2,
}
let value = Enum::Variant1;
```

was serialized as (JSON representation)

``` json
{
  "value": {
    "variant1": null
  }
}
```

Now it serializes to

``` json
{
  "value": "variant1"
}
```

- Adds a new admin interface call `RevokeAppAuthenticationToken` to revoke issued app authentication tokens. \#3765
- App validation workflow: Validate ops in sequence instead of in parallel. Ops validated one after the other have a higher chance of being validated if they depend on earlier ops. When validated in parallel, they potentially needed to await a next workflow run when the dependent op would have been validated.

## [holochain\_cli\_bundle-0.4.0-dev.0](crates/holochain_cli_bundle/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_cli\_run\_local\_services-0.4.0-dev.0](crates/holochain_cli_run_local_services/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_cli\_sandbox-0.4.0-dev.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_cascade-0.4.0-dev.0](crates/holochain_cascade/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_conductor\_api-0.4.0-dev.0](crates/holochain_conductor_api/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_conductor\_services-0.3.0-dev.0](crates/holochain_conductor_services/CHANGELOG.md#0.3.0-dev.0)

## [holochain\_metrics-0.3.0-dev.0](crates/holochain_metrics/CHANGELOG.md#0.3.0-dev.0)

## [holochain\_test\_wasm\_common-0.4.0-dev.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_wasm\_test\_utils-0.4.0-dev.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_websocket-0.4.0-dev.0](crates/holochain_websocket/CHANGELOG.md#0.4.0-dev.0)

## [hdk-0.4.0-dev.0](crates/hdk/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_state-0.4.0-dev.0](crates/holochain_state/CHANGELOG.md#0.4.0-dev.0)

## [hdi-0.5.0-dev.0](crates/hdi/CHANGELOG.md#0.5.0-dev.0)

## [holochain\_p2p-0.4.0-dev.0](crates/holochain_p2p/CHANGELOG.md#0.4.0-dev.0)

## [hc\_sleuth-0.3.0-dev.0](crates/hc_sleuth/CHANGELOG.md#0.3.0-dev.0)

## [hdk\_derive-0.4.0-dev.0](crates/hdk_derive/CHANGELOG.md#0.4.0-dev.0)

## [aitia-0.2.0-dev.0](crates/aitia/CHANGELOG.md#0.2.0-dev.0)

## [holochain\_state\_types-0.4.0-dev.0](crates/holochain_state_types/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_types-0.4.0-dev.0](crates/holochain_types/CHANGELOG.md#0.4.0-dev.0)

## [kitsune\_p2p-0.4.0-dev.0](crates/kitsune_p2p/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_keystore-0.4.0-dev.0](crates/holochain_keystore/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_sqlite-0.4.0-dev.0](crates/holochain_sqlite/CHANGELOG.md#0.4.0-dev.0)

## [kitsune\_p2p\_bootstrap\_client-0.4.0-dev.0](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.4.0-dev.0)

## [kitsune\_p2p\_fetch-0.4.0-dev.0](crates/kitsune_p2p_fetch/CHANGELOG.md#0.4.0-dev.0)

## [kitsune\_p2p\_mdns-0.4.0-dev.0](crates/kitsune_p2p_mdns/CHANGELOG.md#0.4.0-dev.0)

## [kitsune\_p2p\_proxy-0.4.0-dev.0](crates/kitsune_p2p_proxy/CHANGELOG.md#0.4.0-dev.0)

## [mr\_bundle-0.4.0-dev.0](crates/mr_bundle/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_zome\_types-0.4.0-dev.0](crates/holochain_zome_types/CHANGELOG.md#0.4.0-dev.0)

## [kitsune\_p2p\_bootstrap-0.3.0-dev.0](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.3.0-dev.0)

## [kitsune\_p2p\_transport\_quic-0.4.0-dev.0](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_integrity\_types-0.4.0-dev.0](crates/holochain_integrity_types/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_nonce-0.4.0-dev.0](crates/holochain_nonce/CHANGELOG.md#0.4.0-dev.0)

## [kitsune\_p2p\_block-0.4.0-dev.0](crates/kitsune_p2p_block/CHANGELOG.md#0.4.0-dev.0)

## [kitsune\_p2p\_types-0.4.0-dev.0](crates/kitsune_p2p_types/CHANGELOG.md#0.4.0-dev.0)

## [holo\_hash-0.4.0-dev.0](crates/holo_hash/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_secure\_primitive-0.3.0-dev.0](crates/holochain_secure_primitive/CHANGELOG.md#0.3.0-dev.0)

## [kitsune\_p2p\_bin\_data-0.4.0-dev.0](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.4.0-dev.0)

## [kitsune\_p2p\_dht-0.4.0-dev.0](crates/kitsune_p2p_dht/CHANGELOG.md#0.4.0-dev.0)

## [fixt-0.4.0-dev.0](crates/fixt/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_util-0.3.0-dev.0](crates/holochain_util/CHANGELOG.md#0.3.0-dev.0)

## [kitsune\_p2p\_dht\_arc-0.4.0-dev.0](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.4.0-dev.0)

## [holochain\_trace-0.3.0-dev.0](crates/holochain_trace/CHANGELOG.md#0.3.0-dev.0)

## [kitsune\_p2p\_timestamp-0.4.0-dev.0](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.4.0-dev.0)

# 20240425.115844

## [hcterm-0.3.0-beta-dev.23](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.23)

## [holochain\_cli-0.3.0-beta-dev.47](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.47)

## [holochain-0.3.0-beta-dev.48](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.48)

## [holochain\_cli\_bundle-0.3.0-beta-dev.44](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.44)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.29](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.29)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.47](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.47)

## [holochain\_cascade-0.3.0-beta-dev.47](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.47)

## [holochain\_conductor\_api-0.3.0-beta-dev.47](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.47)

## [holochain\_conductor\_services-0.2.0-beta-dev.17](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.17)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.41](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.41)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.45](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.45)

## [holochain\_websocket-0.3.0-beta-dev.22](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.22)

## [hdk-0.3.0-beta-dev.41](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.41)

## [holochain\_state-0.3.0-beta-dev.46](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.46)

## [holochain\_p2p-0.3.0-beta-dev.46](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.46)

## [hc\_sleuth-0.2.0-beta-dev.17](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.17)

## [holochain\_types-0.3.0-beta-dev.43](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.43)

## [kitsune\_p2p-0.3.0-beta-dev.40](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.40)

- **BREAKING** - AgentInfo uses a quantized arc instead of an arc half-length to represent DHT coverage. This is a breaking protocol change, nodes on different versions will not be able to gossip with each other.

## [holochain\_keystore-0.3.0-beta-dev.37](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.37)

## [holochain\_sqlite-0.3.0-beta-dev.43](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.43)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.34](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.34)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.31](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.31)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.28](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_zome\_types-0.3.0-beta-dev.36](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.36)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.28](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.28)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.28](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.28)

## [kitsune\_p2p\_types-0.3.0-beta-dev.28](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.28)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.24](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.24)

# 20240424.004413

## [hcterm-0.3.0-beta-dev.22](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.22)

## [holochain\_cli-0.3.0-beta-dev.46](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.46)

## [holochain-0.3.0-beta-dev.47](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.47)

- Connections to Holochain app interfaces are now app specific, so anywhere that you used to have to provide an `installed_app_id` or `app_id` in requests, that is no longer required and has been removed. For example, `AppRequest::AppInfo` no longer takes any parameters and will return information about the app the connection is authenticated with. \#3643
- Signals are now only sent to clients that are connected to the app emitting the signal. When a cell is created by the conductor, it gets the ability to broadcast signals to any clients that are connected to the app that the cell is part of. When a client authenticates a connection to an app interface, the broadcaster for that app is found and attached to the connection. Previously all connected clients saw all signals, and there was no requirement to authenticate before receiving them. This is important to be aware of - if you connect to an app interface for signals only, you will still have to authenticate before receiving signals. \#3643
- App websocket connections now require authentication. There is a new admin operation `AdminRequest::IssueAppAuthenticationToken` which must be used to issue a connection token for a specific app. That token can be used with any app interface that will permit a connection to that app. After establishing a client connection, the first message must be an Authenticate message (rather than Request or Signal) and contain an `AppAuthenticationRequest` as its payload. \#3622
- When creating an app interface with `AdminRequest::AttachAppInterface` it is possible to specify an `installed_app_id` which will require that connections to that app interface are for the specified app. \#3622
- `AdminRequest::ListAppInterfaces` has been changed from returning a list of ports to return a list of `AppInterfaceInfo` which includes the port as well as the `installed_app_id` and `allowed_origins` for that interface. \#3622

## [holochain\_cli\_bundle-0.3.0-beta-dev.43](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.43)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.28](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.46](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.46)

## [holochain\_cascade-0.3.0-beta-dev.46](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.46)

## [holochain\_conductor\_api-0.3.0-beta-dev.46](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.46)

## [holochain\_conductor\_services-0.2.0-beta-dev.16](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.16)

## [holochain\_metrics-0.3.0-beta-dev.12](crates/holochain_metrics/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.40](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.40)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.44](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.44)

## [holochain\_websocket-0.3.0-beta-dev.21](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.21)

## [hdk-0.3.0-beta-dev.40](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.40)

## [holochain\_state-0.3.0-beta-dev.45](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.45)

## [hdi-0.4.0-beta-dev.36](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.36)

- **BREAKING**: Original action and entry have been removed from relevant variants of `Op`. To use original action and entry during validation, they can be explicitly fetched with HDK calls `must_get_action` and `must_get_entry`. Op is passed into the app validation callback `validate` where validation rules of an app can be implemented. For update and delete operations original action and original entry used to be prefetched, regardless of whether they were used in `validate` or not. Particularly for an update or delete of an entry it is not common to employ the original entry in validation. It is therefore removed from those variants of `Op` which means a potential performance increase for not having to fetch original actions and entries for all ops to be validated.

## [holochain\_p2p-0.3.0-beta-dev.45](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.45)

## [hc\_sleuth-0.2.0-beta-dev.16](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.16)

## [hdk\_derive-0.3.0-beta-dev.34](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.34)

## [aitia-0.2.0-beta-dev.9](crates/aitia/CHANGELOG.md#0.2.0-beta-dev.9)

## [holochain\_state\_types-0.3.0-beta-dev.40](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.40)

## [holochain\_types-0.3.0-beta-dev.42](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.42)

## [kitsune\_p2p-0.3.0-beta-dev.39](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.39)

## [holochain\_keystore-0.3.0-beta-dev.36](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.36)

## [holochain\_sqlite-0.3.0-beta-dev.42](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.42)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.33](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.33)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.30](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.30)

## [kitsune\_p2p\_mdns-0.3.0-beta-dev.4](crates/kitsune_p2p_mdns/CHANGELOG.md#0.3.0-beta-dev.4)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.27](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.27)

## [mr\_bundle-0.3.0-beta-dev.10](crates/mr_bundle/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_zome\_types-0.3.0-beta-dev.35](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.35)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.27](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.27)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.27](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_integrity\_types-0.3.0-beta-dev.33](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.33)

- **BREAKING**: Original action and entry have been removed from relevant variants of `Op`. To use original action and entry during validation, they can be explicitly fetched with HDK calls `must_get_action` and `must_get_entry`. Op is passed into the app validation callback `validate` where validation rules of an app can be implemented. For update and delete operations original action and original entry used to be prefetched, regardless of whether they were used in `validate` or not. Particularly for an update or delete of an entry it is not common to employ the original entry in validation. It is therefore removed from those variants of `Op` which means a potential performance increase for not having to fetch original actions and entries for all ops to be validated.

## [holochain\_nonce-0.3.0-beta-dev.27](crates/holochain_nonce/CHANGELOG.md#0.3.0-beta-dev.27)

## [kitsune\_p2p\_block-0.3.0-beta-dev.23](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.23)

## [kitsune\_p2p\_types-0.3.0-beta-dev.27](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.27)

## [holo\_hash-0.3.0-beta-dev.28](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.28)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.21](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.21)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.23](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.23)

## [fixt-0.3.0-beta-dev.4](crates/fixt/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_util-0.3.0-beta-dev.8](crates/holochain_util/CHANGELOG.md#0.3.0-beta-dev.8)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.20](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_trace-0.3.0-beta-dev.11](crates/holochain_trace/CHANGELOG.md#0.3.0-beta-dev.11)

## [kitsune\_p2p\_timestamp-0.3.0-beta-dev.10](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.3.0-beta-dev.10)

# 20240417.004246

## [hcterm-0.3.0-beta-dev.21](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.21)

## [holochain\_cli-0.3.0-beta-dev.45](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.45)

## [holochain-0.3.0-beta-dev.46](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.46)

## [holochain\_cli\_bundle-0.3.0-beta-dev.42](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.42)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.27](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.45](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.45)

## [holochain\_cascade-0.3.0-beta-dev.45](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.45)

## [holochain\_conductor\_api-0.3.0-beta-dev.45](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.45)

## [holochain\_conductor\_services-0.2.0-beta-dev.15](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.15)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.39](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.39)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.43](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.43)

## [holochain\_websocket-0.3.0-beta-dev.20](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.20)

## [hdk-0.3.0-beta-dev.39](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.39)

## [holochain\_state-0.3.0-beta-dev.44](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.44)

## [hdi-0.4.0-beta-dev.35](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.35)

## [holochain\_p2p-0.3.0-beta-dev.44](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.44)

## [hc\_sleuth-0.2.0-beta-dev.15](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.15)

## [hdk\_derive-0.3.0-beta-dev.33](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.33)

## [aitia-0.2.0-beta-dev.8](crates/aitia/CHANGELOG.md#0.2.0-beta-dev.8)

## [holochain\_state\_types-0.3.0-beta-dev.39](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.39)

## [holochain\_types-0.3.0-beta-dev.41](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.41)

## [kitsune\_p2p-0.3.0-beta-dev.38](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.38)

- Kitsune will now close connections in two cases. Firstly, when receiving an updated agent info that indicates that the peer URL for an agent has changed. If there is an open connection to the old peer URL then it will be closed. Secondly, when if a message from a peer fails to decode. This is likely sign that communication between two conductors is not going to work so the connection is closed.

## [holochain\_keystore-0.3.0-beta-dev.35](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.35)

## [holochain\_sqlite-0.3.0-beta-dev.41](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.41)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.32](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.32)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.29](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.29)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.26](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.26)

## [mr\_bundle-0.3.0-beta-dev.9](crates/mr_bundle/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_zome\_types-0.3.0-beta-dev.34](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.34)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.26](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.26)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.26](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain\_integrity\_types-0.3.0-beta-dev.32](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.32)

## [kitsune\_p2p\_block-0.3.0-beta-dev.22](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.22)

## [kitsune\_p2p\_types-0.3.0-beta-dev.26](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.26)

## [holo\_hash-0.3.0-beta-dev.27](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.27)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.20](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.20)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.22](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.22)

## [holochain\_util-0.3.0-beta-dev.7](crates/holochain_util/CHANGELOG.md#0.3.0-beta-dev.7)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.19](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain\_trace-0.3.0-beta-dev.10](crates/holochain_trace/CHANGELOG.md#0.3.0-beta-dev.10)

# 20240410.004338

## [hcterm-0.3.0-beta-dev.20](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_cli-0.3.0-beta-dev.44](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.44)

## [holochain-0.3.0-beta-dev.45](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.45)

- App validation workflow: Mock network in unit tests using new type `GenericNetwork` to properly test `must_get_agent_activity`. Previously that was not possible, as all peers in a test case were authorities for each other and `must_get_agent_activity` would therefore not send requests to the network.

## [holochain\_cli\_bundle-0.3.0-beta-dev.41](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.41)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.44](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.44)

## [holochain\_cascade-0.3.0-beta-dev.44](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.44)

## [holochain\_conductor\_api-0.3.0-beta-dev.44](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.44)

## [holochain\_conductor\_services-0.2.0-beta-dev.14](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.14)

## [holochain\_metrics-0.3.0-beta-dev.11](crates/holochain_metrics/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.38](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.38)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.42](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.42)

## [holochain\_websocket-0.3.0-beta-dev.19](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.19)

## [hdk-0.3.0-beta-dev.38](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.38)

## [holochain\_state-0.3.0-beta-dev.43](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.43)

## [hdi-0.4.0-beta-dev.34](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.34)

## [holochain\_p2p-0.3.0-beta-dev.43](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.43)

- Add `GenericNetwork` type that allows for mocking a network using \[`MockHolochainP2pDnaT`\].

## [hc\_sleuth-0.2.0-beta-dev.14](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.14)

## [hdk\_derive-0.3.0-beta-dev.32](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.32)

## [holochain\_state\_types-0.3.0-beta-dev.38](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.38)

## [holochain\_types-0.3.0-beta-dev.40](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.40)

## [kitsune\_p2p-0.3.0-beta-dev.37](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.37)

## [holochain\_keystore-0.3.0-beta-dev.34](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.34)

## [holochain\_sqlite-0.3.0-beta-dev.40](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.40)

## [holochain\_zome\_types-0.3.0-beta-dev.33](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.33)

## [holochain\_integrity\_types-0.3.0-beta-dev.31](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.31)

# 20240403.160133

## [hcterm-0.3.0-beta-dev.19](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain\_cli-0.3.0-beta-dev.43](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.43)

## [holochain-0.3.0-beta-dev.44](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.44)

- App validation workflow: Refactored to not wait for ops that the op being validated depends on, that are being fetched and thus keep the workflow occupied. The workflow no longer awaits the dependencies and instead sends off fetch requests in the background.
- `consistency_10s` and `consistency_60s` from `holochain::sweettest` are deprecated. Use `await_consistency` instead.

## [holochain\_cli\_bundle-0.3.0-beta-dev.40](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.40)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.26](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.43](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.43)

- Make `hc-sandbox call` support the `--force_admin_ports`/`-f` flag for specifying which admin ports to connect to. This takes precedence over the `--running`/`-r` flag which exists on the `call` subcommand. So you could still write `hc-sandbox -f 1234 call -r 5678` but the sandbox will connect to the admin port at 1234 instead of 5678.

## [holochain\_cascade-0.3.0-beta-dev.43](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.43)

## [holochain\_conductor\_api-0.3.0-beta-dev.43](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.43)

## [holochain\_conductor\_services-0.2.0-beta-dev.13](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.13)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.37](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.37)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.41](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.41)

## [holochain\_websocket-0.3.0-beta-dev.18](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.18)

## [hdk-0.3.0-beta-dev.37](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.37)

## [holochain\_state-0.3.0-beta-dev.42](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.42)

## [hdi-0.4.0-beta-dev.33](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.33)

## [holochain\_p2p-0.3.0-beta-dev.42](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.42)

## [hc\_sleuth-0.2.0-beta-dev.13](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.13)

## [hdk\_derive-0.3.0-beta-dev.31](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.31)

## [holochain\_state\_types-0.3.0-beta-dev.37](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.37)

## [holochain\_types-0.3.0-beta-dev.39](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.39)

## [kitsune\_p2p-0.3.0-beta-dev.36](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.36)

## [holochain\_keystore-0.3.0-beta-dev.33](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.33)

## [holochain\_sqlite-0.3.0-beta-dev.39](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.39)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.31](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.31)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.28](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.28)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.25](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_zome\_types-0.3.0-beta-dev.32](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.32)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.25](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.25)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.25](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_integrity\_types-0.3.0-beta-dev.30](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.30)

## [kitsune\_p2p\_types-0.3.0-beta-dev.25](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.25)

## [holo\_hash-0.3.0-beta-dev.26](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.26)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.21](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.21)

# 20240327.004300

## [hcterm-0.3.0-beta-dev.18](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_cli-0.3.0-beta-dev.42](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.42)

## [holochain-0.3.0-beta-dev.43](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.43)

- BREAKING: Holochain websockets now require an `allowed_origins` configuration to be provided. When connecting to the websocket a matching origin must be specified in the connection request `Origin` header. [\#3460](https://github.com/holochain/holochain/pull/3460)
  - The `ConductorConfiguration` has been changed so that specifying an admin interface requires an `allowed_origins` as well as the port it already required.
  - `AdminRequest::AddAdminInterfaces` has been updated as per the previous point.
  - `AdminRequest::AttachAppInterface` has also been updated so that attaching app ports requires an `allowed_origins` as well as the port it already required.
- BREAKING: Split the authored database by author. It was previous partitioned by DNA only and each agent that shared a DB because they were running the same DNA would have to share the write lock. This is a pretty serious bottleneck when the same app is being run for multiple agents on the same conductor. They are now separate files on disk and writes can proceed independently. There is no migration path for this change, if you have existing databases they will not be found. [\#3450](https://github.com/holochain/holochain/pull/3450)

## [holochain\_cli\_bundle-0.3.0-beta-dev.39](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.39)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.25](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.42](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.42)

## [holochain\_cascade-0.3.0-beta-dev.42](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.42)

## [holochain\_conductor\_api-0.3.0-beta-dev.42](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.42)

## [holochain\_conductor\_services-0.2.0-beta-dev.12](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.12)

## [holochain\_metrics-0.3.0-beta-dev.10](crates/holochain_metrics/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.36](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.36)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.40](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.40)

## [holochain\_websocket-0.3.0-beta-dev.17](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.17)

- `WebsocketListener` now requires an `allowed_origins` configuration to be provided. When connecting to the websocket a matching origin must be specified in the connection request `Origin` header. [\#3460](https://github.com/holochain/holochain/pull/3460)

## [hdk-0.3.0-beta-dev.36](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.36)

## [holochain\_state-0.3.0-beta-dev.41](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.41)

## [hdi-0.4.0-beta-dev.32](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.32)

## [holochain\_p2p-0.3.0-beta-dev.41](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.41)

## [hc\_sleuth-0.2.0-beta-dev.12](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.12)

## [hdk\_derive-0.3.0-beta-dev.30](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.30)

## [aitia-0.2.0-beta-dev.7](crates/aitia/CHANGELOG.md#0.2.0-beta-dev.7)

## [holochain\_state\_types-0.3.0-beta-dev.36](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.36)

## [holochain\_types-0.3.0-beta-dev.38](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.38)

- Added `AllowedOrigins` which is intended to be used with `holochain_websocket` for controlling access. It is placed here for crates need to know about origins but don’t depend on `holochain_websocket`. [\#3460](https://github.com/holochain/holochain/pull/3460)

## [kitsune\_p2p-0.3.0-beta-dev.35](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.35)

## [holochain\_keystore-0.3.0-beta-dev.32](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.32)

## [holochain\_sqlite-0.3.0-beta-dev.38](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.38)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.30](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.30)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.27](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.27)

## [kitsune\_p2p\_mdns-0.3.0-beta-dev.3](crates/kitsune_p2p_mdns/CHANGELOG.md#0.3.0-beta-dev.3)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.24](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.24)

## [mr\_bundle-0.3.0-beta-dev.8](crates/mr_bundle/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_zome\_types-0.3.0-beta-dev.31](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.31)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.24](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.24)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.24](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.24)

## [holochain\_integrity\_types-0.3.0-beta-dev.29](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.29)

## [holochain\_nonce-0.3.0-beta-dev.26](crates/holochain_nonce/CHANGELOG.md#0.3.0-beta-dev.26)

## [kitsune\_p2p\_block-0.3.0-beta-dev.21](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.21)

## [kitsune\_p2p\_types-0.3.0-beta-dev.24](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.24)

## [holo\_hash-0.3.0-beta-dev.25](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_secure\_primitive-0.3.0-beta-dev.23](crates/holochain_secure_primitive/CHANGELOG.md#0.3.0-beta-dev.23)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.19](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.19)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.20](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.20)

## [fixt-0.3.0-beta-dev.3](crates/fixt/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_util-0.3.0-beta-dev.6](crates/holochain_util/CHANGELOG.md#0.3.0-beta-dev.6)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.18](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_trace-0.3.0-beta-dev.9](crates/holochain_trace/CHANGELOG.md#0.3.0-beta-dev.9)

## [kitsune\_p2p\_timestamp-0.3.0-beta-dev.9](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.3.0-beta-dev.9)

# 20240320.130406

## [hcterm-0.3.0-beta-dev.17](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.17)

## [holochain\_cli-0.3.0-beta-dev.41](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.41)

## [holochain-0.3.0-beta-dev.42](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.42)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.41](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.41)

## [holochain\_cascade-0.3.0-beta-dev.41](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.41)

## [holochain\_conductor\_api-0.3.0-beta-dev.41](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.41)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.39](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.39)

## [holochain\_state-0.3.0-beta-dev.40](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.40)

## [holochain\_p2p-0.3.0-beta-dev.40](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.40)

## [hc\_sleuth-0.2.0-beta-dev.11](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.11)

## [kitsune\_p2p-0.3.0-beta-dev.34](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.34)

# 20240320.003423

## [hcterm-0.3.0-beta-dev.16](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_cli-0.3.0-beta-dev.40](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.40)

## [holochain-0.3.0-beta-dev.41](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.41)

## [holochain\_cli\_bundle-0.3.0-beta-dev.38](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.38)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.40](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.40)

## [holochain\_cascade-0.3.0-beta-dev.40](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.40)

## [holochain\_conductor\_api-0.3.0-beta-dev.40](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.40)

## [holochain\_conductor\_services-0.2.0-beta-dev.11](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.11)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.35](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.35)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.38](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.38)

## [hdk-0.3.0-beta-dev.35](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.35)

## [holochain\_state-0.3.0-beta-dev.39](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.39)

## [hdi-0.4.0-beta-dev.31](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.31)

## [holochain\_p2p-0.3.0-beta-dev.39](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.39)

## [hc\_sleuth-0.2.0-beta-dev.10](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.10)

## [hdk\_derive-0.3.0-beta-dev.29](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.29)

- Added support for `#[hdk_extern]` usage with parameterless functions

## [holochain\_types-0.3.0-beta-dev.37](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.37)

## [holochain\_sqlite-0.3.0-beta-dev.37](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.37)

# 20240313.004312

## [hcterm-0.3.0-beta-dev.15](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.15)

## [holochain\_cli-0.3.0-beta-dev.39](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.39)

## [holochain-0.3.0-beta-dev.40](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.40)

## [holochain\_cli\_bundle-0.3.0-beta-dev.37](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.37)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.24](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.24)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.39](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.39)

## [holochain\_cascade-0.3.0-beta-dev.39](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.39)

## [holochain\_conductor\_api-0.3.0-beta-dev.39](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.39)

## [holochain\_conductor\_services-0.2.0-beta-dev.10](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.10)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.34](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.34)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.37](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.37)

## [holochain\_websocket-0.3.0-beta-dev.16](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.16)

## [hdk-0.3.0-beta-dev.34](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.34)

## [holochain\_state-0.3.0-beta-dev.38](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.38)

## [hdi-0.4.0-beta-dev.30](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.30)

## [holochain\_p2p-0.3.0-beta-dev.38](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.38)

## [hc\_sleuth-0.2.0-beta-dev.9](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.9)

## [hdk\_derive-0.3.0-beta-dev.28](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.28)

## [aitia-0.2.0-beta-dev.6](crates/aitia/CHANGELOG.md#0.2.0-beta-dev.6)

## [holochain\_state\_types-0.3.0-beta-dev.35](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.35)

## [holochain\_types-0.3.0-beta-dev.36](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.36)

## [holochain\_keystore-0.3.0-beta-dev.31](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.31)

## [holochain\_sqlite-0.3.0-beta-dev.36](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.36)

## [holochain\_zome\_types-0.3.0-beta-dev.30](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.30)

## [kitsune\_p2p-0.3.0-beta-dev.33](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.33)

- *BREAKING* Adds a preflight check in tx5 which requires the equality of two things: a `KITSUNE_PROTOCOL_VERSION`, which is incremented every time there is a breaking protocol change in Kitsune, and an opaque `user_data` passed in by the host, which allows the host to specify its own compatibility requirements. This allows protocol incompatibilities to be explicitly handled and logged, rather than letting things silently and unpredictably fail in case of a mismatch in protocol datatypes.

## [holochain\_integrity\_types-0.3.0-beta-dev.28](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.28)

## [kitsune\_p2p\_block-0.3.0-beta-dev.20](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.20)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.29](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.29)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.26](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.26)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.23](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.23)

## [holo\_hash-0.3.0-beta-dev.24](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.24)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.23](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.23)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.23](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.23)

## [kitsune\_p2p\_types-0.3.0-beta-dev.23](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.23)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.18](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.18)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.19](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.19)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.17](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.17)

## [holochain\_trace-0.3.0-beta-dev.8](crates/holochain_trace/CHANGELOG.md#0.3.0-beta-dev.8)

# 20240306.004209

## [hcterm-0.3.0-beta-dev.14](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.14)

## [holochain\_cli-0.3.0-beta-dev.38](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.38)

## [holochain-0.3.0-beta-dev.39](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.39)

## [holochain\_cli\_bundle-0.3.0-beta-dev.36](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.36)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.23](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.23)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.38](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.38)

## [holochain\_cascade-0.3.0-beta-dev.38](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.38)

## [holochain\_conductor\_api-0.3.0-beta-dev.38](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.38)

## [holochain\_conductor\_services-0.2.0-beta-dev.9](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.9)

## [holochain\_metrics-0.3.0-beta-dev.9](crates/holochain_metrics/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.33](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.33)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.36](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.36)

## [holochain\_websocket-0.3.0-beta-dev.15](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.15)

- *BREAKING* This is a breaking change ONLY if you are using the holochain\_websocket API, e.g. if you are using it directly as a websocket client rust library to connect to holochain. This is *NOT* breaking if you are using an existing other client, as the protocol remains the same. Many updates, fixes, and simplifications to the holochain websocket code. Including fixing websocket shutdowns when signals were emitted in post\_commit hooks and during overload conditions of emitted signal count. [\#3372](https://github.com/holochain/holochain/pull/3372)

## [hdk-0.3.0-beta-dev.33](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.33)

## [holochain\_state-0.3.0-beta-dev.37](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.37)

## [hdi-0.4.0-beta-dev.29](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.29)

## [holochain\_p2p-0.3.0-beta-dev.37](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.37)

## [hc\_sleuth-0.2.0-beta-dev.8](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.8)

## [hdk\_derive-0.3.0-beta-dev.27](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.27)

## [aitia-0.2.0-beta-dev.5](crates/aitia/CHANGELOG.md#0.2.0-beta-dev.5)

## [holochain\_state\_types-0.3.0-beta-dev.34](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.34)

## [holochain\_types-0.3.0-beta-dev.35](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.35)

## [holochain\_keystore-0.3.0-beta-dev.30](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.30)

## [holochain\_sqlite-0.3.0-beta-dev.35](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.35)

## [mr\_bundle-0.3.0-beta-dev.7](crates/mr_bundle/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain\_zome\_types-0.3.0-beta-dev.29](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.29)

- **BREAKING**: Rename `GetOptions` variants. `Content` becomes `Local` and queries now consistently only locally available data. No network calls are made. This applies to `get` and `get_details`. `Latest` becomes `Network` and fetches from the network if the caller is not an authority of the requested Action or Entry.

## [kitsune\_p2p-0.3.0-beta-dev.32](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.32)

## [holochain\_integrity\_types-0.3.0-beta-dev.27](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_nonce-0.3.0-beta-dev.25](crates/holochain_nonce/CHANGELOG.md#0.3.0-beta-dev.25)

## [kitsune\_p2p\_block-0.3.0-beta-dev.19](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.19)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.28](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.28)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.25](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.25)

## [kitsune\_p2p\_mdns-0.3.0-beta-dev.2](crates/kitsune_p2p_mdns/CHANGELOG.md#0.3.0-beta-dev.2)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.22](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.22)

## [holo\_hash-0.3.0-beta-dev.23](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.23)

## [holochain\_secure\_primitive-0.3.0-beta-dev.22](crates/holochain_secure_primitive/CHANGELOG.md#0.3.0-beta-dev.22)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.22](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.22)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.22](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.22)

## [kitsune\_p2p\_types-0.3.0-beta-dev.22](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.22)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.17](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.17)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.18](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.18)

## [fixt-0.3.0-beta-dev.2](crates/fixt/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_util-0.3.0-beta-dev.5](crates/holochain_util/CHANGELOG.md#0.3.0-beta-dev.5)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.16](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_trace-0.3.0-beta-dev.7](crates/holochain_trace/CHANGELOG.md#0.3.0-beta-dev.7)

## [kitsune\_p2p\_timestamp-0.3.0-beta-dev.8](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.3.0-beta-dev.8)

# 20240228.004140

## [hcterm-0.3.0-beta-dev.13](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_cli-0.3.0-beta-dev.37](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.37)

## [holochain-0.3.0-beta-dev.38](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.38)

- Some of the function signatures around SweetConductor app installation have changed slightly. You may need to use a slice (`&[x]`) instead of a collection of references (`[&x]`), or vice versa, in some places. If this is cumbersome please open an issue. [\#3310](https://github.com/holochain/holochain/pull/3310)
- Start refactoring app validation workflow by simplifying main validation loop. All op validations are awaited at once now instead of creating a stream of tasks and processing it in the background.

## [holochain\_cli\_bundle-0.3.0-beta-dev.35](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.35)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.37](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.37)

## [holochain\_cascade-0.3.0-beta-dev.37](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.37)

## [holochain\_conductor\_api-0.3.0-beta-dev.37](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.37)

## [holochain\_conductor\_services-0.2.0-beta-dev.8](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.8)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.32](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.32)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.35](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.35)

## [holochain\_websocket-0.3.0-beta-dev.14](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.14)

## [hdk-0.3.0-beta-dev.32](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.32)

- Added `create_clone_cell`, `disable_clone_cell`, `enable_clone_cell` and `delete_clone_cell` functionality to the HDK. This was previously only available on the admin interface of Holochain which shouldn’t be used by apps. Exposing this functionality through the HDK allows happ developers to manage clones from their backend code without having to worry about their apps breaking when more security is added to the admin interface. The only restriction on the use of these methods is that they will not permit you to create clones in another app. You can create clones of any cell within the app you make the host function calls from.
- **BREAKING**: Added parameter `GetOptions` to calls `get_links` and `get_link_details`, to allow for fetching only local data. With the default setting of this option - `Latest`, links and link details are fetched from the network. When specifically set to `Content`, the network call is skipped and the calls only consider locally available data.

## [holochain\_state-0.3.0-beta-dev.36](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.36)

## [hdi-0.4.0-beta-dev.28](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.28)

## [holochain\_p2p-0.3.0-beta-dev.36](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.36)

## [hc\_sleuth-0.2.0-beta-dev.7](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.7)

## [holochain\_types-0.3.0-beta-dev.34](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.34)

## [holochain\_keystore-0.3.0-beta-dev.29](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.29)

## [holochain\_sqlite-0.3.0-beta-dev.34](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.34)

## [mr\_bundle-0.3.0-beta-dev.6](crates/mr_bundle/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_zome\_types-0.3.0-beta-dev.28](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.28)

# 20240214.004310

## [holochain-0.3.0-beta-dev.37](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.37)

# 20240207.003254

## [hcterm-0.3.0-beta-dev.12](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_cli-0.3.0-beta-dev.36](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.36)

## [holochain-0.3.0-beta-dev.36](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.36)

- Added `lair_keystore_version_req` to the output of `--build-info` for Holochain.
- BREAKING: Changed `post_commit` behavior so that it only gets called after a commit to the source chain. Previously, it would get called after every zome call, regardless of if a commit happened. [\#3302](https://github.com/holochain/holochain/pull/3302)
- Fixed a performance bug: various extra tasks were being triggered after every zome call which are only necessary if the zome call resulted in commits to the source chain. The fix should improve performance for read-only zome calls. [\#3302](https://github.com/holochain/holochain/pull/3302)
- Fixed a bug during the admin call `GrantZomeCallCapability`, where if the source chain had not yet been initialized, it was possible to create a capability grant before the `init()` callback runs. Now, `init()` is guaranteed to run before any cap grants are created.
- Updates sys validation to allow the timestamps of two actions on the same chain to be equal, rather than requiring them to strictly increasing.

## [holochain\_cli\_bundle-0.3.0-beta-dev.34](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.34)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.22](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.22)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.36](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.36)

## [holochain\_cascade-0.3.0-beta-dev.36](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.36)

## [holochain\_conductor\_api-0.3.0-beta-dev.36](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.36)

## [holochain\_conductor\_services-0.2.0-beta-dev.7](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.7)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.31](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.31)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.34](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.34)

## [holochain\_websocket-0.3.0-beta-dev.13](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.13)

## [hdk-0.3.0-beta-dev.31](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.31)

## [holochain\_state-0.3.0-beta-dev.35](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.35)

## [hdi-0.4.0-beta-dev.27](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.27)

## [holochain\_p2p-0.3.0-beta-dev.35](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.35)

## [hc\_sleuth-0.2.0-beta-dev.6](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.6)

## [hdk\_derive-0.3.0-beta-dev.26](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.26)

## [aitia-0.2.0-beta-dev.4](crates/aitia/CHANGELOG.md#0.2.0-beta-dev.4)

## [holochain\_state\_types-0.3.0-beta-dev.33](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.33)

## [holochain\_types-0.3.0-beta-dev.33](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.33)

## [holochain\_keystore-0.3.0-beta-dev.28](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_sqlite-0.3.0-beta-dev.33](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.33)

## [mr\_bundle-0.3.0-beta-dev.5](crates/mr_bundle/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain\_zome\_types-0.3.0-beta-dev.27](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.27)

## [kitsune\_p2p-0.3.0-beta-dev.31](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.31)

- *BREAKING* Updates tx5 to a version using new endpoint state logic and a new incompatible protocol. [\#3287](https://github.com/holochain/holochain/pull/3287)

## [holochain\_integrity\_types-0.3.0-beta-dev.26](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain\_nonce-0.3.0-beta-dev.24](crates/holochain_nonce/CHANGELOG.md#0.3.0-beta-dev.24)

## [kitsune\_p2p\_block-0.3.0-beta-dev.18](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.18)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.27](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.27)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.24](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.24)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.21](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.21)

## [holo\_hash-0.3.0-beta-dev.22](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.22)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.21](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.21)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.21](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.21)

## [kitsune\_p2p\_types-0.3.0-beta-dev.21](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.21)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.16](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.16)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.17](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.17)

## [fixt-0.3.0-beta-dev.1](crates/fixt/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_util-0.3.0-beta-dev.4](crates/holochain_util/CHANGELOG.md#0.3.0-beta-dev.4)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.15](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.15)

## [kitsune\_p2p\_timestamp-0.3.0-beta-dev.7](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.3.0-beta-dev.7)

# 20240201.115513

## [hcterm-0.3.0-beta-dev.11](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_cli-0.3.0-beta-dev.35](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.35)

## [holochain-0.3.0-beta-dev.35](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.35)

- There is no longer a notion of “joining the network”. Previously, apps could fail to be enabled, accompanied by an error “Timed out trying to join the network” or “Error while trying to join the network”. Now, apps never fail to start for this reason. If the network cannot be reached, the app starts anyway. It is up to the UI to determine whether the node is in an “online” state via `AppRequest::NetworkInfo` (soon-to-be improved with richer information).
- CellStatus is deprecated and only remains in areas where deserialization would break if it were removed. The only valid CellStatus now is `CellStatus::Joined`.

## [holochain\_cli\_bundle-0.3.0-beta-dev.33](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.33)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.21](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.21)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.35](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.35)

## [holochain\_cascade-0.3.0-beta-dev.35](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.35)

## [holochain\_conductor\_api-0.3.0-beta-dev.35](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.35)

## [holochain\_conductor\_services-0.2.0-beta-dev.6](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.6)

## [holochain\_metrics-0.3.0-beta-dev.8](crates/holochain_metrics/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.30](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.30)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.33](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.33)

## [holochain\_websocket-0.3.0-beta-dev.12](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.12)

## [hdk-0.3.0-beta-dev.30](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.30)

## [holochain\_state-0.3.0-beta-dev.34](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.34)

## [hdi-0.4.0-beta-dev.26](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.26)

## [holochain\_p2p-0.3.0-beta-dev.34](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.34)

## [hc\_sleuth-0.2.0-beta-dev.5](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.5)

## [hdk\_derive-0.3.0-beta-dev.25](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.25)

## [aitia-0.2.0-beta-dev.3](crates/aitia/CHANGELOG.md#0.2.0-beta-dev.3)

## [holochain\_state\_types-0.3.0-beta-dev.32](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.32)

## [holochain\_types-0.3.0-beta-dev.32](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.32)

## [holochain\_keystore-0.3.0-beta-dev.27](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.27)

- Update Lair version to 0.4.1, see the Lair changelog [here](https://github.com/holochain/lair/blob/main/crates/lair_keystore/CHANGELOG.md#041). \#3249

## [holochain\_sqlite-0.3.0-beta-dev.32](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.32)

## [holochain\_zome\_types-0.3.0-beta-dev.26](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.26)

## [kitsune\_p2p-0.3.0-beta-dev.30](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.30)

- Performance improvement by reducing the number of `query_agents` calls used by Kitsune. The host (Holochain conductor) responds to these queries using an in-memory store which is fast but all the queries go through the `ghost_actor` so making an excessive number of calls for the same information reduces the availability of the host for other calls. For a test which sets up 10 spaces (equivalent to a happ running on the host) this change takes the number of host queries for agent info from ~13k to ~1.4k. The removed calls were largely redundant since Kitsune refreshes agent info every 1s anyway so it shouldn’t need to make many further calls between refreshes.

- Minor optimisation when delegate broadcasting ops, the delegated broadcasts will now avoid connecting back to the source. There is currently no way to prevent other agents that were delegated to from connecting to each other but this change takes care of one case.

## [holochain\_integrity\_types-0.3.0-beta-dev.25](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_nonce-0.3.0-beta-dev.23](crates/holochain_nonce/CHANGELOG.md#0.3.0-beta-dev.23)

## [kitsune\_p2p\_block-0.3.0-beta-dev.17](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.17)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.26](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.26)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.23](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.23)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.20](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.20)

## [holo\_hash-0.3.0-beta-dev.21](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.21)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.20](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.20)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.20](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.20)

## [kitsune\_p2p\_types-0.3.0-beta-dev.20](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.20)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.15](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.15)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.16](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.16)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.14](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.14)

## [kitsune\_p2p\_timestamp-0.3.0-beta-dev.6](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.3.0-beta-dev.6)

# 20240124.004605

## [hcterm-0.3.0-beta-dev.10](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_cli-0.3.0-beta-dev.34](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.34)

## [holochain-0.3.0-beta-dev.34](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.34)

- Fix: Wasmer cache was deserializing modules for every zome call which slowed them down. Additionally the instance cache that was supposed to store callable instances of modules was not doing that correctly. A cache for deserialized modules has been re-introduced and the instance cache was removed, following recommendation from the wasmer team regarding caching.
- Fix: Call contexts of internal callbacks like `validate` were not cleaned up from an in-memory map. Now external as well as internal callbacks remove the call contexts from memory. This is covered by a test.
- **BREAKING CHANGE:** Wasmer-related items from `holochain_types` have been moved to crate `holochain_wasmer_host::module`.

## [holochain\_cli\_bundle-0.3.0-beta-dev.32](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.32)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.34](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.34)

## [holochain\_cascade-0.3.0-beta-dev.34](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.34)

## [holochain\_conductor\_api-0.3.0-beta-dev.34](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.34)

- Added `DumpConductorState` admin method

## [holochain\_conductor\_services-0.2.0-beta-dev.5](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.5)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.29](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.29)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.32](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.32)

## [holochain\_websocket-0.3.0-beta-dev.11](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.11)

## [hdk-0.3.0-beta-dev.29](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.29)

## [holochain\_state-0.3.0-beta-dev.33](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.33)

## [hdi-0.4.0-beta-dev.25](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.25)

## [holochain\_p2p-0.3.0-beta-dev.33](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.33)

## [hc\_sleuth-0.2.0-beta-dev.4](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.4)

## [hdk\_derive-0.3.0-beta-dev.24](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.24)

## [holochain\_state\_types-0.3.0-beta-dev.31](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.31)

## [holochain\_types-0.3.0-beta-dev.31](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.31)

- Refactor: All logic related to modules and wasmer caching has been moved to `holochain-wasmer`. Consequently functions for wasmer development under iOS need to be imported from there.

## [holochain\_keystore-0.3.0-beta-dev.26](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain\_sqlite-0.3.0-beta-dev.31](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.31)

## [holochain\_zome\_types-0.3.0-beta-dev.25](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.25)

## [kitsune\_p2p-0.3.0-beta-dev.29](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.29)

## [holochain\_integrity\_types-0.3.0-beta-dev.24](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.24)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.22](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.22)

- Enhance source backoff logic. The fetch pool used to give a source a 5 minute pause if it failed to serve an op before using the source again. Now the failures to serve by sources is tracked across the pool. Sources that fail too often will be put on a backoff to give them a chance to deal with their current workload before we use them again. For hosts that continue to not respond they will be dropped as sources for ops. Ops that end up with no sources will be dropped from the fetch pool. This means that we can stop using resources on ops we will never be able to fetch. If a source appears who is capable of serving the missing ops then they should be re-added to the fetch pool.

## [holo\_hash-0.3.0-beta-dev.20](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.20)

# 20240117.004514

## [hcterm-0.3.0-beta-dev.9](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_cli-0.3.0-beta-dev.33](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.33)

## [holochain-0.3.0-beta-dev.33](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.33)

- Make sqlite-encrypted a default feature

- Sys validation will no longer check the integrity with the previous action for StoreRecord or StoreEntry ops. These ‘store record’ checks are now only done for RegisterAgentActivity ops which we are sent when we are responsible for validating an agents whole chain. This avoids fetching and caching ops that we don’t actually need.

## [holochain\_cli\_bundle-0.3.0-beta-dev.31](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.31)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.33](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.33)

## [holochain\_cascade-0.3.0-beta-dev.33](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.33)

## [holochain\_conductor\_api-0.3.0-beta-dev.33](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.33)

## [holochain\_conductor\_services-0.2.0-beta-dev.4](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.4)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.28](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.31](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.31)

## [holochain\_websocket-0.3.0-beta-dev.10](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.10)

## [hdk-0.3.0-beta-dev.28](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_state-0.3.0-beta-dev.32](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.32)

## [hdi-0.4.0-beta-dev.24](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.24)

## [holochain\_p2p-0.3.0-beta-dev.32](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.32)

## [hc\_sleuth-0.2.0-beta-dev.3](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.3)

## [hdk\_derive-0.3.0-beta-dev.23](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.23)

- **BREAKING CHANGE**: Renamed macros `hdk_entry_defs` to `hdk_entry_types` and `entry_def` to `entry_type` for naming consistency with `hdk_link_types` [\#2979](https://github.com/holochain/holochain/pull/2979)

## [holochain\_state\_types-0.3.0-beta-dev.30](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.30)

## [holochain\_types-0.3.0-beta-dev.30](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.30)

## [holochain\_keystore-0.3.0-beta-dev.25](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_sqlite-0.3.0-beta-dev.30](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.30)

- Provide a mechanism to automatically encrypt databases which are currently unencrypted. This is useful if you are switching from a Holochain built with the `sqlite` feature, to a Holochain built with `sqlite-encrypted`. In order to enable this mechanism you will need to set the environment variable `HOLOCHAIN_MIGRATE_UNENCRYPTED=true`. *DANGER*: If you switch your Holochain without this environment variable then on first startup it will recognise your cache, dht, peer and kitsune metrics databases will be recognised as corrupt and automatically wiped. These databases may be rebuilt, assuming that the same data is still available from other peers, but please consider making a backup before attempting to make the switch.

## [holochain\_zome\_types-0.3.0-beta-dev.24](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.24)

## [holochain\_integrity\_types-0.3.0-beta-dev.23](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.23)

- Adds `DnaCompatParams` to DnaDef, a new set of parameters that determines network compatibility between instances. These parameters are similar to DnaModifiers in that they affect the DNA hash, but they are not settable by the DNA dev – they are set automatically by the conductor at install time. This ensures that the same DNA installed into two different conductors with incompatible features will wind up with two different DNA hashes, so that they won’t attempt to communicate and fail.

# 20240112.112002

## [hcterm-0.3.0-beta-dev.8](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_cli-0.3.0-beta-dev.32](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.32)

## [holochain-0.3.0-beta-dev.32](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.32)

## [holochain\_cli\_bundle-0.3.0-beta-dev.30](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.30)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.20](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.32](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.32)

## [holochain\_cascade-0.3.0-beta-dev.32](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.32)

## [holochain\_conductor\_api-0.3.0-beta-dev.32](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.32)

## [holochain\_conductor\_services-0.2.0-beta-dev.3](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.3)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.27](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.30](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.30)

## [holochain\_websocket-0.3.0-beta-dev.9](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.9)

## [hdk-0.3.0-beta-dev.27](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_state-0.3.0-beta-dev.31](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.31)

## [hdi-0.4.0-beta-dev.23](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.23)

## [holochain\_p2p-0.3.0-beta-dev.31](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.31)

## [hc\_sleuth-0.2.0-beta-dev.2](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.2)

## [hdk\_derive-0.3.0-beta-dev.22](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.22)

## [aitia-0.2.0-beta-dev.2](crates/aitia/CHANGELOG.md#0.2.0-beta-dev.2)

## [holochain\_state\_types-0.3.0-beta-dev.29](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.29)

## [holochain\_types-0.3.0-beta-dev.29](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.29)

## [holochain\_keystore-0.3.0-beta-dev.24](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.24)

## [holochain\_sqlite-0.3.0-beta-dev.29](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.29)

## [mr\_bundle-0.3.0-beta-dev.4](crates/mr_bundle/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_zome\_types-0.3.0-beta-dev.23](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.23)

## [kitsune\_p2p-0.3.0-beta-dev.28](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_integrity\_types-0.3.0-beta-dev.22](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.22)

## [kitsune\_p2p\_block-0.3.0-beta-dev.16](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.16)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.25](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.25)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.21](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.21)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.19](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.19)

## [holo\_hash-0.3.0-beta-dev.19](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.19)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.19](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.19)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.19](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.19)

## [kitsune\_p2p\_types-0.3.0-beta-dev.19](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.19)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.14](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.14)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.15](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.15)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.13](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_trace-0.3.0-beta-dev.6](crates/holochain_trace/CHANGELOG.md#0.3.0-beta-dev.6)

# 20240110.204032

## [hcterm-0.3.0-beta-dev.7](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain\_cli-0.3.0-beta-dev.31](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.31)

## [holochain-0.3.0-beta-dev.31](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.31)

## [holochain\_cli\_bundle-0.3.0-beta-dev.29](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.29)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.19](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.31](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.31)

## [holochain\_cascade-0.3.0-beta-dev.31](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.31)

## [holochain\_conductor\_api-0.3.0-beta-dev.31](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.31)

## [holochain\_conductor\_services-0.2.0-beta-dev.2](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.2)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.26](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.29](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.29)

## [holochain\_websocket-0.3.0-beta-dev.8](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.8)

## [hdk-0.3.0-beta-dev.26](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain\_state-0.3.0-beta-dev.30](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.30)

## [hdi-0.4.0-beta-dev.22](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.22)

## [holochain\_p2p-0.3.0-beta-dev.30](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.30)

## [hc\_sleuth-0.2.0-beta-dev.1](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.1)

## [hdk\_derive-0.3.0-beta-dev.21](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.21)

## [aitia-0.2.0-beta-dev.1](crates/aitia/CHANGELOG.md#0.2.0-beta-dev.1)

## [holochain\_state\_types-0.3.0-beta-dev.28](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_types-0.3.0-beta-dev.28](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_keystore-0.3.0-beta-dev.23](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.23)

## [holochain\_sqlite-0.3.0-beta-dev.28](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_zome\_types-0.3.0-beta-dev.22](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.22)

## [kitsune\_p2p-0.3.0-beta-dev.27](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_integrity\_types-0.3.0-beta-dev.21](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.21)

## [kitsune\_p2p\_block-0.3.0-beta-dev.15](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.15)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.24](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.24)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.20](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.20)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.18](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.18)

## [holo\_hash-0.3.0-beta-dev.18](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.18)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.18](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.18)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.18](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.18)

## [kitsune\_p2p\_types-0.3.0-beta-dev.18](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.18)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.13](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.13)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.14](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.14)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.12](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_trace-0.3.0-beta-dev.5](crates/holochain_trace/CHANGELOG.md#0.3.0-beta-dev.5)

# 20240110.003625

## [hcterm-0.3.0-beta-dev.6](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_cli-0.3.0-beta-dev.30](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.30)

## [holochain-0.3.0-beta-dev.30](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.30)

## [holochain\_cli\_bundle-0.3.0-beta-dev.28](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.18](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.30](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.30)

## [holochain\_cascade-0.3.0-beta-dev.30](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.30)

## [holochain\_conductor\_api-0.3.0-beta-dev.30](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.30)

## [holochain\_conductor\_services-0.2.0-beta-dev.1](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.1)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.25](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.28](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_websocket-0.3.0-beta-dev.7](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.7)

## [hdk-0.3.0-beta-dev.25](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_state-0.3.0-beta-dev.29](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.29)

## [hdi-0.4.0-beta-dev.21](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.21)

## [holochain\_p2p-0.3.0-beta-dev.29](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.29)

## [hc\_sleuth-0.2.0-beta-dev.0](crates/hc_sleuth/CHANGELOG.md#0.2.0-beta-dev.0)

Initial version

## [hdk\_derive-0.3.0-beta-dev.20](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.20)

## [aitia-0.2.0-beta-dev.0](crates/aitia/CHANGELOG.md#0.2.0-beta-dev.0)

Initial version

## [holochain\_state\_types-0.3.0-beta-dev.27](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_types-0.3.0-beta-dev.27](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_keystore-0.3.0-beta-dev.22](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.22)

## [holochain\_sqlite-0.3.0-beta-dev.27](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_zome\_types-0.3.0-beta-dev.21](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.21)

## [kitsune\_p2p-0.3.0-beta-dev.26](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain\_integrity\_types-0.3.0-beta-dev.20](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.20)

## [kitsune\_p2p\_block-0.3.0-beta-dev.14](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.14)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.23](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.23)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.19](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.19)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.17](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.17)

## [holo\_hash-0.3.0-beta-dev.17](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.17)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.17](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.17)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.17](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.17)

## [kitsune\_p2p\_types-0.3.0-beta-dev.17](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.17)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.12](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.12)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.13](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.13)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.11](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_trace-0.3.0-beta-dev.4](crates/holochain_trace/CHANGELOG.md#0.3.0-beta-dev.4)

# 20231222.142916

## [hcterm-0.3.0-beta-dev.5](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain\_cli-0.3.0-beta-dev.29](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.29)

## [holochain-0.3.0-beta-dev.29](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.29)

- Sys validation will now validate that a DeleteLink points to an action which is a CreateLink through the `link_add_address` of the delete.

## [holochain\_cli\_bundle-0.3.0-beta-dev.27](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.17](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.17)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.29](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.29)

## [holochain\_conductor\_services-0.2.0-beta-dev.0](crates/holochain_conductor_services/CHANGELOG.md#0.2.0-beta-dev.0)

- Conductor services crate created

## [holochain\_cascade-0.3.0-beta-dev.29](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.29)

## [holochain\_conductor\_api-0.3.0-beta-dev.29](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.29)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.24](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.24)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.27](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_websocket-0.3.0-beta-dev.6](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.6)

## [hdk-0.3.0-beta-dev.24](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.24)

## [holochain\_state-0.3.0-beta-dev.28](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.28)

## [hdi-0.4.0-beta-dev.20](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.20)

## [holochain\_p2p-0.3.0-beta-dev.28](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_state\_types-0.3.0-beta-dev.26](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.26)

## [hdk\_derive-0.3.0-beta-dev.19](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain\_types-0.3.0-beta-dev.26](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain\_keystore-0.3.0-beta-dev.21](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.21)

## [holochain\_sqlite-0.3.0-beta-dev.26](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.26)

## [mr\_bundle-0.3.0-beta-dev.3](crates/mr_bundle/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_zome\_types-0.3.0-beta-dev.20](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.20)

## [kitsune\_p2p-0.3.0-beta-dev.25](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_integrity\_types-0.3.0-beta-dev.19](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.19)

## [kitsune\_p2p\_block-0.3.0-beta-dev.13](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.13)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.22](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.22)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.18](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.18)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.16](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.16)

## [holo\_hash-0.3.0-beta-dev.16](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.16)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.16](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.16)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.16](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.16)

## [kitsune\_p2p\_types-0.3.0-beta-dev.16](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.16)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.11](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.11)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.12](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_util-0.3.0-beta-dev.3](crates/holochain_util/CHANGELOG.md#0.3.0-beta-dev.3)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.10](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_trace-0.3.0-beta-dev.3](crates/holochain_trace/CHANGELOG.md#0.3.0-beta-dev.3)

# 20231213.003542

## [hcterm-0.3.0-beta-dev.4](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_cli-0.3.0-beta-dev.28](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain-0.3.0-beta-dev.28](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.28)

- Fix an issue where app validation for StoreRecord ops with a Delete or DeleteLink action were always passed to all zomes. These ops are now only passed to the zome which defined the entry type of the op that is being deleted. [\#3107](https://github.com/holochain/holochain/pull/3107)
- Wasmer bumped from 4.2.2 to 4.2.4 [\#3025](https://github.com/holochain/holochain/pull/3025)
- Compiled wasms are now persisted to the file system so no longer need to be recompiled on subsequent loads [\#3025](https://github.com/holochain/holochain/pull/3025)
- **BREAKING CHANGE** Several changes to the file system [\#3025](https://github.com/holochain/holochain/pull/3025):
  - The environment path in config file is now called `data_root_path`
  - The `data_root_path` is no longer optional so MUST be specified in config
  - Interactive mode is no longer supported, so paths MUST be provided in config
  - The database is in a `databases` subdirectory of the `data_root_path`
  - The keystore now consistently uses a `ks` directory, was previously inconsistent between `ks` and `keystore`
  - The compiled wasm cache now exists and puts artifacts in the `wasm` subdirectory of the `data_root_path`

## [holochain\_cli\_bundle-0.3.0-beta-dev.26](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.16](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.28](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_cascade-0.3.0-beta-dev.28](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_conductor\_api-0.3.0-beta-dev.28](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.28)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.23](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.23)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.26](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.26)

## [hdk-0.3.0-beta-dev.23](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.23)

- **BREAKING CHANGE** Rename `remote_signal` to `send_remote_signal` to match the grammar of other HDK functions. [\#3113](https://github.com/holochain/holochain/pull/3113)

- Remove access to `Timestamp::now()` which comes from `kitsune_p2p_timestamp` and was not supposed to be available in WASM. It would always panic in WASM calls so it should be safe to assume that nobody was actually using this in real apps. If you were trying to and this breaks your hApp then please consider using `sys_time` from the HDK instead which is safe to use for getting the current time.

## [holochain\_state-0.3.0-beta-dev.27](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.27)

## [hdi-0.4.0-beta-dev.19](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.19)

## [holochain\_p2p-0.3.0-beta-dev.27](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_state\_types-0.3.0-beta-dev.25](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.25)

## [hdk\_derive-0.3.0-beta-dev.18](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_types-0.3.0-beta-dev.25](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_keystore-0.3.0-beta-dev.20](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_sqlite-0.3.0-beta-dev.25](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_zome\_types-0.3.0-beta-dev.19](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.19)

## [kitsune\_p2p-0.3.0-beta-dev.24](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.24)

## [holochain\_integrity\_types-0.3.0-beta-dev.18](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.18)

## [kitsune\_p2p\_block-0.3.0-beta-dev.12](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.12)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.21](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.21)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.17](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.17)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.15](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.15)

## [holo\_hash-0.3.0-beta-dev.15](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.15)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.15](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.15)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.15](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.15)

## [kitsune\_p2p\_types-0.3.0-beta-dev.15](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.15)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.11](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.11)

# 20231206.112234

## [hcterm-0.3.0-beta-dev.3](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_cli-0.3.0-beta-dev.27](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain-0.3.0-beta-dev.27](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.27)

- Refactor: Remove shadowing glob re-exports that were shadowing other exports.

- Fix: Countersigning test `lock_chain` which ensures that source chain is locked while in a countersigning session.

- Major refactor of the sys validation workflow to improve reliability and performance:
  
  - Reliability: The workflow will now prioritise validating ops that have their dependencies available locally. As soon as it has finished with those it will trigger app validation before dealing with missing dependencies.
  - Reliability: For ops which have dependencies we aren’t holding locally, the network get will now be retried. This was a cause of undesirable behaviour for validation where a failed get would result in validation for ops with missing dependencies not being retried until new ops arrived. The workflow now retries the get on an interval until it finds dependencies and can proceed with validation.
  - Performance and correctness: A feature which captured and processed ops that were discovered during validation has been removed. This had been added as an attempt to avoid deadlocks within validation but if that happens there’s a bug somewhere else. Sys validation needs to trust that Holochain will correctly manage its current arc and that we will get that data eventually through publishing or gossip. This probably wasn’t doing a lot of harm but it was unnecessary and doing database queries so it should be good to have that gone.
  - Performance: In-memory caching for sys validation dependencies. When we have to wait to validate an op because it has a missing dependency, any other actions required by that op will be held in memory rather than being refetched from the database. This has a fairly small memory footprint because actions are relatively small but saves repeatedly hitting the cascade for the same data if it takes a bit of time to find a dependency on the network.

- **BREAKING* CHANGE*: The `ConductorConfig` has been updated to add a new option for configuring conductor behaviour. This should be compatible with existing conductor config YAML files but if you are creating the struct directly then you will need to include the new field. Currently this just has one setting which controls how fast the sys validation workflow will retry network gets for missing dependencies. It’s likely this option will change in the near future.

## [holochain\_cli\_bundle-0.3.0-beta-dev.25](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.27](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_cascade-0.3.0-beta-dev.27](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_conductor\_api-0.3.0-beta-dev.27](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.27)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.22](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.22)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.25](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.25)

## [hdk-0.3.0-beta-dev.22](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.22)

## [holochain\_state-0.3.0-beta-dev.26](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.26)

- Fix: Maximum one unrestricted cap grant was looked up from the source chain to authorize a remote call. Now all unrestricted cap grants are checked for validity.

## [hdi-0.4.0-beta-dev.18](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.18)

## [holochain\_p2p-0.3.0-beta-dev.26](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain\_state\_types-0.3.0-beta-dev.24](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.24)

## [hdk\_derive-0.3.0-beta-dev.17](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.17)

- Added a macro `#![dna_properties]` which when applied to a struct, exposes a function `try_from_dna_properties()` on that struct

## [holochain\_types-0.3.0-beta-dev.24](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.24)

- **BREAKING CHANGE**: A `DnaManifest` and all its sub-fields will now reject unknown fields when deserialized. This will make it harder to provide an invalid DNA manifest to Holochain without realising. For example, coordinator zomes not appearing in your installed hApp because their field was indented to the wrong place. This is not a breaking change for valid manifests but Holochain will now reject more invalid manifests.

## [holochain\_keystore-0.3.0-beta-dev.19](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain\_sqlite-0.3.0-beta-dev.24](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.24)

## [holochain\_zome\_types-0.3.0-beta-dev.18](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.18)

- **BREAKING CHANGE:** Export error types directly `inline_zome::*` instead of `inline_zome::error::*`.

## [kitsune\_p2p-0.3.0-beta-dev.23](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.23)

- Gossip send failures and target expired events are now logged as warnings rather than errors, and have additional text for clarity. [\#2974](https://github.com/holochain/holochain/pull/2974)

## [holochain\_integrity\_types-0.3.0-beta-dev.17](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.17)

## [holo\_hash-0.3.0-beta-dev.14](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.14)

- **BREAKING CHANGE:** Export error types directly `holo_hash::HoloHashError` instead of path `holo_hash::error::HoloHashError`.

# 20231129.004341

## [hcterm-0.3.0-beta-dev.2](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_cli-0.3.0-beta-dev.26](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain-0.3.0-beta-dev.26](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain\_cli\_bundle-0.3.0-beta-dev.24](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.24)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.26](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain\_cascade-0.3.0-beta-dev.26](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain\_conductor\_api-0.3.0-beta-dev.26](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.26)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.21](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.21)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.24](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.24)

## [hdk-0.3.0-beta-dev.21](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.21)

- Remove types for hash paths (migrated to hdi crate). Add HdkPathExt trait to implement TypedPath functionality that requires hdk. Add TryFromPath trait to implement conversion of Path into Anchor. [\#2980](https://github.com/holochain/holochain/pull/2980)

## [holochain\_state-0.3.0-beta-dev.25](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.25)

## [hdi-0.4.0-beta-dev.17](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.17)

- Migrate types for hash paths from hdk crate and include in prelude: Anchor, Path, Component, TypedPath [\#2980](https://github.com/holochain/holochain/pull/2980)

## [holochain\_p2p-0.3.0-beta-dev.25](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_types-0.3.0-beta-dev.23](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.23)

## [holochain\_sqlite-0.3.0-beta-dev.23](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.23)

# 20231122.004553

## [hcterm-0.3.0-beta-dev.1](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.1)

- Change the license from MIT to Apache-2.0.

## [holochain\_cli-0.3.0-beta-dev.25](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain-0.3.0-beta-dev.25](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.25)

- Fix: In many cases app validation would not be retriggered for ops that failed validation. Previously the app validation workflow had been retriggered only when the number of concurrent ops to be validated (50) was reached. Now the workflow will be retriggered whenever any ops could not be validated.

- Added a new check to system validation to ensure that the `original_entry_address` of an update points to the same entry hash that the original action pointed to. [3023](https://github.com/holochain/holochain/pull/3023)

## [holochain\_cli\_bundle-0.3.0-beta-dev.23](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.23)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.15](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.15)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.25](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_cascade-0.3.0-beta-dev.25](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.25)

- Change licensing from CAL-1.0 to Apache-2.0.

## [holochain\_conductor\_api-0.3.0-beta-dev.25](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.25)

## [holochain\_metrics-0.3.0-beta-dev.7](crates/holochain_metrics/CHANGELOG.md#0.3.0-beta-dev.7)

- Change the license from MIT to Apache-2.0.

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.20](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.23](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.23)

## [holochain\_websocket-0.3.0-beta-dev.5](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.5)

- Change the license from CAL-1.0 to Apache-2.0.

## [hdk-0.3.0-beta-dev.20](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_state-0.3.0-beta-dev.24](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.24)

- Change the license from CAL-1.0 to Apache-2.0.

## [hdi-0.4.0-beta-dev.16](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.16)

- Change the license from Apache-2.0 to CAL-1.0 to match the HDK.

## [holochain\_p2p-0.3.0-beta-dev.24](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.24)

- Change the license from CAL-1.0 to Apache-2.0.

## [holochain\_state\_types-0.3.0-beta-dev.23](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.23)

- Change the license from CAL-1.0 to Apache-2.0.

## [hdk\_derive-0.3.0-beta-dev.16](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_types-0.3.0-beta-dev.22](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.22)

- Change the license from CAL-1.0 to Apache-2.0.

## [holochain\_keystore-0.3.0-beta-dev.18](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.18)

- Change licensing from CAL-1.0 to Apache-2.0.

## [holochain\_sqlite-0.3.0-beta-dev.22](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.22)

## [holochain\_zome\_types-0.3.0-beta-dev.17](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.17)

## [kitsune\_p2p-0.3.0-beta-dev.22](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.22)

- Update to a tx5 version that includes go code that is statically linked for all platform that support it. Windows and Android will remain dynamically linked. [\#2967](https://github.com/holochain/holochain/pull/2967)
- Change the license from Apache-2.0 to CAL-1.0.
- Fixed spammy “Recorded initiate|accept with current round already set” warning. [\#3060](https://github.com/holochain/holochain/pull/3060)

## [holochain\_integrity\_types-0.3.0-beta-dev.16](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_nonce-0.3.0-beta-dev.22](crates/holochain_nonce/CHANGELOG.md#0.3.0-beta-dev.22)

- Change the license from CAL-1.0 to Apache-2.0.

## [kitsune\_p2p\_block-0.3.0-beta-dev.11](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.11)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.20](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.20)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.16](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.16)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.14](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.14)

## [holo\_hash-0.3.0-beta-dev.13](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_secure\_primitive-0.3.0-beta-dev.21](crates/holochain_secure_primitive/CHANGELOG.md#0.3.0-beta-dev.21)

- Change the license from CAL-1.0 to Apache-2.0.

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.14](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.14)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.14](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.14)

## [kitsune\_p2p\_types-0.3.0-beta-dev.14](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.14)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.10](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.10)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.10](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.10)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.9](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_trace-0.3.0-beta-dev.2](crates/holochain_trace/CHANGELOG.md#0.3.0-beta-dev.2)

- Change the license from MIT to Apache-2.0.

# 20231115.003452

## [hcterm-0.3.0-beta-dev.0](crates/hcterm/CHANGELOG.md#0.3.0-beta-dev.0)

## [holochain\_cli-0.3.0-beta-dev.24](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.24)

## [holochain-0.3.0-beta-dev.24](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.24)

## [holochain\_cli\_bundle-0.3.0-beta-dev.22](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.22)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.14](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.14)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.24](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.24)

## [holochain\_cascade-0.3.0-beta-dev.24](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.24)

## [holochain\_conductor\_api-0.3.0-beta-dev.24](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.24)

- Test: Add tests to App and Admin API to prevent unnoticed changes in serialization from breaking these interfaces.

## [holochain\_metrics-0.3.0-beta-dev.6](crates/holochain_metrics/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.19](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.22](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.22)

## [hdk-0.3.0-beta-dev.19](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain\_state-0.3.0-beta-dev.23](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.23)

## [hdi-0.4.0-beta-dev.15](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.15)

## [holochain\_p2p-0.3.0-beta-dev.23](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.23)

## [holochain\_state\_types-0.3.0-beta-dev.22](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.22)

## [hdk\_derive-0.3.0-beta-dev.15](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.15)

## [holochain\_types-0.3.0-beta-dev.21](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.21)

## [holochain\_keystore-0.3.0-beta-dev.17](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.17)

## [holochain\_sqlite-0.3.0-beta-dev.21](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.21)

## [holochain\_zome\_types-0.3.0-beta-dev.16](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.16)

## [kitsune\_p2p-0.3.0-beta-dev.21](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.21)

- There were some places where parsing an invalid URL would crash kitsune. This is now fixed. [\#2689](https://github.com/holochain/holochain/pull/2689)

## [holochain\_integrity\_types-0.3.0-beta-dev.15](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.15)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.19](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.19)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.15](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.15)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.13](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.13)

## [holo\_hash-0.3.0-beta-dev.12](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.12)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.13](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.13)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.13](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.13)

## [kitsune\_p2p\_types-0.3.0-beta-dev.13](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.13)

# 20231101.003619

## [hcterm-0.2.0](crates/hcterm/CHANGELOG.md#0.2.0)

## [holochain\_cli-0.3.0-beta-dev.23](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.23)

## [holochain-0.3.0-beta-dev.23](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.23)

## [holochain\_cli\_bundle-0.3.0-beta-dev.21](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.21)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.13](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.23](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.23)

## [holochain\_cascade-0.3.0-beta-dev.23](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.23)

## [holochain\_conductor\_api-0.3.0-beta-dev.23](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.23)

## [holochain\_metrics-0.3.0-beta-dev.5](crates/holochain_metrics/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.18](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.21](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.21)

## [hdk-0.3.0-beta-dev.18](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_state-0.3.0-beta-dev.22](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.22)

## [hdi-0.4.0-beta-dev.14](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.14)

## [holochain\_p2p-0.3.0-beta-dev.22](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.22)

## [holochain\_state\_types-0.3.0-beta-dev.21](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.21)

## [hdk\_derive-0.3.0-beta-dev.14](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.14)

## [holochain\_types-0.3.0-beta-dev.20](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_keystore-0.3.0-beta-dev.16](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_sqlite-0.3.0-beta-dev.20](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_zome\_types-0.3.0-beta-dev.15](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.15)

## [kitsune\_p2p-0.3.0-beta-dev.20](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.20)

- Augment network stats with holochain agent info correlation [\#2953](https://github.com/holochain/holochain/pull/2953)
- Adjust bootstrap max\_delay from 60 minutes -\> 5 minutes [\#2948](https://github.com/holochain/holochain/pull/2948)

## [holochain\_integrity\_types-0.3.0-beta-dev.14](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.14)

## [holochain\_nonce-0.3.0-beta-dev.21](crates/holochain_nonce/CHANGELOG.md#0.3.0-beta-dev.21)

## [kitsune\_p2p\_block-0.3.0-beta-dev.10](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.10)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.18](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.18)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.14](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.14)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.12](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.12)

## [holo\_hash-0.3.0-beta-dev.11](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.11)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.12](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.12)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.12](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.12)

## [kitsune\_p2p\_types-0.3.0-beta-dev.12](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.12)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.9](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.9)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.9](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.9)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.8](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.8)

## [kitsune\_p2p\_timestamp-0.3.0-beta-dev.5](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.3.0-beta-dev.5)

# 20231018.005225

- Optimize release build profile to minimize size

## [holochain\_cli-0.3.0-beta-dev.22](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.22)

## [holochain-0.3.0-beta-dev.22](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.22)

- Fix an issue where enough validation receipts being received would not prevent the publish workflow from continuing to run. This was a terrible waste of data and compute and would build up over time as Holochain is used. [2931](https://github.com/holochain/holochain/pull/2931)
- Improve log output for op publishing to accurately reflect the number of ops to be published. The number published which is logged later is accurate and it was confusing to see more ops published than were supposed to be. [2922](https://github.com/holochain/holochain/pull/2922)
- Fix an issue which prevented the publish loop for a cell from suspending if there was either 1. publish activity pending for other cells or 2. enough validation receipts received. [2922](https://github.com/holochain/holochain/pull/2922)

## [holochain\_cli\_bundle-0.3.0-beta-dev.20](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.22](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.22)

## [holochain\_cascade-0.3.0-beta-dev.22](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.22)

## [holochain\_conductor\_api-0.3.0-beta-dev.22](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.22)

## [holochain\_metrics-0.3.0-beta-dev.4](crates/holochain_metrics/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.20](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_state-0.3.0-beta-dev.21](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.21)

## [holochain\_p2p-0.3.0-beta-dev.21](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.21)

## [holochain\_types-0.3.0-beta-dev.19](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain\_sqlite-0.3.0-beta-dev.19](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.19)

## [kitsune\_p2p-0.3.0-beta-dev.19](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.19)

# 20231011.004956

## [holochain\_cli-0.3.0-beta-dev.21](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.21)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.21](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.21)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.12](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_cli\_bundle-0.3.0-beta-dev.19](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain-0.3.0-beta-dev.21](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.21)

- Fix an issue where receiving incoming ops can accidentally filter out some DHT data until Holochain is restarted. The state management for in-flight DHT ops is now guaranteed by a `Drop` implementation which will clean up state when the `incoming_dht_ops_workflow` finishes. [2913](https://github.com/holochain/holochain/pull/2913)
- Performance improvement when sending validation receipts. When a batch of DHT ops is being processed and an author is unreachable it will no longer spend time trying to send more receipts to that author in serial and instead it sends receipts as a single batch per author. [2848](https://github.com/holochain/holochain/pull/2848)
- Resilience improvement with handling keystore errors in the validation receipt workflow. Previously, all errors caused the workflow to restart from the beginning. This was good for transient errors such as the keystore being unavailable but it also meant that a single validation receipt failing to be signed (e.g. due to a local agent key being removed from the keystore) would prevent any more validation receipts being sent by that conductor. [2848](https://github.com/holochain/holochain/pull/2848)
- **BREAKING CHANGE** Addressed an outstanding technical debt item to make the validation receipt workflow send a network notification (fire and forget) rather than waiting for a response. When the validation receipt workflow was written this functionality wasn’t available but now that it is, sending validation receipts can be sped up by not waiting for a peer to respond. The format has also been changed from sending one receipt at a time to sending batches so it was not possible to maintain backwards compatibility here. [2848](https://github.com/holochain/holochain/pull/2848)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.17](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.17)

## [holochain\_conductor\_api-0.3.0-beta-dev.21](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.21)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.19](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain\_cascade-0.3.0-beta-dev.21](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.21)

## [holochain\_state-0.3.0-beta-dev.20](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_state\_types-0.3.0-beta-dev.20](crates/holochain_state_types/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_p2p-0.3.0-beta-dev.20](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.20)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.11](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.11)

## [holochain\_types-0.3.0-beta-dev.18](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_sqlite-0.3.0-beta-dev.18](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.18)

## [kitsune\_p2p-0.3.0-beta-dev.18](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.18)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.11](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.11)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.11](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.11)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.13](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.13)

## [kitsune\_p2p\_bootstrap\_client-0.3.0-beta-dev.17](crates/kitsune_p2p_bootstrap_client/CHANGELOG.md#0.3.0-beta-dev.17)

- Extracted bootstrap client crate from `kitsune_p2p` to allow re-use.

## [holochain\_keystore-0.3.0-beta-dev.15](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.15)

## [kitsune\_p2p\_types-0.3.0-beta-dev.11](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.11)

## [mr\_bundle-0.3.0-beta-dev.2](crates/mr_bundle/CHANGELOG.md#0.3.0-beta-dev.2)

## [hdk-0.3.0-beta-dev.17](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.17)

## [holochain\_zome\_types-0.3.0-beta-dev.14](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.14)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.8](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.8)

## [kitsune\_p2p\_block-0.3.0-beta-dev.9](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.9)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.8](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_nonce-0.3.0-beta-dev.20](crates/holochain_nonce/CHANGELOG.md#0.3.0-beta-dev.20)

## [hdi-0.4.0-beta-dev.13](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.13)

## [hdk\_derive-0.3.0-beta-dev.13](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_integrity\_types-0.3.0-beta-dev.13](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_secure\_primitive-0.3.0-beta-dev.20](crates/holochain_secure_primitive/CHANGELOG.md#0.3.0-beta-dev.20)

## [holo\_hash-0.3.0-beta-dev.10](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.10)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.7](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.7)

## [kitsune\_p2p\_timestamp-0.3.0-beta-dev.4](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_util-0.3.0-beta-dev.2](crates/holochain_util/CHANGELOG.md#0.3.0-beta-dev.2)

# 20231004.005318

## [holochain\_cli-0.3.0-beta-dev.20](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.20](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.11](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_cli\_bundle-0.3.0-beta-dev.18](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain-0.3.0-beta-dev.20](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_websocket-0.3.0-beta-dev.4](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.16](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_conductor\_api-0.3.0-beta-dev.20](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.18](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_cascade-0.3.0-beta-dev.20](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.20)

## [holochain\_state-0.3.0-beta-dev.19](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain\_p2p-0.3.0-beta-dev.19](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.19)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.10](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.10)

## [holochain\_types-0.3.0-beta-dev.17](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.17)

## [holochain\_sqlite-0.3.0-beta-dev.17](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.17)

## [kitsune\_p2p-0.3.0-beta-dev.17](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.17)

- Add additional configuration options to network\_tuning for setting the allowed ephemeral port range for tx5 connections: tx5\_min\_ephemeral\_udp\_port and tx5\_max\_ephemeral\_udp\_port

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.10](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.10)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.10](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.10)

## [kitsune\_p2p\_mdns-0.3.0-beta-dev.1](crates/kitsune_p2p_mdns/CHANGELOG.md#0.3.0-beta-dev.1)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.12](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_keystore-0.3.0-beta-dev.14](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.14)

## [kitsune\_p2p\_types-0.3.0-beta-dev.10](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.10)

## [mr\_bundle-0.3.0-beta-dev.1](crates/mr_bundle/CHANGELOG.md#0.3.0-beta-dev.1)

## [hdk-0.3.0-beta-dev.16](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_zome\_types-0.3.0-beta-dev.13](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.13)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.7](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.7)

## [kitsune\_p2p\_block-0.3.0-beta-dev.8](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.8)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.7](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.7)

## [hdi-0.4.0-beta-dev.12](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.12)

## [hdk\_derive-0.3.0-beta-dev.12](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_integrity\_types-0.3.0-beta-dev.12](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.12)

## [holo\_hash-0.3.0-beta-dev.9](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.9)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.6](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.6)

## [kitsune\_p2p\_timestamp-0.3.0-beta-dev.3](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_util-0.3.0-beta-dev.1](crates/holochain_util/CHANGELOG.md#0.3.0-beta-dev.1)

## [fixt-0.3.0-beta-dev.0](crates/fixt/CHANGELOG.md#0.3.0-beta-dev.0)

# 20230927.003337

## [holochain\_cli-0.3.0-beta-dev.19](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.19](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain\_cli\_bundle-0.3.0-beta-dev.17](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.17)

## [holochain-0.3.0-beta-dev.19](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.19)

- Fix: App interfaces are persisted when shutting down conductor. After restart, app interfaces without connected receiver websocket had signal emission fail altogether. Send errors are only logged now instead.

## [holochain\_conductor\_api-0.3.0-beta-dev.19](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.17](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.17)

## [holochain\_cascade-0.3.0-beta-dev.19](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.19)

## [holochain\_state-0.3.0-beta-dev.18](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_p2p-0.3.0-beta-dev.18](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_types-0.3.0-beta-dev.16](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_sqlite-0.3.0-beta-dev.16](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.16)

## [kitsune\_p2p-0.3.0-beta-dev.16](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.16)

# 20230920.004520

## [holochain\_cli-0.3.0-beta-dev.18](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.18](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.10](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_cli\_bundle-0.3.0-beta-dev.16](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain-0.3.0-beta-dev.18](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.15](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.15)

## [holochain\_conductor\_api-0.3.0-beta-dev.18](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.16](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_cascade-0.3.0-beta-dev.18](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.18)

## [holochain\_state-0.3.0-beta-dev.17](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.17)

## [holochain\_p2p-0.3.0-beta-dev.17](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.17)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.9](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.9)

## [holochain\_types-0.3.0-beta-dev.15](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.15)

## [holochain\_sqlite-0.3.0-beta-dev.15](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.15)

## [kitsune\_p2p-0.3.0-beta-dev.15](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.15)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.9](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.9)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.9](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.9)

## [kitsune\_p2p\_mdns-0.3.0-beta-dev.0](crates/kitsune_p2p_mdns/CHANGELOG.md#0.3.0-beta-dev.0)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.11](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_keystore-0.3.0-beta-dev.13](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.13)

## [kitsune\_p2p\_types-0.3.0-beta-dev.9](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.9)

## [hdk-0.3.0-beta-dev.15](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.15)

## [holochain\_zome\_types-0.3.0-beta-dev.12](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.12)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.6](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.6)

## [kitsune\_p2p\_block-0.3.0-beta-dev.7](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.7)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.6](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.6)

## [hdi-0.4.0-beta-dev.11](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.11)

## [hdk\_derive-0.3.0-beta-dev.11](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_integrity\_types-0.3.0-beta-dev.11](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.11)

## [kitsune\_p2p\_timestamp-0.3.0-beta-dev.2](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.3.0-beta-dev.2)

## [holo\_hash-0.3.0-beta-dev.8](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.8)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.5](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.5)

# 20230913.003318

## [holochain\_cli-0.3.0-beta-dev.17](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.17)

- Adds `chc` feature which is recommended if you want to work with a Holochain instance that is built with its `chc` feature. If you are not using CHC you can safely ignore this feature.

## [holochain\_cli\_sandbox-0.3.0-beta-dev.17](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.17)

- `hc sandbox generate` and `hc sandbox run` now exit when the conductor(s) failed to spawn. previously it would wait for the user to cancel manually. [\#2747](https://github.com/holochain/holochain/pull/2747)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.9](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_cli\_bundle-0.3.0-beta-dev.15](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.15)

## [holochain-0.3.0-beta-dev.17](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.17)

- Change `GenesisFailed` error to include `CellId` so that genesis failures can be correlated with the cells that failed. [2616](https://github.com/holochain/holochain/pull/2616)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.14](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.14)

## [holochain\_conductor\_api-0.3.0-beta-dev.17](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.17)

Adds `ignore_genesis_failure` field to InstallApp arguments. The default is `false`, and can only use this with the CHC feature. [2612](https://github.com/holochain/holochain/pull/2612)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.15](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.15)

## [holochain\_cascade-0.3.0-beta-dev.17](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.17)

## [holochain\_state-0.3.0-beta-dev.16](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_p2p-0.3.0-beta-dev.16](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.16)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.8](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.8)

## [holochain\_types-0.3.0-beta-dev.14](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.14)

## [holochain\_sqlite-0.3.0-beta-dev.14](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.14)

## [kitsune\_p2p-0.3.0-beta-dev.14](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.14)

- Resolves several cases where the meta net task would not stop on fatal errors and would not correctly handle other errors [\#2762](https://github.com/holochain/holochain/pull/2762)
- Resolves an issue where a `FetchOp` could skip processing op hashes if getting a topology for the space from the host failed [\#2737](https://github.com/holochain/holochain/pull/2737)
- Adds a warning log if incoming op data pushes are dropped due to a hashing failure on the host [\#2737](https://github.com/holochain/holochain/pull/2737)
- Fixes an issue where sending an unexpected request payload would cause the process to crash [\#2737](https://github.com/holochain/holochain/pull/2737)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.8](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.8)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.8](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.8)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.10](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_keystore-0.3.0-beta-dev.12](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.12)

## [kitsune\_p2p\_types-0.3.0-beta-dev.8](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.8)

## [mr\_bundle-0.3.0-beta-dev.0](crates/mr_bundle/CHANGELOG.md#0.3.0-beta-dev.0)

## [hdk-0.3.0-beta-dev.14](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.14)

## [holochain\_zome\_types-0.3.0-beta-dev.11](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.11)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.5](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.5)

## [kitsune\_p2p\_block-0.3.0-beta-dev.6](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.6)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.5](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.5)

## [hdi-0.4.0-beta-dev.10](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.10)

## [hdk\_derive-0.3.0-beta-dev.10](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_integrity\_types-0.3.0-beta-dev.10](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.10)

## [kitsune\_p2p\_timestamp-0.3.0-beta-dev.1](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.3.0-beta-dev.1)

## [holo\_hash-0.3.0-beta-dev.7](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.7)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.4](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_util-0.3.0-beta-dev.0](crates/holochain_util/CHANGELOG.md#0.3.0-beta-dev.0)

# 20230830.003423

- Updating the default version of Holochain 0.1 to be 0.1.6 and bumping Lair to 0.3.0. This is a maintenance release that resolves [PR\#2712](https://github.com/holochain/holochain/pull/2712) an issue with serde serialisation that was leading to the error `"invalid type: map, expected variant identifier"`. There were also some updated dependencies of the Lair keystore that weren’t building on Rust 1.66.1 which is the reason for bumping the Lair keystore version. Please run `nix flake update` to take this change and update your HDI/HDK versions.

## [holochain\_cli-0.3.0-beta-dev.16](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.16](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.8](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.8)

- Adds function `new()` to `HcRunLocalServices` allowing consumption of `hc_run_local_services` as a lib [\#2705](https://github.com/holochain/holochain/pull/2705)

## [holochain\_cli\_bundle-0.3.0-beta-dev.14](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.14)

- Export packing, unpacking & utility functions of `mr_bundle` in lib exports [\#2705](https://github.com/holochain/holochain/pull/2705)

## [holochain-0.3.0-beta-dev.16](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_conductor\_api-0.3.0-beta-dev.16](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.14](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.14)

## [holochain\_cascade-0.3.0-beta-dev.16](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.16)

## [holochain\_state-0.3.0-beta-dev.15](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.15)

## [holochain\_p2p-0.3.0-beta-dev.15](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.15)

## [kitsune\_p2p-0.3.0-beta-dev.13](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.13)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.9](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.9)

# 20230823.003418

## [holochain\_cli-0.3.0-beta-dev.15](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.15)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.15](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.15)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.7](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain\_cli\_bundle-0.3.0-beta-dev.13](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain-0.3.0-beta-dev.15](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.15)

- **BREAKING CHANGE** updating the project lock file to use the latest version of `serde` at `1.0.185` has changed how enums get serialized and as a knock on effect it has changed some hashes. This will make databases from previous versions incompatible with the next version of Holochain.

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.13](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_conductor\_api-0.3.0-beta-dev.15](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.15)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.13](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_cascade-0.3.0-beta-dev.15](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.15)

## [holochain\_state-0.3.0-beta-dev.14](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.14)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.7](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.7)

## [holochain\_p2p-0.3.0-beta-dev.14](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.14)

## [kitsune\_p2p-0.3.0-beta-dev.12](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.12)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.7](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.7)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.7](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.7)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.8](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_types-0.3.0-beta-dev.13](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_sqlite-0.3.0-beta-dev.13](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_keystore-0.3.0-beta-dev.11](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.11)

## [kitsune\_p2p\_types-0.3.0-beta-dev.7](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.7)

## [hdk-0.3.0-beta-dev.13](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_zome\_types-0.3.0-beta-dev.10](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.10)

## [hdi-0.4.0-beta-dev.9](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.9)

## [hdk\_derive-0.3.0-beta-dev.9](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_integrity\_types-0.3.0-beta-dev.9](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.9)

# 20230816.003329

## [holochain\_cli-0.3.0-beta-dev.14](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.14)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.14](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.14)

## [holochain-0.3.0-beta-dev.14](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.14)

## [holochain\_conductor\_api-0.3.0-beta-dev.14](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.14)

## [holochain\_cascade-0.3.0-beta-dev.14](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.14)

## [holochain\_state-0.3.0-beta-dev.13](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_p2p-0.3.0-beta-dev.13](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.13)

## [kitsune\_p2p-0.3.0-beta-dev.11](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.11)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.7](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.7)

- Fix an issue with merging fetch contexts where merging an item with a context with an item that did not could result in the removal of the context.
- Fix an issue where duplicate fetch sources would be permitted for a single item.

# 20230809.004243

## [holochain\_cli-0.3.0-beta-dev.13](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.13](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.6](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_cli\_bundle-0.3.0-beta-dev.12](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain-0.3.0-beta-dev.13](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.12](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_metrics-0.3.0-beta-dev.3](crates/holochain_metrics/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_conductor\_api-0.3.0-beta-dev.13](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.12](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_cascade-0.3.0-beta-dev.13](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.13)

## [holochain\_state-0.3.0-beta-dev.12](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.12)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.6](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.6)

## [holochain\_p2p-0.3.0-beta-dev.12](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.12)

## [kitsune\_p2p-0.3.0-beta-dev.10](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.10)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.6](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.6)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.6](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.6)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.6](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_types-0.3.0-beta-dev.12](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_sqlite-0.3.0-beta-dev.12](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_keystore-0.3.0-beta-dev.10](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.10)

## [kitsune\_p2p\_types-0.3.0-beta-dev.6](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.6)

## [hdk-0.3.0-beta-dev.12](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_zome\_types-0.3.0-beta-dev.9](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.9)

## [kitsune\_p2p\_block-0.3.0-beta-dev.5](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.5)

## [hdi-0.4.0-beta-dev.8](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.8)

## [hdk\_derive-0.3.0-beta-dev.8](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_integrity\_types-0.3.0-beta-dev.8](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.8)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.4](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.4)

## [kitsune\_p2p\_timestamp-0.3.0-beta-dev.0](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.3.0-beta-dev.0)

# 20230802.003955

## [holochain\_cli-0.3.0-beta-dev.12](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.12](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_cli\_bundle-0.3.0-beta-dev.11](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain-0.3.0-beta-dev.12](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.11](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_metrics-0.3.0-beta-dev.2](crates/holochain_metrics/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_conductor\_api-0.3.0-beta-dev.12](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.11](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_cascade-0.3.0-beta-dev.12](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.12)

## [holochain\_state-0.3.0-beta-dev.11](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_p2p-0.3.0-beta-dev.11](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_types-0.3.0-beta-dev.11](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_sqlite-0.3.0-beta-dev.11](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.11)

## [kitsune\_p2p-0.3.0-beta-dev.9](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.9)

## [hdk-0.3.0-beta-dev.11](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.11)

# 20230726.004038

## [holochain\_cli-0.3.0-beta-dev.11](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.11](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_cli\_bundle-0.3.0-beta-dev.10](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain-0.3.0-beta-dev.11](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.11)

- Improves error messages when validation fails with an InvalidCommit error
- Fixed bug where if signature verification fails due to the lair service being unavailable, validation could fail. Now, that failure is treated as a normal error, so validation cannot proceed. [\#2604](https://github.com/holochain/holochain/pull/2604)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.10](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_conductor\_api-0.3.0-beta-dev.11](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.10](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_cascade-0.3.0-beta-dev.11](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.11)

## [holochain\_state-0.3.0-beta-dev.10](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.10)

- fix: in a scenario where two agents create a cell from the same DNA in the same conductor, cap grant lookup for zome calls succeeded erroneously for any calling agent. The cap grant author was not taken into consideration for the lookup, only the cap secret or the unrestricted cap entry. Fixed by filtering the lookup by cap grant author.

## [holochain\_p2p-0.3.0-beta-dev.10](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_types-0.3.0-beta-dev.10](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.10)

- In the CloneOnly provisioning strategy, `installed_hash` is no longer required (it’s now optional). [\#2600](https://github.com/holochain/holochain/pull/2600)

## [holochain\_sqlite-0.3.0-beta-dev.10](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_keystore-0.3.0-beta-dev.9](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.9)

## [hdk-0.3.0-beta-dev.10](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.10)

- **BREAKING CHANGE** `get_links` no longer takes `base`, `link_type` and `link_tag` as separate inputs and now takes `GetLinksInput` instead. This can be built using a `GetLinksInputBuilder`. Links can then be filtered by `author` and created timestamp `after` and `before`. This change has been made both to make the `get_links` function consistent with what you see if you use `HDK.with`, which is always supposed to be the case, and also to increase the options for filtering getting links.

## [holochain\_zome\_types-0.3.0-beta-dev.8](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.8)

- Added the `base` field to the `Link` struct for easy access after a `get_links` call.

## [hdi-0.4.0-beta-dev.7](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.7)

## [hdk\_derive-0.3.0-beta-dev.7](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain\_integrity\_types-0.3.0-beta-dev.7](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.7)

## [holo\_hash-0.3.0-beta-dev.6](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.6)

# 20230719.011122

## [holochain\_cli-0.3.0-beta-dev.10](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.10](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_cli\_bundle-0.3.0-beta-dev.9](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain-0.3.0-beta-dev.10](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.10)

Adds experimental Chain Head Coordinator feature, allowing multiple machines to share the same source chain. Holochain must be built with the `chc` feature flag (disabled by default).

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.9](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_conductor\_api-0.3.0-beta-dev.10](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.9](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_cascade-0.3.0-beta-dev.10](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.10)

## [holochain\_state-0.3.0-beta-dev.9](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_p2p-0.3.0-beta-dev.9](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_types-0.3.0-beta-dev.9](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_sqlite-0.3.0-beta-dev.9](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.9)

## [kitsune\_p2p-0.3.0-beta-dev.8](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_keystore-0.3.0-beta-dev.8](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.8)

## [hdk-0.3.0-beta-dev.9](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_zome\_types-0.3.0-beta-dev.7](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.7)

## [hdi-0.4.0-beta-dev.6](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.6)

## [hdk\_derive-0.3.0-beta-dev.6](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_integrity\_types-0.3.0-beta-dev.6](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.6)

## [holo\_hash-0.3.0-beta-dev.5](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.5)

# 20230712.004839

## [holochain\_cli-0.3.0-beta-dev.9](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.9](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_cli\_bundle-0.3.0-beta-dev.8](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain-0.3.0-beta-dev.9](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.8](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_conductor\_api-0.3.0-beta-dev.9](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.8](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_cascade-0.3.0-beta-dev.9](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.9)

## [holochain\_state-0.3.0-beta-dev.8](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_p2p-0.3.0-beta-dev.8](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_types-0.3.0-beta-dev.8](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_sqlite-0.3.0-beta-dev.8](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.8)

## [hdk-0.3.0-beta-dev.8](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.8)

# 20230705.005229

## [holochain\_cli-0.3.0-beta-dev.8](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.8](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_cli\_bundle-0.3.0-beta-dev.7](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain-0.3.0-beta-dev.8](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.7](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain\_conductor\_api-0.3.0-beta-dev.8](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.7](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain\_cascade-0.3.0-beta-dev.8](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.8)

## [holochain\_state-0.3.0-beta-dev.7](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain\_p2p-0.3.0-beta-dev.7](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain\_types-0.3.0-beta-dev.7](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain\_sqlite-0.3.0-beta-dev.7](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.7)

## [kitsune\_p2p-0.3.0-beta-dev.7](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain\_keystore-0.3.0-beta-dev.7](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.7)

## [hdk-0.3.0-beta-dev.7](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.7)

- Add String<TryInto> for Path for easy conversion of Path to string representation

## [holochain\_zome\_types-0.3.0-beta-dev.6](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.6)

# 20230703.184956

## [holochain\_cli-0.3.0-beta-dev.7](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.7](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.5](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain\_cli\_bundle-0.3.0-beta-dev.6](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain-0.3.0-beta-dev.7](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.7)

- Fixes race condition which caused network instability. Newly joined nodes can get temporarily blocked by other nodes, causing connections to be repeatedly dropped. [\#2534](https://github.com/holochain/holochain/pull/2534)

## [holochain\_websocket-0.3.0-beta-dev.3](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.6](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_conductor\_api-0.3.0-beta-dev.7](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.6](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_cascade-0.3.0-beta-dev.7](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.7)

## [holochain\_state-0.3.0-beta-dev.6](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_p2p-0.3.0-beta-dev.6](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.6)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.5](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.5)

## [holochain\_types-0.3.0-beta-dev.6](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_sqlite-0.3.0-beta-dev.6](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.6)

## [kitsune\_p2p-0.3.0-beta-dev.6](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.6)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.5](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.5)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.5](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.5)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.5](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain\_keystore-0.3.0-beta-dev.6](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.6)

## [kitsune\_p2p\_types-0.3.0-beta-dev.5](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.5)

## [hdk-0.3.0-beta-dev.6](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_zome\_types-0.3.0-beta-dev.5](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.5)

## [kitsune\_p2p\_block-0.3.0-beta-dev.4](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.4)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.4](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.4)

## [hdi-0.4.0-beta-dev.5](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.5)

## [hdk\_derive-0.3.0-beta-dev.5](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain\_integrity\_types-0.3.0-beta-dev.5](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.5)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.3](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.3)

## [holo\_hash-0.3.0-beta-dev.4](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.4)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.3](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.3)

# 20230628.004801

## [holochain\_cli-0.3.0-beta-dev.6](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.6](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.4](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_cli\_bundle-0.3.0-beta-dev.5](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain-0.3.0-beta-dev.6](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_websocket-0.3.0-beta-dev.2](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_conductor\_api-0.3.0-beta-dev.6](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.5](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain\_cascade-0.3.0-beta-dev.6](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.6)

## [holochain\_state-0.3.0-beta-dev.5](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain\_p2p-0.3.0-beta-dev.5](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.5)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.4](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.4)

## [holochain\_types-0.3.0-beta-dev.5](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain\_sqlite-0.3.0-beta-dev.5](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.5)

## [kitsune\_p2p-0.3.0-beta-dev.5](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.5)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.4](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.4)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.4](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.4)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.4](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_keystore-0.3.0-beta-dev.5](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.5)

## [kitsune\_p2p\_types-0.3.0-beta-dev.4](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.4)

# 20230621.004233

## [holochain\_cli-0.3.0-beta-dev.5](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.5](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain\_cli\_bundle-0.3.0-beta-dev.4](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain-0.3.0-beta-dev.5](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.5)

- **BREAKING CHANGE**: The DhtOp validation rules have been significantly expanded upon, and some logic around what ops are produced when has been altered. Your existing app may experience rejected ops due to these more strict rules.

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.5](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain\_conductor\_api-0.3.0-beta-dev.5](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.4](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_cascade-0.3.0-beta-dev.5](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.5)

## [holochain\_state-0.3.0-beta-dev.4](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_p2p-0.3.0-beta-dev.4](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_types-0.3.0-beta-dev.4](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.4)

- **BREAKING CHANGE**: `DhtOp` now uses a `RecordEntry` instead of `Option<Box<Entry>>` to denote the reason why an Entry was not included, if there is no entry included. You can get an `Option<Entry>` via `RecordEntry::as_option()` or `RecordEntry::into_option()`. `Op` and `FlatOp` (used for validation) are unchanged.

## [holochain\_sqlite-0.3.0-beta-dev.4](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.4)

## [kitsune\_p2p-0.3.0-beta-dev.4](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_keystore-0.3.0-beta-dev.4](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.4)

## [hdk-0.3.0-beta-dev.5](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.5)

- New v2 of dna info returns full modifiers not just properties. Removed from genesis self check in favour of hdk call. [\#2366](https://github.com/holochain/holochain/pull/2366).

## [holochain\_zome\_types-0.3.0-beta-dev.4](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.4)

## [hdi-0.4.0-beta-dev.4](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.4)

## [hdk\_derive-0.3.0-beta-dev.4](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_integrity\_types-0.3.0-beta-dev.4](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.4)

# 20230614.004108

## [holochain\_cli-0.3.0-beta-dev.4](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.4](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.3](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_cli\_bundle-0.3.0-beta-dev.3](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain-0.3.0-beta-dev.4](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_websocket-0.3.0-beta-dev.1](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.4](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_conductor\_api-0.3.0-beta-dev.4](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.3](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_cascade-0.3.0-beta-dev.4](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_state-0.3.0-beta-dev.3](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_p2p-0.3.0-beta-dev.3](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.3)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.3](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.3)

## [holochain\_types-0.3.0-beta-dev.3](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_sqlite-0.3.0-beta-dev.3](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.3)

## [kitsune\_p2p-0.3.0-beta-dev.3](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.3)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.3](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.3)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.3](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.3)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.3](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_keystore-0.3.0-beta-dev.3](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.3)

## [kitsune\_p2p\_types-0.3.0-beta-dev.3](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.3)

## [hdk-0.3.0-beta-dev.4](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.4)

## [holochain\_zome\_types-0.3.0-beta-dev.3](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.3)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.2](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.2)

## [kitsune\_p2p\_block-0.3.0-beta-dev.3](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.3)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.3](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.3)

## [hdi-0.4.0-beta-dev.3](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.3)

## [hdk\_derive-0.3.0-beta-dev.3](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_integrity\_types-0.3.0-beta-dev.3](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.3)

## [holo\_hash-0.3.0-beta-dev.3](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.3)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.2](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_trace-0.3.0-beta-dev.1](crates/holochain_trace/CHANGELOG.md#0.3.0-beta-dev.1)

# 20230607.004739

## [holochain\_cli-0.3.0-beta-dev.3](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.3](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.2](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_cli\_bundle-0.3.0-beta-dev.2](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain-0.3.0-beta-dev.3](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_websocket-0.3.0-beta-dev.0](crates/holochain_websocket/CHANGELOG.md#0.3.0-beta-dev.0)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.3](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_conductor\_api-0.3.0-beta-dev.3](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.2](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_cascade-0.3.0-beta-dev.3](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_state-0.3.0-beta-dev.2](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_p2p-0.3.0-beta-dev.2](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.2)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.2](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.2)

## [holochain\_types-0.3.0-beta-dev.2](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_sqlite-0.3.0-beta-dev.2](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.2)

## [kitsune\_p2p-0.3.0-beta-dev.2](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.2)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.2](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.2)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.2](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.2)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.2](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_keystore-0.3.0-beta-dev.2](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.2)

## [kitsune\_p2p\_types-0.3.0-beta-dev.2](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.2)

## [hdk-0.3.0-beta-dev.3](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.3)

## [holochain\_zome\_types-0.3.0-beta-dev.2](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.2)

## [kitsune\_p2p\_dht-0.3.0-beta-dev.1](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.1)

## [kitsune\_p2p\_block-0.3.0-beta-dev.2](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.2)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.2](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.2)

## [hdi-0.4.0-beta-dev.2](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.2)

## [hdk\_derive-0.3.0-beta-dev.2](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_integrity\_types-0.3.0-beta-dev.2](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.2)

## [holo\_hash-0.3.0-beta-dev.2](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.2)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.1](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_trace-0.3.0-beta-dev.0](crates/holochain_trace/CHANGELOG.md#0.3.0-beta-dev.0)

# 20230531.004233

## [holochain\_cli-0.3.0-beta-dev.2](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.2](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.1](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_cli\_bundle-0.3.0-beta-dev.1](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain-0.3.0-beta-dev.2](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.2](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_conductor\_api-0.3.0-beta-dev.2](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.1](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_cascade-0.3.0-beta-dev.2](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.2)

## [holochain\_state-0.3.0-beta-dev.1](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_p2p-0.3.0-beta-dev.1](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.1)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.1](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.1)

## [holochain\_types-0.3.0-beta-dev.1](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_sqlite-0.3.0-beta-dev.1](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.1)

## [kitsune\_p2p-0.3.0-beta-dev.1](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.1)

- Fixes bug where authored data cannot be retrieved locally if the storage arc is not covering that data [\#2425](https://github.com/holochain/holochain/pull/2425)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.1](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.1)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.1](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.1)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.1](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_keystore-0.3.0-beta-dev.1](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.1)

## [kitsune\_p2p\_types-0.3.0-beta-dev.1](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.1)

## [hdk-0.3.0-beta-dev.2](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.2)

- Add new HDK function `count_links` which accepts a filter that can be applied remotely. This is a more optimal alternative to requesting all links and counting them within a zome function.

## [holochain\_zome\_types-0.3.0-beta-dev.1](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.1)

## [kitsune\_p2p\_block-0.3.0-beta-dev.1](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.1)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.1](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.1)

## [hdi-0.4.0-beta-dev.1](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.1)

## [hdk\_derive-0.3.0-beta-dev.1](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_integrity\_types-0.3.0-beta-dev.1](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.1)

## [holo\_hash-0.3.0-beta-dev.1](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.1)

# 20230524.003830

- Nix: adds a new dev shell that contains only Holochain binaries and Rust, named `holochainBinaries`.

## [holochain\_cli-0.3.0-beta-dev.1](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.1)

- Improved documentation in README, code comments, help text, and error messages.
- Updated from structopt 0.3 to clap 4. [\#2125](https://github.com/holochain/holochain/pull/2125)
- `hc signal-srv` is now `hc run-local-services` and runs both a webrtc signaling server, and the holochain bootstrap server locally. [\#2353](https://github.com/holochain/holochain/pull/2353)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.1](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_cli\_run\_local\_services-0.3.0-beta-dev.0](crates/holochain_cli_run_local_services/CHANGELOG.md#0.3.0-beta-dev.0)

- Improved documentation in README, code comments, help text, and error messages.
- Upated from `structopt` 0.3 to `clap` 4.

## [holochain\_cli\_bundle-0.3.0-beta-dev.0](crates/holochain_cli_bundle/CHANGELOG.md#0.3.0-beta-dev.0)

- Updated from structopt 0.3 to clap 4. [\#2125](https://github.com/holochain/holochain/pull/2125)

## [holochain-0.3.0-beta-dev.1](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.1](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_conductor\_api-0.3.0-beta-dev.1](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_wasm\_test\_utils-0.3.0-beta-dev.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.3.0-beta-dev.0)

## [holochain\_cascade-0.3.0-beta-dev.1](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_state-0.3.0-beta-dev.0](crates/holochain_state/CHANGELOG.md#0.3.0-beta-dev.0)

## [holochain\_p2p-0.3.0-beta-dev.0](crates/holochain_p2p/CHANGELOG.md#0.3.0-beta-dev.0)

## [kitsune\_p2p\_bootstrap-0.2.0-beta-dev.0](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.2.0-beta-dev.0)

## [holochain\_types-0.3.0-beta-dev.0](crates/holochain_types/CHANGELOG.md#0.3.0-beta-dev.0)

## [holochain\_sqlite-0.3.0-beta-dev.0](crates/holochain_sqlite/CHANGELOG.md#0.3.0-beta-dev.0)

## [kitsune\_p2p-0.3.0-beta-dev.0](crates/kitsune_p2p/CHANGELOG.md#0.3.0-beta-dev.0)

- Bump tx5 to include https://github.com/holochain/tx5/pull/31 which should fix the network loop halting on certain error types, like Ban on data send. [\#2315](https://github.com/holochain/holochain/pull/2315)
- Removes the experimental `gossip_single_storage_arc_per_space` tuning param
- Fixes sharded gossip issue where storage arcs are not properly quantized in multi-agent-per-node sharded scenarios. [\#2332](https://github.com/holochain/holochain/pull/2332)
- Add `gossip_arc_clamping` Kitsune tuning param, allowing initial options to set all storage arcs to empty or full. [\#2352](https://github.com/holochain/holochain/pull/2352)
- Changes to arc resizing algorithm to ensure that nodes pick up the slack for freeloading nodes with zero storage arcs. [\#2352](https://github.com/holochain/holochain/pull/2352)
- Disables gossip when using `gossip_arc_clamping = "empty"`: when the arc is clamped to empty, the gossip module doesn’t even activate. [\#2380](https://github.com/holochain/holochain/pull/2380)

## [kitsune\_p2p\_proxy-0.3.0-beta-dev.0](crates/kitsune_p2p_proxy/CHANGELOG.md#0.3.0-beta-dev.0)

## [kitsune\_p2p\_transport\_quic-0.3.0-beta-dev.0](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.3.0-beta-dev.0)

## [kitsune\_p2p\_fetch-0.3.0-beta-dev.0](crates/kitsune_p2p_fetch/CHANGELOG.md#0.3.0-beta-dev.0)

## [holochain\_keystore-0.3.0-beta-dev.0](crates/holochain_keystore/CHANGELOG.md#0.3.0-beta-dev.0)

## [kitsune\_p2p\_types-0.3.0-beta-dev.0](crates/kitsune_p2p_types/CHANGELOG.md#0.3.0-beta-dev.0)

## [hdk-0.3.0-beta-dev.1](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.1)

## [holochain\_zome\_types-0.3.0-beta-dev.0](crates/holochain_zome_types/CHANGELOG.md#0.3.0-beta-dev.0)

- Changes the `ChainQueryFilter` to support filtering on multiple entry types and actions types in the same query. The query builder interface hasn’t changed but if your code was calling `entry_type` or `action_type` more than once it will now create a logical OR rather than replacing the action or entry type to filter on.

## [kitsune\_p2p\_dht-0.3.0-beta-dev.0](crates/kitsune_p2p_dht/CHANGELOG.md#0.3.0-beta-dev.0)

## [kitsune\_p2p\_block-0.3.0-beta-dev.0](crates/kitsune_p2p_block/CHANGELOG.md#0.3.0-beta-dev.0)

## [kitsune\_p2p\_bin\_data-0.3.0-beta-dev.0](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.3.0-beta-dev.0)

## [hdi-0.4.0-beta-dev.0](crates/hdi/CHANGELOG.md#0.4.0-beta-dev.0)

## [hdk\_derive-0.3.0-beta-dev.0](crates/hdk_derive/CHANGELOG.md#0.3.0-beta-dev.0)

## [holochain\_integrity\_types-0.3.0-beta-dev.0](crates/holochain_integrity_types/CHANGELOG.md#0.3.0-beta-dev.0)

## [holo\_hash-0.3.0-beta-dev.0](crates/holo_hash/CHANGELOG.md#0.3.0-beta-dev.0)

## [kitsune\_p2p\_dht\_arc-0.3.0-beta-dev.0](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.3.0-beta-dev.0)

# 20230503.003735

## [holochain\_cli-0.3.0-beta-dev.0](crates/holochain_cli/CHANGELOG.md#0.3.0-beta-dev.0)

## [holochain\_cli\_sandbox-0.3.0-beta-dev.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.3.0-beta-dev.0)

- updated comment in src/cli.rs to clarify use of –force-admin-ports

## [holochain-0.3.0-beta-dev.0](crates/holochain/CHANGELOG.md#0.3.0-beta-dev.0)

- The feature `test_utils` is no longer a default feature. To consume `sweetest` from this crate please now use `default-features = false` and the feature `sweetest`.

## [holochain\_test\_wasm\_common-0.3.0-beta-dev.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.3.0-beta-dev.0)

## [holochain\_conductor\_api-0.3.0-beta-dev.0](crates/holochain_conductor_api/CHANGELOG.md#0.3.0-beta-dev.0)

- Add links to concepts documentation to the conductor API module.

## [holochain\_cascade-0.3.0-beta-dev.0](crates/holochain_cascade/CHANGELOG.md#0.3.0-beta-dev.0)

## [hdk-0.3.0-beta-dev.0](crates/hdk/CHANGELOG.md#0.3.0-beta-dev.0)

# 20230427.171927

This release features a more secure version of Holochain that incorporates advanced network security protocols using WebRTC End-to-End Encryption and addresses known Holochain security vulnerabilities.

It also introduces new functionality and improves some of the existing:

- app-level blocking, for when an application wants to allow agents to block each other for reasons other than validation failures
- user experience improvements that provide better network information
- and improved system validation to make the network more secure and reliable.

## [holochain\_cli-0.2.0](crates/holochain_cli/CHANGELOG.md#0.2.0)

## [holochain\_cli\_signal\_srv-0.2.0](crates/holochain_cli_signal_srv/CHANGELOG.md#0.2.0)

## [holochain\_cli\_sandbox-0.2.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.2.0)

## [holochain\_cli\_bundle-0.2.0](crates/holochain_cli_bundle/CHANGELOG.md#0.2.0)

## [holochain-0.2.0](crates/holochain/CHANGELOG.md#0.2.0)

## [holochain\_websocket-0.2.0](crates/holochain_websocket/CHANGELOG.md#0.2.0)

## [holochain\_test\_wasm\_common-0.2.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.2.0)

## [holochain\_conductor\_api-0.2.0](crates/holochain_conductor_api/CHANGELOG.md#0.2.0)

## [holochain\_wasm\_test\_utils-0.2.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.2.0)

## [holochain\_cascade-0.2.0](crates/holochain_cascade/CHANGELOG.md#0.2.0)

## [holochain\_state-0.2.0](crates/holochain_state/CHANGELOG.md#0.2.0)

## [holochain\_p2p-0.2.0](crates/holochain_p2p/CHANGELOG.md#0.2.0)

## [kitsune\_p2p\_bootstrap-0.1.0](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.1.0)

## [holochain\_types-0.2.0](crates/holochain_types/CHANGELOG.md#0.2.0)

## [holochain\_sqlite-0.2.0](crates/holochain_sqlite/CHANGELOG.md#0.2.0)

## [kitsune\_p2p-0.2.0](crates/kitsune_p2p/CHANGELOG.md#0.2.0)

## [kitsune\_p2p\_proxy-0.2.0](crates/kitsune_p2p_proxy/CHANGELOG.md#0.2.0)

## [kitsune\_p2p\_transport\_quic-0.2.0](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.2.0)

## [kitsune\_p2p\_mdns-0.2.0](crates/kitsune_p2p_mdns/CHANGELOG.md#0.2.0)

## [kitsune\_p2p\_fetch-0.2.0](crates/kitsune_p2p_fetch/CHANGELOG.md#0.2.0)

## [holochain\_keystore-0.2.0](crates/holochain_keystore/CHANGELOG.md#0.2.0)

## [kitsune\_p2p\_types-0.2.0](crates/kitsune_p2p_types/CHANGELOG.md#0.2.0)

## [mr\_bundle-0.2.0](crates/mr_bundle/CHANGELOG.md#0.2.0)

## [holochain\_util-0.2.0](crates/holochain_util/CHANGELOG.md#0.2.0)

## [hdk-0.2.0](crates/hdk/CHANGELOG.md#0.2.0)

## [holochain\_zome\_types-0.2.0](crates/holochain_zome_types/CHANGELOG.md#0.2.0)

## [kitsune\_p2p\_dht-0.2.0](crates/kitsune_p2p_dht/CHANGELOG.md#0.2.0)

## [kitsune\_p2p\_block-0.2.0](crates/kitsune_p2p_block/CHANGELOG.md#0.2.0)

## [kitsune\_p2p\_bin\_data-0.2.0](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.2.0)

## [hdi-0.3.0](crates/hdi/CHANGELOG.md#0.3.0)

## [hdk\_derive-0.2.0](crates/hdk_derive/CHANGELOG.md#0.2.0)

## [holochain\_integrity\_types-0.2.0](crates/holochain_integrity_types/CHANGELOG.md#0.2.0)

## [kitsune\_p2p\_timestamp-0.2.0](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.2.0)

## [holo\_hash-0.2.0](crates/holo_hash/CHANGELOG.md#0.2.0)

- Adds more ways to convert between different hash types [\#2283](https://github.com/holochain/holochain/pull/2283)
  - Adds `.into_agent_pub_key() -> Option<AgentPubKey>` for `AnyDhtHash` and `AnyLinkableHash`
  - Adds `TryFrom` impls for all fallible conversions. For instance, if you have a link target (of type AnyLinkableHash), you can now do `let entry_hash: EntryHash = link.target.try_into().unwrap()` if you expect the link target to be an entry hash. (Though we don’t recommend using `.unwrap()` in real code\!)

## [kitsune\_p2p\_dht\_arc-0.2.0](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.2.0)

## [holochain\_trace-0.2.0](crates/holochain_trace/CHANGELOG.md#0.2.0)

## [fixt-0.2.0](crates/fixt/CHANGELOG.md#0.2.0)

# 20230426.003734

## [holochain\_cli-0.2.0-beta-rc.7](crates/holochain_cli/CHANGELOG.md#0.2.0-beta-rc.7)

- Adds a new `hc signal-srv` command to run a local holochain webrtc signal server that can be passed into a command like `hc sandbox generate network webrtc ws://127.0.0.1:xxx`. [\#2265](https://github.com/holochain/holochain/pull/2265)

## [holochain\_cli\_signal\_srv-0.2.0-beta-rc.2](crates/holochain_cli_signal_srv/CHANGELOG.md#0.2.0-beta-rc.2)

## [holochain\_cli\_sandbox-0.2.0-beta-rc.6](crates/holochain_cli_sandbox/CHANGELOG.md#0.2.0-beta-rc.6)

## [holochain\_cli\_bundle-0.2.0-beta-rc.6](crates/holochain_cli_bundle/CHANGELOG.md#0.2.0-beta-rc.6)

- **Experimental**: `hc dna pack` command now takes `--dylib-ios` option, which produces iOS optimized Zomes. These can be utilized by passing `dylib`: `PathBuf` for Zome configurations in `dna.yaml` files and other data structures based on ZomeManifest where Zomes are constructed. [\#2218](https://github.com/holochain/holochain/pull/2218)

## [holochain-0.2.0-beta-rc.7](crates/holochain/CHANGELOG.md#0.2.0-beta-rc.7)

## [holochain\_websocket-0.2.0-beta-rc.3](crates/holochain_websocket/CHANGELOG.md#0.2.0-beta-rc.3)

## [holochain\_test\_wasm\_common-0.2.0-beta-rc.6](crates/holochain_test_wasm_common/CHANGELOG.md#0.2.0-beta-rc.6)

## [holochain\_conductor\_api-0.2.0-beta-rc.7](crates/holochain_conductor_api/CHANGELOG.md#0.2.0-beta-rc.7)

## [holochain\_wasm\_test\_utils-0.2.0-beta-rc.7](crates/holochain_wasm_test_utils/CHANGELOG.md#0.2.0-beta-rc.7)

## [holochain\_cascade-0.2.0-beta-rc.7](crates/holochain_cascade/CHANGELOG.md#0.2.0-beta-rc.7)

## [holochain\_state-0.2.0-beta-rc.7](crates/holochain_state/CHANGELOG.md#0.2.0-beta-rc.7)

## [holochain\_p2p-0.2.0-beta-rc.7](crates/holochain_p2p/CHANGELOG.md#0.2.0-beta-rc.7)

## [kitsune\_p2p\_bootstrap-0.1.0-beta-rc.4](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.1.0-beta-rc.4)

## [holochain\_types-0.2.0-beta-rc.7](crates/holochain_types/CHANGELOG.md#0.2.0-beta-rc.7)

- `ZomeManifest` now takes a `dylib` argument, with the type `Option<PathBuf>`. It can be safely ignored in cases other than trying to execute on native iOS. It is used with artifacts produced by `hc dna pack` when it has been called with the `--dylib-ios` option. [\#2218](https://github.com/holochain/holochain/pull/2218)

## [holochain\_sqlite-0.2.0-beta-rc.6](crates/holochain_sqlite/CHANGELOG.md#0.2.0-beta-rc.6)

## [kitsune\_p2p-0.2.0-beta-rc.6](crates/kitsune_p2p/CHANGELOG.md#0.2.0-beta-rc.6)

## [kitsune\_p2p\_proxy-0.2.0-beta-rc.5](crates/kitsune_p2p_proxy/CHANGELOG.md#0.2.0-beta-rc.5)

## [kitsune\_p2p\_transport\_quic-0.2.0-beta-rc.5](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.2.0-beta-rc.5)

## [kitsune\_p2p\_mdns-0.2.0-beta-rc.1](crates/kitsune_p2p_mdns/CHANGELOG.md#0.2.0-beta-rc.1)

## [kitsune\_p2p\_fetch-0.2.0-beta-rc.5](crates/kitsune_p2p_fetch/CHANGELOG.md#0.2.0-beta-rc.5)

## [holochain\_keystore-0.2.0-beta-rc.6](crates/holochain_keystore/CHANGELOG.md#0.2.0-beta-rc.6)

## [kitsune\_p2p\_types-0.2.0-beta-rc.5](crates/kitsune_p2p_types/CHANGELOG.md#0.2.0-beta-rc.5)

## [mr\_bundle-0.2.0-beta-rc.1](crates/mr_bundle/CHANGELOG.md#0.2.0-beta-rc.1)

## [holochain\_util-0.2.0-beta-rc.1](crates/holochain_util/CHANGELOG.md#0.2.0-beta-rc.1)

## [hdk-0.2.0-beta-rc.6](crates/hdk/CHANGELOG.md#0.2.0-beta-rc.6)

## [holochain\_zome\_types-0.2.0-beta-rc.6](crates/holochain_zome_types/CHANGELOG.md#0.2.0-beta-rc.6)

## [kitsune\_p2p\_dht-0.2.0-beta-rc.3](crates/kitsune_p2p_dht/CHANGELOG.md#0.2.0-beta-rc.3)

## [kitsune\_p2p\_block-0.2.0-beta-rc.4](crates/kitsune_p2p_block/CHANGELOG.md#0.2.0-beta-rc.4)

## [kitsune\_p2p\_bin\_data-0.2.0-beta-rc.3](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.2.0-beta-rc.3)

## [hdi-0.3.0-beta-rc.5](crates/hdi/CHANGELOG.md#0.3.0-beta-rc.5)

## [hdk\_derive-0.2.0-beta-rc.5](crates/hdk_derive/CHANGELOG.md#0.2.0-beta-rc.5)

## [holochain\_integrity\_types-0.2.0-beta-rc.5](crates/holochain_integrity_types/CHANGELOG.md#0.2.0-beta-rc.5)

## [kitsune\_p2p\_timestamp-0.2.0-beta-rc.2](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.2.0-beta-rc.2)

## [holo\_hash-0.2.0-beta-rc.5](crates/holo_hash/CHANGELOG.md#0.2.0-beta-rc.5)

## [kitsune\_p2p\_dht\_arc-0.2.0-beta-rc.3](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.2.0-beta-rc.3)

## [holochain\_trace-0.2.0-beta-rc.2](crates/holochain_trace/CHANGELOG.md#0.2.0-beta-rc.2)

# 20230420.162535

## [holochain\_cli-0.2.0-beta-rc.6](crates/holochain_cli/CHANGELOG.md#0.2.0-beta-rc.6)

## [holochain\_cli\_sandbox-0.2.0-beta-rc.5](crates/holochain_cli_sandbox/CHANGELOG.md#0.2.0-beta-rc.5)

- Add new option `in-process-lair` to `hc sandbox generate` which causes the generated conductor config to specify an in-process lair. This comes with an associated change to make `hc sandbox run` respect the conductor configuration and only launch a lair instance when required.

## [holochain\_cli\_bundle-0.2.0-beta-rc.5](crates/holochain_cli_bundle/CHANGELOG.md#0.2.0-beta-rc.5)

## [holochain-0.2.0-beta-rc.6](crates/holochain/CHANGELOG.md#0.2.0-beta-rc.6)

- Feature renaming from `no-deps` to `sqlite` and `db-encryption` to `sqlite-encrypted`. It should not be necessary to configure these unless you are packaging `holochain` or have imported it as a dependency without default features. In the latter case, please update any references to the old feature names.

## [holochain\_websocket-0.2.0-beta-rc.2](crates/holochain_websocket/CHANGELOG.md#0.2.0-beta-rc.2)

## [holochain\_test\_wasm\_common-0.2.0-beta-rc.5](crates/holochain_test_wasm_common/CHANGELOG.md#0.2.0-beta-rc.5)

## [holochain\_conductor\_api-0.2.0-beta-rc.6](crates/holochain_conductor_api/CHANGELOG.md#0.2.0-beta-rc.6)

## [holochain\_wasm\_test\_utils-0.2.0-beta-rc.6](crates/holochain_wasm_test_utils/CHANGELOG.md#0.2.0-beta-rc.6)

## [holochain\_cascade-0.2.0-beta-rc.6](crates/holochain_cascade/CHANGELOG.md#0.2.0-beta-rc.6)

## [holochain\_state-0.2.0-beta-rc.6](crates/holochain_state/CHANGELOG.md#0.2.0-beta-rc.6)

## [holochain\_p2p-0.2.0-beta-rc.6](crates/holochain_p2p/CHANGELOG.md#0.2.0-beta-rc.6)

## [kitsune\_p2p\_bootstrap-0.1.0-beta-rc.3](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.1.0-beta-rc.3)

## [holochain\_types-0.2.0-beta-rc.6](crates/holochain_types/CHANGELOG.md#0.2.0-beta-rc.6)

## [holochain\_sqlite-0.2.0-beta-rc.5](crates/holochain_sqlite/CHANGELOG.md#0.2.0-beta-rc.5)

## [kitsune\_p2p-0.2.0-beta-rc.5](crates/kitsune_p2p/CHANGELOG.md#0.2.0-beta-rc.5)

## [kitsune\_p2p\_proxy-0.2.0-beta-rc.4](crates/kitsune_p2p_proxy/CHANGELOG.md#0.2.0-beta-rc.4)

## [kitsune\_p2p\_transport\_quic-0.2.0-beta-rc.4](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.2.0-beta-rc.4)

## [kitsune\_p2p\_fetch-0.2.0-beta-rc.4](crates/kitsune_p2p_fetch/CHANGELOG.md#0.2.0-beta-rc.4)

## [holochain\_keystore-0.2.0-beta-rc.5](crates/holochain_keystore/CHANGELOG.md#0.2.0-beta-rc.5)

## [kitsune\_p2p\_types-0.2.0-beta-rc.4](crates/kitsune_p2p_types/CHANGELOG.md#0.2.0-beta-rc.4)

## [hdk-0.2.0-beta-rc.5](crates/hdk/CHANGELOG.md#0.2.0-beta-rc.5)

## [holochain\_zome\_types-0.2.0-beta-rc.5](crates/holochain_zome_types/CHANGELOG.md#0.2.0-beta-rc.5)

## [kitsune\_p2p\_dht-0.2.0-beta-rc.2](crates/kitsune_p2p_dht/CHANGELOG.md#0.2.0-beta-rc.2)

## [kitsune\_p2p\_block-0.2.0-beta-rc.3](crates/kitsune_p2p_block/CHANGELOG.md#0.2.0-beta-rc.3)

## [kitsune\_p2p\_bin\_data-0.2.0-beta-rc.2](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.2.0-beta-rc.2)

## [hdi-0.3.0-beta-rc.4](crates/hdi/CHANGELOG.md#0.3.0-beta-rc.4)

## [hdk\_derive-0.2.0-beta-rc.4](crates/hdk_derive/CHANGELOG.md#0.2.0-beta-rc.4)

## [holochain\_integrity\_types-0.2.0-beta-rc.4](crates/holochain_integrity_types/CHANGELOG.md#0.2.0-beta-rc.4)

## [kitsune\_p2p\_timestamp-0.2.0-beta-rc.1](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.2.0-beta-rc.1)

## [holo\_hash-0.2.0-beta-rc.4](crates/holo_hash/CHANGELOG.md#0.2.0-beta-rc.4)

## [kitsune\_p2p\_dht\_arc-0.2.0-beta-rc.2](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.2.0-beta-rc.2)

# 20230419.003828

## [holochain\_cli-0.2.0-beta-rc.5](crates/holochain_cli/CHANGELOG.md#0.2.0-beta-rc.5)

## [holochain\_cli\_sandbox-0.2.0-beta-rc.4](crates/holochain_cli_sandbox/CHANGELOG.md#0.2.0-beta-rc.4)

## [holochain\_cli\_bundle-0.2.0-beta-rc.4](crates/holochain_cli_bundle/CHANGELOG.md#0.2.0-beta-rc.4)

## [holochain-0.2.0-beta-rc.5](crates/holochain/CHANGELOG.md#0.2.0-beta-rc.5)

- Implements the `clone_only` cell provisioning strategy, desgined for situations where no cell should be installed upon app installation but clones may be created later, via `roles[].provisioning.strategy` in the app manifest [\#2243](https://github.com/holochain/holochain/pull/2243)

## [holochain\_conductor\_api-0.2.0-beta-rc.5](crates/holochain_conductor_api/CHANGELOG.md#0.2.0-beta-rc.5)

- `StorageBlob` is an enum that serialized to camel case named variants. Renames all variants to snake case now.

## [holochain\_wasm\_test\_utils-0.2.0-beta-rc.5](crates/holochain_wasm_test_utils/CHANGELOG.md#0.2.0-beta-rc.5)

## [holochain\_cascade-0.2.0-beta-rc.5](crates/holochain_cascade/CHANGELOG.md#0.2.0-beta-rc.5)

## [holochain\_state-0.2.0-beta-rc.5](crates/holochain_state/CHANGELOG.md#0.2.0-beta-rc.5)

## [holochain\_p2p-0.2.0-beta-rc.5](crates/holochain_p2p/CHANGELOG.md#0.2.0-beta-rc.5)

## [holochain\_types-0.2.0-beta-rc.5](crates/holochain_types/CHANGELOG.md#0.2.0-beta-rc.5)

# 20230413.232054

## [holochain\_cli-0.2.0-beta-rc.4](crates/holochain_cli/CHANGELOG.md#0.2.0-beta-rc.4)

## [holochain\_cli\_sandbox-0.2.0-beta-rc.3](crates/holochain_cli_sandbox/CHANGELOG.md#0.2.0-beta-rc.3)

## [holochain\_cli\_bundle-0.2.0-beta-rc.3](crates/holochain_cli_bundle/CHANGELOG.md#0.2.0-beta-rc.3)

## [holochain-0.2.0-beta-rc.4](crates/holochain/CHANGELOG.md#0.2.0-beta-rc.4)

## [holochain\_test\_wasm\_common-0.2.0-beta-rc.4](crates/holochain_test_wasm_common/CHANGELOG.md#0.2.0-beta-rc.4)

## [holochain\_conductor\_api-0.2.0-beta-rc.4](crates/holochain_conductor_api/CHANGELOG.md#0.2.0-beta-rc.4)

## [holochain\_wasm\_test\_utils-0.2.0-beta-rc.4](crates/holochain_wasm_test_utils/CHANGELOG.md#0.2.0-beta-rc.4)

## [holochain\_cascade-0.2.0-beta-rc.4](crates/holochain_cascade/CHANGELOG.md#0.2.0-beta-rc.4)

## [holochain\_state-0.2.0-beta-rc.4](crates/holochain_state/CHANGELOG.md#0.2.0-beta-rc.4)

## [holochain\_p2p-0.2.0-beta-rc.4](crates/holochain_p2p/CHANGELOG.md#0.2.0-beta-rc.4)

## [kitsune\_p2p\_bootstrap-0.1.0-beta-rc.2](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.1.0-beta-rc.2)

## [holochain\_types-0.2.0-beta-rc.4](crates/holochain_types/CHANGELOG.md#0.2.0-beta-rc.4)

## [holochain\_keystore-0.2.0-beta-rc.4](crates/holochain_keystore/CHANGELOG.md#0.2.0-beta-rc.4)

## [holochain\_sqlite-0.2.0-beta-rc.4](crates/holochain_sqlite/CHANGELOG.md#0.2.0-beta-rc.4)

## [kitsune\_p2p-0.2.0-beta-rc.4](crates/kitsune_p2p/CHANGELOG.md#0.2.0-beta-rc.4)

## [kitsune\_p2p\_proxy-0.2.0-beta-rc.3](crates/kitsune_p2p_proxy/CHANGELOG.md#0.2.0-beta-rc.3)

## [kitsune\_p2p\_transport\_quic-0.2.0-beta-rc.3](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.2.0-beta-rc.3)

## [kitsune\_p2p\_fetch-0.2.0-beta-rc.3](crates/kitsune_p2p_fetch/CHANGELOG.md#0.2.0-beta-rc.3)

## [kitsune\_p2p\_types-0.2.0-beta-rc.3](crates/kitsune_p2p_types/CHANGELOG.md#0.2.0-beta-rc.3)

## [hdk-0.2.0-beta-rc.4](crates/hdk/CHANGELOG.md#0.2.0-beta-rc.4)

## [holochain\_zome\_types-0.2.0-beta-rc.4](crates/holochain_zome_types/CHANGELOG.md#0.2.0-beta-rc.4)

# 20230412.003659

- Adds new functionality to the conductor app API which returns disk storage information. It is possible to query for the storage space being used by one app or all apps. The storage used is broken down by cell to make it easier to identify intensive components of apps.

## [holochain\_cli-0.2.0-beta-rc.3](crates/holochain_cli/CHANGELOG.md#0.2.0-beta-rc.3)

- Adds new commands to the `hc` CLI which print out JSON schemas for DNA, hApp and web hApps. Use `hc dna schema`, `hc app schema` and `hc web-app schema` to print schemas which can be saved and used as editing aids in your IDE.

## [holochain\_cli\_sandbox-0.2.0-beta-rc.2](crates/holochain_cli_sandbox/CHANGELOG.md#0.2.0-beta-rc.2)

## [holochain\_cli\_bundle-0.2.0-beta-rc.2](crates/holochain_cli_bundle/CHANGELOG.md#0.2.0-beta-rc.2)

## [holochain-0.2.0-beta-rc.3](crates/holochain/CHANGELOG.md#0.2.0-beta-rc.3)

- BREAKING CHANGE - Removes conductor networking types “Proxy” (“proxy”) and “Quic” (“quic”). Please transition to “WebRTC” (“webrtc”). [\#2208](https://github.com/holochain/holochain/pull/2208)
- Adds `DumpNetworkStats` api to admin websocket [\#2182](https://github.com/holochain/holochain/pull/2182).

## [holochain\_test\_wasm\_common-0.2.0-beta-rc.3](crates/holochain_test_wasm_common/CHANGELOG.md#0.2.0-beta-rc.3)

## [holochain\_conductor\_api-0.2.0-beta-rc.3](crates/holochain_conductor_api/CHANGELOG.md#0.2.0-beta-rc.3)

- Adds new functionality to the conductor admin API which returns disk storage information. The storage used by apps is broken down into blobs which are being used by one or more app.

## [holochain\_wasm\_test\_utils-0.2.0-beta-rc.3](crates/holochain_wasm_test_utils/CHANGELOG.md#0.2.0-beta-rc.3)

## [holochain\_cascade-0.2.0-beta-rc.3](crates/holochain_cascade/CHANGELOG.md#0.2.0-beta-rc.3)

## [holochain\_state-0.2.0-beta-rc.3](crates/holochain_state/CHANGELOG.md#0.2.0-beta-rc.3)

## [holochain\_p2p-0.2.0-beta-rc.3](crates/holochain_p2p/CHANGELOG.md#0.2.0-beta-rc.3)

## [kitsune\_p2p\_bootstrap-0.1.0-beta-rc.1](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.1.0-beta-rc.1)

## [holochain\_types-0.2.0-beta-rc.3](crates/holochain_types/CHANGELOG.md#0.2.0-beta-rc.3)

## [holochain\_keystore-0.2.0-beta-rc.3](crates/holochain_keystore/CHANGELOG.md#0.2.0-beta-rc.3)

## [holochain\_sqlite-0.2.0-beta-rc.3](crates/holochain_sqlite/CHANGELOG.md#0.2.0-beta-rc.3)

## [kitsune\_p2p-0.2.0-beta-rc.3](crates/kitsune_p2p/CHANGELOG.md#0.2.0-beta-rc.3)

## [kitsune\_p2p\_proxy-0.2.0-beta-rc.2](crates/kitsune_p2p_proxy/CHANGELOG.md#0.2.0-beta-rc.2)

## [kitsune\_p2p\_transport\_quic-0.2.0-beta-rc.2](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.2.0-beta-rc.2)

## [kitsune\_p2p\_fetch-0.2.0-beta-rc.2](crates/kitsune_p2p_fetch/CHANGELOG.md#0.2.0-beta-rc.2)

## [kitsune\_p2p\_types-0.2.0-beta-rc.2](crates/kitsune_p2p_types/CHANGELOG.md#0.2.0-beta-rc.2)

## [hdk-0.2.0-beta-rc.3](crates/hdk/CHANGELOG.md#0.2.0-beta-rc.3)

## [holochain\_zome\_types-0.2.0-beta-rc.3](crates/holochain_zome_types/CHANGELOG.md#0.2.0-beta-rc.3)

## [kitsune\_p2p\_block-0.2.0-beta-rc.2](crates/kitsune_p2p_block/CHANGELOG.md#0.2.0-beta-rc.2)

## [hdi-0.3.0-beta-rc.3](crates/hdi/CHANGELOG.md#0.3.0-beta-rc.3)

## [hdk\_derive-0.2.0-beta-rc.3](crates/hdk_derive/CHANGELOG.md#0.2.0-beta-rc.3)

## [holochain\_integrity\_types-0.2.0-beta-rc.3](crates/holochain_integrity_types/CHANGELOG.md#0.2.0-beta-rc.3)

## [holo\_hash-0.2.0-beta-rc.3](crates/holo_hash/CHANGELOG.md#0.2.0-beta-rc.3)

- **BREAKING CHANGE**: `HoloHash::retype()` is removed from the public API, and some `From<AnyDhtHash>` and `From<AnyLinkableHash>` impls were removed. Instances of casting one hash type to another must be done via the remaining From impls, or via `into_primitive()`, `into_entry_hash()`, `into_action_hash()`, etc. for converting from a composite hash to a primitive hash. See [holo\_hash::aliases](https://github.com/holochain/holochain/blob/bf242f00f7ef84cd7f09efc9770dc632f0da4310/crates/holo_hash/src/aliases.rs#L49-L140) for a full listing. [\#2191](https://github.com/holochain/holochain/pull/2191)

# 20230405.003224

## [holochain\_cli-0.2.0-beta-rc.2](crates/holochain_cli/CHANGELOG.md#0.2.0-beta-rc.2)

## [holochain\_cli\_sandbox-0.2.0-beta-rc.1](crates/holochain_cli_sandbox/CHANGELOG.md#0.2.0-beta-rc.1)

- Fix bug in `hc sandbox generate`, where a comma-separated argument passed to the `--directories` option was treated as a single directory name. [\#2080](https://github.com/holochain/holochain/pull/2080)

## [holochain\_cli\_bundle-0.2.0-beta-rc.1](crates/holochain_cli_bundle/CHANGELOG.md#0.2.0-beta-rc.1)

## [holochain-0.2.0-beta-rc.2](crates/holochain/CHANGELOG.md#0.2.0-beta-rc.2)

- Fixes bug where supplying a `network_seed` during an `InstallApp` call does not actually update the network seed for roles whose `provisioning` is set to `None` in the manifest. Now the network seed is correctly updated. [\#2102](https://github.com/holochain/holochain/pull/2102)

## [holochain\_test\_wasm\_common-0.2.0-beta-rc.2](crates/holochain_test_wasm_common/CHANGELOG.md#0.2.0-beta-rc.2)

## [holochain\_conductor\_api-0.2.0-beta-rc.2](crates/holochain_conductor_api/CHANGELOG.md#0.2.0-beta-rc.2)

## [holochain\_wasm\_test\_utils-0.2.0-beta-rc.2](crates/holochain_wasm_test_utils/CHANGELOG.md#0.2.0-beta-rc.2)

## [holochain\_cascade-0.2.0-beta-rc.2](crates/holochain_cascade/CHANGELOG.md#0.2.0-beta-rc.2)

## [holochain\_state-0.2.0-beta-rc.2](crates/holochain_state/CHANGELOG.md#0.2.0-beta-rc.2)

## [holochain\_p2p-0.2.0-beta-rc.2](crates/holochain_p2p/CHANGELOG.md#0.2.0-beta-rc.2)

## [holochain\_types-0.2.0-beta-rc.2](crates/holochain_types/CHANGELOG.md#0.2.0-beta-rc.2)

- BREAKING: AppManifest’s `version` now only accepts a single optional DNA hash value, whereas previously it could accept a list of values.
- AppManifest’s `version` is renamed to `installed_hash` (there is still an alias to `version` for limited backward compatibility, so the old field name will still work).

## [holochain\_keystore-0.2.0-beta-rc.2](crates/holochain_keystore/CHANGELOG.md#0.2.0-beta-rc.2)

## [holochain\_sqlite-0.2.0-beta-rc.2](crates/holochain_sqlite/CHANGELOG.md#0.2.0-beta-rc.2)

## [kitsune\_p2p-0.2.0-beta-rc.2](crates/kitsune_p2p/CHANGELOG.md#0.2.0-beta-rc.2)

## [hdk-0.2.0-beta-rc.2](crates/hdk/CHANGELOG.md#0.2.0-beta-rc.2)

## [holochain\_zome\_types-0.2.0-beta-rc.2](crates/holochain_zome_types/CHANGELOG.md#0.2.0-beta-rc.2)

## [hdi-0.3.0-beta-rc.2](crates/hdi/CHANGELOG.md#0.3.0-beta-rc.2)

## [hdk\_derive-0.2.0-beta-rc.2](crates/hdk_derive/CHANGELOG.md#0.2.0-beta-rc.2)

## [holochain\_integrity\_types-0.2.0-beta-rc.2](crates/holochain_integrity_types/CHANGELOG.md#0.2.0-beta-rc.2)

## [holo\_hash-0.2.0-beta-rc.2](crates/holo_hash/CHANGELOG.md#0.2.0-beta-rc.2)

# 20230322.003727

## [holochain\_cli-0.2.0-beta-rc.1](crates/holochain_cli/CHANGELOG.md#0.2.0-beta-rc.1)

## [holochain-0.2.0-beta-rc.1](crates/holochain/CHANGELOG.md#0.2.0-beta-rc.1)

## [holochain\_websocket-0.2.0-beta-rc.1](crates/holochain_websocket/CHANGELOG.md#0.2.0-beta-rc.1)

## [holochain\_test\_wasm\_common-0.2.0-beta-rc.1](crates/holochain_test_wasm_common/CHANGELOG.md#0.2.0-beta-rc.1)

## [holochain\_conductor\_api-0.2.0-beta-rc.1](crates/holochain_conductor_api/CHANGELOG.md#0.2.0-beta-rc.1)

## [holochain\_wasm\_test\_utils-0.2.0-beta-rc.1](crates/holochain_wasm_test_utils/CHANGELOG.md#0.2.0-beta-rc.1)

## [holochain\_cascade-0.2.0-beta-rc.1](crates/holochain_cascade/CHANGELOG.md#0.2.0-beta-rc.1)

## [holochain\_state-0.2.0-beta-rc.1](crates/holochain_state/CHANGELOG.md#0.2.0-beta-rc.1)

- Optimize capability grant verification during zome calls. This speeds up all remote calls, under which fall calls with a cap secret from clients other than the Launcher. Previously hundreds of calls would slow down response time noticeably because of grant verification. Now thousands of calls (rather thousands of records) won’t affect grant verification by more than a millisecond. [\#2097](https://github.com/holochain/holochain/pull/2097)

## [holochain\_p2p-0.2.0-beta-rc.1](crates/holochain_p2p/CHANGELOG.md#0.2.0-beta-rc.1)

## [kitsune\_p2p\_bootstrap-0.1.0-beta-rc.0](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain\_types-0.2.0-beta-rc.1](crates/holochain_types/CHANGELOG.md#0.2.0-beta-rc.1)

## [holochain\_keystore-0.2.0-beta-rc.1](crates/holochain_keystore/CHANGELOG.md#0.2.0-beta-rc.1)

## [holochain\_sqlite-0.2.0-beta-rc.1](crates/holochain_sqlite/CHANGELOG.md#0.2.0-beta-rc.1)

## [kitsune\_p2p-0.2.0-beta-rc.1](crates/kitsune_p2p/CHANGELOG.md#0.2.0-beta-rc.1)

## [kitsune\_p2p\_proxy-0.2.0-beta-rc.1](crates/kitsune_p2p_proxy/CHANGELOG.md#0.2.0-beta-rc.1)

## [kitsune\_p2p\_transport\_quic-0.2.0-beta-rc.1](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.2.0-beta-rc.1)

## [kitsune\_p2p\_fetch-0.2.0-beta-rc.1](crates/kitsune_p2p_fetch/CHANGELOG.md#0.2.0-beta-rc.1)

## [kitsune\_p2p\_types-0.2.0-beta-rc.1](crates/kitsune_p2p_types/CHANGELOG.md#0.2.0-beta-rc.1)

## [hdk-0.2.0-beta-rc.1](crates/hdk/CHANGELOG.md#0.2.0-beta-rc.1)

## [holochain\_zome\_types-0.2.0-beta-rc.1](crates/holochain_zome_types/CHANGELOG.md#0.2.0-beta-rc.1)

- `name` in DnaDef no longer has an effect on the DNA hash [\#2099](https://github.com/holochain/holochain/pull/2099)

## [kitsune\_p2p\_dht-0.2.0-beta-rc.1](crates/kitsune_p2p_dht/CHANGELOG.md#0.2.0-beta-rc.1)

## [kitsune\_p2p\_block-0.2.0-beta-rc.1](crates/kitsune_p2p_block/CHANGELOG.md#0.2.0-beta-rc.1)

## [kitsune\_p2p\_bin\_data-0.2.0-beta-rc.1](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.2.0-beta-rc.1)

## [hdi-0.3.0-beta-rc.1](crates/hdi/CHANGELOG.md#0.3.0-beta-rc.1)

## [hdk\_derive-0.2.0-beta-rc.1](crates/hdk_derive/CHANGELOG.md#0.2.0-beta-rc.1)

## [holochain\_integrity\_types-0.2.0-beta-rc.1](crates/holochain_integrity_types/CHANGELOG.md#0.2.0-beta-rc.1)

## [holo\_hash-0.2.0-beta-rc.1](crates/holo_hash/CHANGELOG.md#0.2.0-beta-rc.1)

## [kitsune\_p2p\_dht\_arc-0.2.0-beta-rc.1](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.2.0-beta-rc.1)

## [holochain\_trace-0.2.0-beta-rc.1](crates/holochain_trace/CHANGELOG.md#0.2.0-beta-rc.1)

# 20230315.183209

## [holochain\_cli-0.2.0-beta-rc.0](crates/holochain_cli/CHANGELOG.md#0.2.0-beta-rc.0)

## [holochain\_cli\_sandbox-0.2.0-beta-rc.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.2.0-beta-rc.0)

## [holochain\_cli\_bundle-0.2.0-beta-rc.0](crates/holochain_cli_bundle/CHANGELOG.md#0.2.0-beta-rc.0)

## [holochain-0.2.0-beta-rc.0](crates/holochain/CHANGELOG.md#0.2.0-beta-rc.0)

- When uninstalling an app, local data is now cleaned up where appropriate. [\#1805](https://github.com/holochain/holochain/pull/1805)
  - Detail: any time an app is uninstalled, if the removal of that app’s cells would cause there to be no cell installed which uses a given DNA, the databases for that DNA space are deleted. So, if you have an app installed twice under two different agents and uninstall one of them, no data will be removed, but if you uninstall both, then all local data will be cleaned up. If any of your data was gossiped to other peers though, it will live on in the DHT, and even be gossiped back to you if you reinstall that same app with a new agent.
- Renames `OpType` to `FlatOp`, and `Op::to_type()` to `Op::flattened()`. Aliases for the old names still exist, so this is not a breaking change. [\#1909](https://github.com/holochain/holochain/pull/1909)
- Fixed a [problem with validation of Ops with private entry data](https://github.com/holochain/holochain/issues/1861), where  `Op::to_type()` would fail for private `StoreEntry` ops. [\#1910](https://github.com/holochain/holochain/pull/1910)

## [holochain\_websocket-0.2.0-beta-rc.0](crates/holochain_websocket/CHANGELOG.md#0.2.0-beta-rc.0)

## [holochain\_test\_wasm\_common-0.2.0-beta-rc.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.2.0-beta-rc.0)

## [holochain\_conductor\_api-0.2.0-beta-rc.0](crates/holochain_conductor_api/CHANGELOG.md#0.2.0-beta-rc.0)

- Reject creation of duplicate clone cells. It was possible to create a clone cell with a DNA hash identical to an already existing DNA. [\#1997](https://github.com/holochain/holochain/pull/1997)
- Adds doc comments for `StemCell`, `ProvisionedCell` and `CloneCell` structs

## [holochain\_wasm\_test\_utils-0.2.0-beta-rc.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.2.0-beta-rc.0)

## [holochain\_cascade-0.2.0-beta-rc.0](crates/holochain_cascade/CHANGELOG.md#0.2.0-beta-rc.0)

## [holochain\_state-0.2.0-beta-rc.0](crates/holochain_state/CHANGELOG.md#0.2.0-beta-rc.0)

## [holochain\_p2p-0.2.0-beta-rc.0](crates/holochain_p2p/CHANGELOG.md#0.2.0-beta-rc.0)

## [kitsune\_p2p\_bootstrap-0.0.12-dev.0](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.0.12-dev.0)

## [holochain\_types-0.2.0-beta-rc.0](crates/holochain_types/CHANGELOG.md#0.2.0-beta-rc.0)

## [holochain\_keystore-0.2.0-beta-rc.0](crates/holochain_keystore/CHANGELOG.md#0.2.0-beta-rc.0)

## [holochain\_sqlite-0.2.0-beta-rc.0](crates/holochain_sqlite/CHANGELOG.md#0.2.0-beta-rc.0)

## [kitsune\_p2p-0.2.0-beta-rc.0](crates/kitsune_p2p/CHANGELOG.md#0.2.0-beta-rc.0)

- Adds feature flipper `tx5` which enables experimental integration with holochains WebRTC networking backend. This is not enabled by default. [\#1741](https://github.com/holochain/holochain/pull/1741)

## [kitsune\_p2p\_proxy-0.2.0-beta-rc.0](crates/kitsune_p2p_proxy/CHANGELOG.md#0.2.0-beta-rc.0)

## [kitsune\_p2p\_transport\_quic-0.2.0-beta-rc.0](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.2.0-beta-rc.0)

## [kitsune\_p2p\_mdns-0.2.0-beta-rc.0](crates/kitsune_p2p_mdns/CHANGELOG.md#0.2.0-beta-rc.0)

## [kitsune\_p2p\_fetch-0.2.0-beta-rc.0](crates/kitsune_p2p_fetch/CHANGELOG.md#0.2.0-beta-rc.0)

## [kitsune\_p2p\_types-0.2.0-beta-rc.0](crates/kitsune_p2p_types/CHANGELOG.md#0.2.0-beta-rc.0)

## [mr\_bundle-0.2.0-beta-rc.0](crates/mr_bundle/CHANGELOG.md#0.2.0-beta-rc.0)

## [holochain\_util-0.2.0-beta-rc.0](crates/holochain_util/CHANGELOG.md#0.2.0-beta-rc.0)

## [hdk-0.2.0-beta-rc.0](crates/hdk/CHANGELOG.md#0.2.0-beta-rc.0)

- Add block/unblock agent functions to HDK [\#1828](https://github.com/holochain/holochain/pull/1828)

## [holochain\_zome\_types-0.2.0-beta-rc.0](crates/holochain_zome_types/CHANGELOG.md#0.2.0-beta-rc.0)

## [kitsune\_p2p\_dht-0.2.0-beta-rc.0](crates/kitsune_p2p_dht/CHANGELOG.md#0.2.0-beta-rc.0)

## [kitsune\_p2p\_block-0.2.0-beta-rc.0](crates/kitsune_p2p_block/CHANGELOG.md#0.2.0-beta-rc.0)

- Crate now exists

## [kitsune\_p2p\_bin\_data-0.2.0-beta-rc.0](crates/kitsune_p2p_bin_data/CHANGELOG.md#0.2.0-beta-rc.0)

- Crate now exists

## [hdi-0.3.0-beta-rc.0](crates/hdi/CHANGELOG.md#0.3.0-beta-rc.0)

## [hdk\_derive-0.2.0-beta-rc.0](crates/hdk_derive/CHANGELOG.md#0.2.0-beta-rc.0)

## [holochain\_integrity\_types-0.2.0-beta-rc.0](crates/holochain_integrity_types/CHANGELOG.md#0.2.0-beta-rc.0)

## [kitsune\_p2p\_timestamp-0.2.0-beta-rc.0](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.2.0-beta-rc.0)

## [holo\_hash-0.2.0-beta-rc.0](crates/holo_hash/CHANGELOG.md#0.2.0-beta-rc.0)

## [kitsune\_p2p\_dht\_arc-0.2.0-beta-rc.0](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.2.0-beta-rc.0)

## [holochain\_trace-0.2.0-beta-rc.0](crates/holochain_trace/CHANGELOG.md#0.2.0-beta-rc.0)

## [fixt-0.2.0-beta-rc.0](crates/fixt/CHANGELOG.md#0.2.0-beta-rc.0)

# 20230126.223635

- First beta release

## [holochain\_cli-0.1.0](crates/holochain_cli/CHANGELOG.md#0.1.0)

## [holochain\_cli\_sandbox-0.1.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.1.0)

## [holochain\_cli\_bundle-0.1.0](crates/holochain_cli_bundle/CHANGELOG.md#0.1.0)

## [holochain-0.1.0](crates/holochain/CHANGELOG.md#0.1.0)

## [holochain\_websocket-0.1.0](crates/holochain_websocket/CHANGELOG.md#0.1.0)

## [holochain\_test\_wasm\_common-0.1.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.1.0)

## [holochain\_conductor\_api-0.1.0](crates/holochain_conductor_api/CHANGELOG.md#0.1.0)

## [holochain\_wasm\_test\_utils-0.1.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.1.0)

## [holochain\_cascade-0.1.0](crates/holochain_cascade/CHANGELOG.md#0.1.0)

## [holochain\_state-0.1.0](crates/holochain_state/CHANGELOG.md#0.1.0)

## [holochain\_p2p-0.1.0](crates/holochain_p2p/CHANGELOG.md#0.1.0)

## [holochain\_types-0.1.0](crates/holochain_types/CHANGELOG.md#0.1.0)

## [holochain\_keystore-0.1.0](crates/holochain_keystore/CHANGELOG.md#0.1.0)

## [holochain\_sqlite-0.1.0](crates/holochain_sqlite/CHANGELOG.md#0.1.0)

## [kitsune\_p2p-0.1.0](crates/kitsune_p2p/CHANGELOG.md#0.1.0)

## [kitsune\_p2p\_proxy-0.1.0](crates/kitsune_p2p_proxy/CHANGELOG.md#0.1.0)

## [kitsune\_p2p\_transport\_quic-0.1.0](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.1.0)

## [kitsune\_p2p\_mdns-0.1.0](crates/kitsune_p2p_mdns/CHANGELOG.md#0.1.0)

## [kitsune\_p2p\_fetch-0.1.0](crates/kitsune_p2p_fetch/CHANGELOG.md#0.1.0)

## [kitsune\_p2p\_types-0.1.0](crates/kitsune_p2p_types/CHANGELOG.md#0.1.0)

## [mr\_bundle-0.1.0](crates/mr_bundle/CHANGELOG.md#0.1.0)

## [holochain\_util-0.1.0](crates/holochain_util/CHANGELOG.md#0.1.0)

## [hdk-0.1.0](crates/hdk/CHANGELOG.md#0.1.0)

- Add note in HDK documentation about links not deduplicating. ([\#1791](https://github.com/holochain/holochain/pull/1791))

## [holochain\_zome\_types-0.1.0](crates/holochain_zome_types/CHANGELOG.md#0.1.0)

## [kitsune\_p2p\_dht-0.1.0](crates/kitsune_p2p_dht/CHANGELOG.md#0.1.0)

## [hdi-0.2.0](crates/hdi/CHANGELOG.md#0.2.0)

## [hdk\_derive-0.1.0](crates/hdk_derive/CHANGELOG.md#0.1.0)

## [holochain\_integrity\_types-0.1.0](crates/holochain_integrity_types/CHANGELOG.md#0.1.0)

## [kitsune\_p2p\_timestamp-0.1.0](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.1.0)

## [holo\_hash-0.1.0](crates/holo_hash/CHANGELOG.md#0.1.0)

## [kitsune\_p2p\_dht\_arc-0.1.0](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.1.0)

## [fixt-0.1.0](crates/fixt/CHANGELOG.md#0.1.0)

# 20230120.225800

## [holochain\_cli-0.1.0-beta-rc.4](crates/holochain_cli/CHANGELOG.md#0.1.0-beta-rc.4)

## [holochain-0.1.0-beta-rc.4](crates/holochain/CHANGELOG.md#0.1.0-beta-rc.4)

- Fix: Disabled clone cells are no longer started when conductor restarts. [\#1775](https://github.com/holochain/holochain/pull/1775)

## [holochain\_websocket-0.1.0-beta-rc.1](crates/holochain_websocket/CHANGELOG.md#0.1.0-beta-rc.1)

## [holochain\_test\_wasm\_common-0.1.0-beta-rc.3](crates/holochain_test_wasm_common/CHANGELOG.md#0.1.0-beta-rc.3)

## [holochain\_conductor\_api-0.1.0-beta-rc.4](crates/holochain_conductor_api/CHANGELOG.md#0.1.0-beta-rc.4)

- **BREAKING CHANGE**: `CreateCloneCell` returns `ClonedCell` instead of `InstalledCell`.
- **BREAKING CHANGE**: `EnableCloneCell` returns `ClonedCell` instead of `InstalledCell`.
- **BREAKING CHANGE**: Remove unused call `AdminRequest::StartApp`.
- **BREAKING CHANGE**: `Cell` is split up into `ProvisionedCell` and `ClonedCell`.
- **BREAKING CHANGE**: `CellInfo` variants are renamed to snake case during serde.
- Return additional field `agent_pub_key` in `AppInfo`.

## [holochain\_wasm\_test\_utils-0.1.0-beta-rc.3](crates/holochain_wasm_test_utils/CHANGELOG.md#0.1.0-beta-rc.3)

## [holochain\_cascade-0.1.0-beta-rc.3](crates/holochain_cascade/CHANGELOG.md#0.1.0-beta-rc.3)

## [holochain\_state-0.1.0-beta-rc.3](crates/holochain_state/CHANGELOG.md#0.1.0-beta-rc.3)

## [holochain\_p2p-0.1.0-beta-rc.3](crates/holochain_p2p/CHANGELOG.md#0.1.0-beta-rc.3)

## [holochain\_types-0.1.0-beta-rc.3](crates/holochain_types/CHANGELOG.md#0.1.0-beta-rc.3)

## [holochain\_keystore-0.1.0-beta-rc.3](crates/holochain_keystore/CHANGELOG.md#0.1.0-beta-rc.3)

## [holochain\_sqlite-0.1.0-beta-rc.3](crates/holochain_sqlite/CHANGELOG.md#0.1.0-beta-rc.3)

## [kitsune\_p2p-0.1.0-beta-rc.2](crates/kitsune_p2p/CHANGELOG.md#0.1.0-beta-rc.2)

## [kitsune\_p2p\_proxy-0.1.0-beta-rc.2](crates/kitsune_p2p_proxy/CHANGELOG.md#0.1.0-beta-rc.2)

## [kitsune\_p2p\_transport\_quic-0.1.0-beta-rc.2](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.1.0-beta-rc.2)

## [kitsune\_p2p\_fetch-0.1.0-beta-rc.1](crates/kitsune_p2p_fetch/CHANGELOG.md#0.1.0-beta-rc.1)

## [kitsune\_p2p\_types-0.1.0-beta-rc.2](crates/kitsune_p2p_types/CHANGELOG.md#0.1.0-beta-rc.2)

## [mr\_bundle-0.1.0-beta-rc.2](crates/mr_bundle/CHANGELOG.md#0.1.0-beta-rc.2)

- **BREAKING CHANGE:** The `resources` field of bundles was not properly set up for efficient serialization. Bundles built before this change must now be rebuilt. [\#1723](https://github.com/holochain/holochain/pull/1723)
  - Where the actual bytes of the resource were previously specified by a simple sequence of numbers, now a byte array is expected. For instance, in JavaScript, this is the difference between an Array and a Buffer.

## [hdk-0.1.0-beta-rc.3](crates/hdk/CHANGELOG.md#0.1.0-beta-rc.3)

- Fix typos and links in docs and add links to wasm examples.

## [holochain\_zome\_types-0.1.0-beta-rc.3](crates/holochain_zome_types/CHANGELOG.md#0.1.0-beta-rc.3)

- Added the `author` field to the `Link` struct for easy access after a `get_links` call.

## [hdi-0.2.0-beta-rc.3](crates/hdi/CHANGELOG.md#0.2.0-beta-rc.3)

## [hdk\_derive-0.1.0-beta-rc.3](crates/hdk_derive/CHANGELOG.md#0.1.0-beta-rc.3)

## [holochain\_integrity\_types-0.1.0-beta-rc.3](crates/holochain_integrity_types/CHANGELOG.md#0.1.0-beta-rc.3)

## [holo\_hash-0.1.0-beta-rc.2](crates/holo_hash/CHANGELOG.md#0.1.0-beta-rc.2)

# 20230117.165308

## [holochain\_cli-0.1.0-beta-rc.3](crates/holochain_cli/CHANGELOG.md#0.1.0-beta-rc.3)

## [holochain-0.1.0-beta-rc.3](crates/holochain/CHANGELOG.md#0.1.0-beta-rc.3)

- Fix: calling `emit_signal` from the `post_commit` callback caused a panic, this is now fixed [\#1749](https://github.com/holochain/holochain/pull/1749)
- Fixes problem where disabling and re-enabling an app causes all of its cells to become unresponsive to any `get*` requests. [\#1744](https://github.com/holochain/holochain/pull/1744)
- Fixes problem where a disabled cell can continue to respond to zome calls and transmit data until the conductor is restarted. [\#1761](https://github.com/holochain/holochain/pull/1761)
- Adds Ctrl+C handling, so that graceful conductor shutdown is possible. [\#1761](https://github.com/holochain/holochain/pull/1761)
- BREAKING CHANGE - Added zome name to the signal emitted when using `emit_signal`.

## [holochain\_test\_wasm\_common-0.1.0-beta-rc.2](crates/holochain_test_wasm_common/CHANGELOG.md#0.1.0-beta-rc.2)

## [holochain\_conductor\_api-0.1.0-beta-rc.3](crates/holochain_conductor_api/CHANGELOG.md#0.1.0-beta-rc.3)

## [holochain\_wasm\_test\_utils-0.1.0-beta-rc.2](crates/holochain_wasm_test_utils/CHANGELOG.md#0.1.0-beta-rc.2)

## [holochain\_cascade-0.1.0-beta-rc.2](crates/holochain_cascade/CHANGELOG.md#0.1.0-beta-rc.2)

## [holochain\_state-0.1.0-beta-rc.2](crates/holochain_state/CHANGELOG.md#0.1.0-beta-rc.2)

## [holochain\_p2p-0.1.0-beta-rc.2](crates/holochain_p2p/CHANGELOG.md#0.1.0-beta-rc.2)

## [holochain\_types-0.1.0-beta-rc.2](crates/holochain_types/CHANGELOG.md#0.1.0-beta-rc.2)

- BREAKING CHANGE - Added zome name to the signal emitted when using `emit_signal`.

## [holochain\_keystore-0.1.0-beta-rc.2](crates/holochain_keystore/CHANGELOG.md#0.1.0-beta-rc.2)

## [holochain\_sqlite-0.1.0-beta-rc.2](crates/holochain_sqlite/CHANGELOG.md#0.1.0-beta-rc.2)

## [kitsune\_p2p-0.1.0-beta-rc.1](crates/kitsune_p2p/CHANGELOG.md#0.1.0-beta-rc.1)

- Fixes some bad logic around leaving spaces, which can cause problems upon rejoining [\#1744](https://github.com/holochain/holochain/pull/1744)
  - When an agent leaves a space, an `AgentInfoSigned` with an empty arc is published before leaving. Previously, this empty-arc agent info was also persisted to the database, but this is inappropriate because upon rejoining, they will start with an empty arc. Now, the agent info is removed from the database altogether upon leaving.

## [kitsune\_p2p\_proxy-0.1.0-beta-rc.1](crates/kitsune_p2p_proxy/CHANGELOG.md#0.1.0-beta-rc.1)

## [kitsune\_p2p\_transport\_quic-0.1.0-beta-rc.1](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.1.0-beta-rc.1)

## [kitsune\_p2p\_fetch-0.1.0-beta-rc.0](crates/kitsune_p2p_fetch/CHANGELOG.md#0.1.0-beta-rc.0)

## [kitsune\_p2p\_types-0.1.0-beta-rc.1](crates/kitsune_p2p_types/CHANGELOG.md#0.1.0-beta-rc.1)

## [mr\_bundle-0.1.0-beta-rc.1](crates/mr_bundle/CHANGELOG.md#0.1.0-beta-rc.1)

## [hdk-0.1.0-beta-rc.2](crates/hdk/CHANGELOG.md#0.1.0-beta-rc.2)

## [holochain\_zome\_types-0.1.0-beta-rc.2](crates/holochain_zome_types/CHANGELOG.md#0.1.0-beta-rc.2)

## [kitsune\_p2p\_dht-0.1.0-beta-rc.1](crates/kitsune_p2p_dht/CHANGELOG.md#0.1.0-beta-rc.1)

## [hdi-0.2.0-beta-rc.2](crates/hdi/CHANGELOG.md#0.2.0-beta-rc.2)

## [hdk\_derive-0.1.0-beta-rc.2](crates/hdk_derive/CHANGELOG.md#0.1.0-beta-rc.2)

## [holochain\_integrity\_types-0.1.0-beta-rc.2](crates/holochain_integrity_types/CHANGELOG.md#0.1.0-beta-rc.2)

## [kitsune\_p2p\_timestamp-0.1.0-beta-rc.1](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.1.0-beta-rc.1)

## [holo\_hash-0.1.0-beta-rc.1](crates/holo_hash/CHANGELOG.md#0.1.0-beta-rc.1)

## [kitsune\_p2p\_dht\_arc-0.1.0-beta-rc.1](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.1.0-beta-rc.1)

## [fixt-0.1.0-beta-rc.1](crates/fixt/CHANGELOG.md#0.1.0-beta-rc.1)

# 20221223.034701

## [holochain\_cli-0.1.0-beta-rc.2](crates/holochain_cli/CHANGELOG.md#0.1.0-beta-rc.2)

## [holochain-0.1.0-beta-rc.2](crates/holochain/CHANGELOG.md#0.1.0-beta-rc.2)

## [holochain\_test\_wasm\_common-0.1.0-beta-rc.1](crates/holochain_test_wasm_common/CHANGELOG.md#0.1.0-beta-rc.1)

## [holochain\_conductor\_api-0.1.0-beta-rc.2](crates/holochain_conductor_api/CHANGELOG.md#0.1.0-beta-rc.2)

## [holochain\_wasm\_test\_utils-0.1.0-beta-rc.1](crates/holochain_wasm_test_utils/CHANGELOG.md#0.1.0-beta-rc.1)

## [holochain\_cascade-0.1.0-beta-rc.1](crates/holochain_cascade/CHANGELOG.md#0.1.0-beta-rc.1)

## [holochain\_state-0.1.0-beta-rc.1](crates/holochain_state/CHANGELOG.md#0.1.0-beta-rc.1)

## [holochain\_p2p-0.1.0-beta-rc.1](crates/holochain_p2p/CHANGELOG.md#0.1.0-beta-rc.1)

## [holochain\_types-0.1.0-beta-rc.1](crates/holochain_types/CHANGELOG.md#0.1.0-beta-rc.1)

## [holochain\_keystore-0.1.0-beta-rc.1](crates/holochain_keystore/CHANGELOG.md#0.1.0-beta-rc.1)

## [holochain\_sqlite-0.1.0-beta-rc.1](crates/holochain_sqlite/CHANGELOG.md#0.1.0-beta-rc.1)

## [hdk-0.1.0-beta-rc.1](crates/hdk/CHANGELOG.md#0.1.0-beta-rc.1)

## [holochain\_zome\_types-0.1.0-beta-rc.1](crates/holochain_zome_types/CHANGELOG.md#0.1.0-beta-rc.1)

## [hdi-0.2.0-beta-rc.1](crates/hdi/CHANGELOG.md#0.2.0-beta-rc.1)

## [hdk\_derive-0.1.0-beta-rc.1](crates/hdk_derive/CHANGELOG.md#0.1.0-beta-rc.1)

## [holochain\_integrity\_types-0.1.0-beta-rc.1](crates/holochain_integrity_types/CHANGELOG.md#0.1.0-beta-rc.1)

- **BREAKING CHANGE**: Updated capability grant structure `GrantedFunctions` to be an enum with `All` for allowing all zomes all functions to be called, along with `Listed` to specify a zome and function as before. [\#1732](https://github.com/holochain/holochain/pull/1732)

# 20221216.210935

## [holochain\_cli-0.1.0-beta-rc.1](crates/holochain_cli/CHANGELOG.md#0.1.0-beta-rc.1)

## [holochain-0.1.0-beta-rc.1](crates/holochain/CHANGELOG.md#0.1.0-beta-rc.1)

## [holochain\_conductor\_api-0.1.0-beta-rc.1](crates/holochain_conductor_api/CHANGELOG.md#0.1.0-beta-rc.1)

- Fix error while installing app and return app info of newly installed app. [\#1725](https://github.com/holochain/holochain/pull/1725)

# 20221215.173657

- Breaking: Improves Op::to\_type helper to make action info more ergonomic in validation

## [holochain\_cli-0.1.0-beta-rc.0](crates/holochain_cli/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain\_cli\_sandbox-0.1.0-beta-rc.0](crates/holochain_cli_sandbox/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain\_cli\_bundle-0.1.0-beta-rc.0](crates/holochain_cli_bundle/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain-0.1.0-beta-rc.0](crates/holochain/CHANGELOG.md#0.1.0-beta-rc.0)

- All zome calls must now be signed by the provenance, the signature is of the hash of the unsigned zome call, a unique nonce and expiry is also required [1510](https://github.com/holochain/holochain/pull/1510/files)

## [holochain\_websocket-0.1.0-beta-rc.0](crates/holochain_websocket/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain\_test\_wasm\_common-0.1.0-beta-rc.0](crates/holochain_test_wasm_common/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain\_conductor\_api-0.1.0-beta-rc.0](crates/holochain_conductor_api/CHANGELOG.md#0.1.0-beta-rc.0)

- **BREAKING CHANGE**: Remove deprecated Admin and App API calls.

- **BREAKING CHANGE**: Remove call `InstallApp`.

- **BREAKING CHANGE**: Rename `InstallAppBundle` to `InstallApp`.

- **BREAKING CHANGE**: Rename `ZomeCall` to `CallZome`. [\#1707](https://github.com/holochain/holochain/pull/1707)

- **BREAKING CHANGE**: Rename ArchiveCloneCell to DisableCloneCell.

- **BREAKING CHANGE**: Rename RestoreArchivedCloneCell to EnableCloneCell.

- **BREAKING CHANGE**: Move EnableCloneCell to App API.

- **BREAKING CHANGE**: Refactor DeleteCloneCell to delete a single disabled clone cell. [\#1704](https://github.com/holochain/holochain/pull/1704)

- **BREAKING CHANGE**: Refactor `AppInfo` to return all cells and DNA modifiers.

- **BREAKING CHANGE**: Rename `RequestAgentInfo` to `AgentInfo`. [\#1719](https://github.com/holochain/holochain/pull/1719)

## [holochain\_wasm\_test\_utils-0.1.0-beta-rc.0](crates/holochain_wasm_test_utils/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain\_cascade-0.1.0-beta-rc.0](crates/holochain_cascade/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain\_state-0.1.0-beta-rc.0](crates/holochain_state/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain\_p2p-0.1.0-beta-rc.0](crates/holochain_p2p/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain\_types-0.1.0-beta-rc.0](crates/holochain_types/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain\_keystore-0.1.0-beta-rc.0](crates/holochain_keystore/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain\_sqlite-0.1.0-beta-rc.0](crates/holochain_sqlite/CHANGELOG.md#0.1.0-beta-rc.0)

## [kitsune\_p2p-0.1.0-beta-rc.0](crates/kitsune_p2p/CHANGELOG.md#0.1.0-beta-rc.0)

- **BREAKING CHANGE:** The gossip and publishing algorithms have undergone a significant rework, making this version incompatible with previous versions. Rather than gossiping and publishing entire Ops, only hashes are sent, which the recipient uses to maintain a queue of items which need to be fetched from various other sources on the DHT. This allows for finer-grained control over receiving Ops from multiple sources, and allows each node to manage their own incoming data flow. [\#1662](https://github.com/holochain/holochain/pull/1662)
- **BREAKING CHANGE:** `AppRequest::GossipInfo` is renamed to `AppRequest::NetworkInfo`, and the fields have changed. Since ops are no longer sent during gossip, there is no way to track overall gossip progress over a discrete time interval. There is now only a description of the total number of ops and total number of bytes waiting to be received. As ops are received, these numbers decrement.

## [kitsune\_p2p\_proxy-0.1.0-beta-rc.0](crates/kitsune_p2p_proxy/CHANGELOG.md#0.1.0-beta-rc.0)

## [kitsune\_p2p\_transport\_quic-0.1.0-beta-rc.0](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.1.0-beta-rc.0)

## [kitsune\_p2p\_mdns-0.1.0-beta-rc.0](crates/kitsune_p2p_mdns/CHANGELOG.md#0.1.0-beta-rc.0)

## [kitsune\_p2p\_fetch-0.0.1](crates/kitsune_p2p_fetch/CHANGELOG.md#0.0.1)

## [kitsune\_p2p\_types-0.1.0-beta-rc.0](crates/kitsune_p2p_types/CHANGELOG.md#0.1.0-beta-rc.0)

## [mr\_bundle-0.1.0-beta-rc.0](crates/mr_bundle/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain\_util-0.1.0-beta-rc.0](crates/holochain_util/CHANGELOG.md#0.1.0-beta-rc.0)

## [hdk-0.1.0-beta-rc.0](crates/hdk/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain\_zome\_types-0.1.0-beta-rc.0](crates/holochain_zome_types/CHANGELOG.md#0.1.0-beta-rc.0)

## [kitsune\_p2p\_dht-0.1.0-beta-rc.0](crates/kitsune_p2p_dht/CHANGELOG.md#0.1.0-beta-rc.0)

## [hdi-0.2.0-beta-rc.0](crates/hdi/CHANGELOG.md#0.2.0-beta-rc.0)

## [hdk\_derive-0.1.0-beta-rc.0](crates/hdk_derive/CHANGELOG.md#0.1.0-beta-rc.0)

## [holochain\_integrity\_types-0.1.0-beta-rc.0](crates/holochain_integrity_types/CHANGELOG.md#0.1.0-beta-rc.0)

## [kitsune\_p2p\_timestamp-0.1.0-beta-rc.0](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.1.0-beta-rc.0)

## [holo\_hash-0.1.0-beta-rc.0](crates/holo_hash/CHANGELOG.md#0.1.0-beta-rc.0)

## [kitsune\_p2p\_dht\_arc-0.1.0-beta-rc.0](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.1.0-beta-rc.0)

## [fixt-0.1.0-beta-rc.0](crates/fixt/CHANGELOG.md#0.1.0-beta-rc.0)

# 20221207.011003

## [holochain\_cli-0.0.71](crates/holochain_cli/CHANGELOG.md#0.0.71)

- Added handling of `hc` extensions. This allows for existing executables in the system whose names match `hc-<COMMAND>` to be executed with `hc <COMMAND>`.

# 20221130.011217

## [holochain\_cli-0.0.70](crates/holochain_cli/CHANGELOG.md#0.0.70)

## [holochain\_cli\_sandbox-0.0.66](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.66)

## [holochain\_cli\_bundle-0.0.65](crates/holochain_cli_bundle/CHANGELOG.md#0.0.65)

## [holochain-0.0.175](crates/holochain/CHANGELOG.md#0.0.175)

- BREAKING CHANGE - `ZomeId` and `zome_id` renamed to `ZomeIndex` and `zome_index` [\#1667](https://github.com/holochain/holochain/pull/1667)
- BREAKING CHANGE - `AppEntryType.id` renamed to `AppEntryType.entry_index` [\#1667](https://github.com/holochain/holochain/pull/1667)
- BREAKING CHANGE - `AppEntryType` renamed to `AppEntryDef` [\#1667](https://github.com/holochain/holochain/pull/1667)
- BREAKING CHANGE - `AppEntryDefName` renamed to `AppEntryName` [\#1667](https://github.com/holochain/holochain/pull/1667)
- BREAKING CHANGE - `AppRoleId` renamed to `RoleName` [\#1667](https://github.com/holochain/holochain/pull/1667)

## [holochain\_test\_wasm\_common-0.0.64](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.64)

## [holochain\_conductor\_api-0.0.72](crates/holochain_conductor_api/CHANGELOG.md#0.0.72)

## [holochain\_wasm\_test\_utils-0.0.71](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.71)

## [holochain\_cascade-0.0.74](crates/holochain_cascade/CHANGELOG.md#0.0.74)

## [holochain\_state-0.0.72](crates/holochain_state/CHANGELOG.md#0.0.72)

## [holochain\_p2p-0.0.69](crates/holochain_p2p/CHANGELOG.md#0.0.69)

## [holochain\_types-0.0.69](crates/holochain_types/CHANGELOG.md#0.0.69)

## [holochain\_keystore-0.0.67](crates/holochain_keystore/CHANGELOG.md#0.0.67)

## [holochain\_sqlite-0.0.66](crates/holochain_sqlite/CHANGELOG.md#0.0.66)

## [mr\_bundle-0.0.20](crates/mr_bundle/CHANGELOG.md#0.0.20)

## [hdk-0.0.163](crates/hdk/CHANGELOG.md#0.0.163)

## [holochain\_zome\_types-0.0.58](crates/holochain_zome_types/CHANGELOG.md#0.0.58)

## [hdi-0.1.10](crates/hdi/CHANGELOG.md#0.1.10)

## [hdk\_derive-0.0.56](crates/hdk_derive/CHANGELOG.md#0.0.56)

## [holochain\_integrity\_types-0.0.25](crates/holochain_integrity_types/CHANGELOG.md#0.0.25)

# 20221123.011302

## [holochain\_cli-0.0.69](crates/holochain_cli/CHANGELOG.md#0.0.69)

## [holochain\_cli\_sandbox-0.0.65](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.65)

## [holochain\_cli\_bundle-0.0.64](crates/holochain_cli_bundle/CHANGELOG.md#0.0.64)

## [holochain-0.0.174](crates/holochain/CHANGELOG.md#0.0.174)

- BREAKING CHANGE - The max entry size has been lowered to 4MB (strictly 4,000,000 bytes) [\#1659](https://github.com/holochain/holochain/pull/1659)
- BREAKING CHANGE - `emit_signal` permissions are changed so that it can be called during `post_commit`, which previously was not allowed [\#1661](https://github.com/holochain/holochain/pull/1661)

## [holochain\_test\_wasm\_common-0.0.63](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.63)

## [holochain\_conductor\_api-0.0.71](crates/holochain_conductor_api/CHANGELOG.md#0.0.71)

## [holochain\_wasm\_test\_utils-0.0.70](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.70)

## [holochain\_cascade-0.0.73](crates/holochain_cascade/CHANGELOG.md#0.0.73)

## [holochain\_state-0.0.71](crates/holochain_state/CHANGELOG.md#0.0.71)

## [holochain\_p2p-0.0.68](crates/holochain_p2p/CHANGELOG.md#0.0.68)

## [holochain\_types-0.0.68](crates/holochain_types/CHANGELOG.md#0.0.68)

## [holochain\_keystore-0.0.66](crates/holochain_keystore/CHANGELOG.md#0.0.66)

## [holochain\_sqlite-0.0.65](crates/holochain_sqlite/CHANGELOG.md#0.0.65)

## [kitsune\_p2p-0.0.52](crates/kitsune_p2p/CHANGELOG.md#0.0.52)

- The soft maximum gossip batch size has been lowered to 1MB (entries larger than this will just be in a batch alone), and the default timeouts have been increased from 30 seconds to 60 seconds. This is NOT a breaking change, though the usefulness is negated unless the majority of peers are running with the same settings.  [\#1659](https://github.com/holochain/holochain/pull/1659)

## [kitsune\_p2p\_proxy-0.0.39](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.39)

## [kitsune\_p2p\_transport\_quic-0.0.39](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.39)

## [kitsune\_p2p\_types-0.0.39](crates/kitsune_p2p_types/CHANGELOG.md#0.0.39)

## [mr\_bundle-0.0.19](crates/mr_bundle/CHANGELOG.md#0.0.19)

## [hdk-0.0.162](crates/hdk/CHANGELOG.md#0.0.162)

## [holochain\_zome\_types-0.0.57](crates/holochain_zome_types/CHANGELOG.md#0.0.57)

## [kitsune\_p2p\_dht-0.0.11](crates/kitsune_p2p_dht/CHANGELOG.md#0.0.11)

## [hdi-0.1.9](crates/hdi/CHANGELOG.md#0.1.9)

## [hdk\_derive-0.0.55](crates/hdk_derive/CHANGELOG.md#0.0.55)

## [holochain\_integrity\_types-0.0.24](crates/holochain_integrity_types/CHANGELOG.md#0.0.24)

## [kitsune\_p2p\_timestamp-0.0.15](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.0.15)

# 20221116.012050

## [holochain\_cli-0.0.68](crates/holochain_cli/CHANGELOG.md#0.0.68)

## [holochain\_cli\_sandbox-0.0.64](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.64)

## [holochain\_cli\_bundle-0.0.63](crates/holochain_cli_bundle/CHANGELOG.md#0.0.63)

## [holochain-0.0.173](crates/holochain/CHANGELOG.md#0.0.173)

## [holochain\_test\_wasm\_common-0.0.62](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.62)

## [holochain\_conductor\_api-0.0.70](crates/holochain_conductor_api/CHANGELOG.md#0.0.70)

## [holochain\_wasm\_test\_utils-0.0.69](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.69)

## [holochain\_cascade-0.0.72](crates/holochain_cascade/CHANGELOG.md#0.0.72)

## [holochain\_state-0.0.70](crates/holochain_state/CHANGELOG.md#0.0.70)

## [holochain\_p2p-0.0.67](crates/holochain_p2p/CHANGELOG.md#0.0.67)

## [holochain\_types-0.0.67](crates/holochain_types/CHANGELOG.md#0.0.67)

## [holochain\_keystore-0.0.65](crates/holochain_keystore/CHANGELOG.md#0.0.65)

## [holochain\_sqlite-0.0.64](crates/holochain_sqlite/CHANGELOG.md#0.0.64)

## [kitsune\_p2p-0.0.51](crates/kitsune_p2p/CHANGELOG.md#0.0.51)

- `rpc_multi` now only actually makes a single request. This greatly simplifies the code path and eliminates a source of network bandwidth congestion, but removes the redundancy of aggregating the results of multiple peers. [\#1651](https://github.com/holochain/holochain/pull/1651)

## [kitsune\_p2p\_proxy-0.0.38](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.38)

## [kitsune\_p2p\_transport\_quic-0.0.38](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.38)

## [kitsune\_p2p\_types-0.0.38](crates/kitsune_p2p_types/CHANGELOG.md#0.0.38)

## [mr\_bundle-0.0.18](crates/mr_bundle/CHANGELOG.md#0.0.18)

## [holochain\_util-0.0.13](crates/holochain_util/CHANGELOG.md#0.0.13)

## [hdk-0.0.161](crates/hdk/CHANGELOG.md#0.0.161)

## [holochain\_zome\_types-0.0.56](crates/holochain_zome_types/CHANGELOG.md#0.0.56)

## [kitsune\_p2p\_dht-0.0.10](crates/kitsune_p2p_dht/CHANGELOG.md#0.0.10)

# 20221109.012313

## [holochain\_cli-0.0.67](crates/holochain_cli/CHANGELOG.md#0.0.67)

## [holochain\_cli\_sandbox-0.0.63](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.63)

## [holochain\_cli\_bundle-0.0.62](crates/holochain_cli_bundle/CHANGELOG.md#0.0.62)

## [holochain-0.0.172](crates/holochain/CHANGELOG.md#0.0.172)

- BREAKING CHANGE - Update wasmer crate dependency [\#1620](https://github.com/holochain/holochain/pull/1620)

## [holochain\_test\_wasm\_common-0.0.61](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.61)

## [holochain\_conductor\_api-0.0.69](crates/holochain_conductor_api/CHANGELOG.md#0.0.69)

## [holochain\_wasm\_test\_utils-0.0.68](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.68)

## [holochain\_cascade-0.0.71](crates/holochain_cascade/CHANGELOG.md#0.0.71)

## [holochain\_state-0.0.69](crates/holochain_state/CHANGELOG.md#0.0.69)

## [holochain\_p2p-0.0.66](crates/holochain_p2p/CHANGELOG.md#0.0.66)

## [holochain\_types-0.0.66](crates/holochain_types/CHANGELOG.md#0.0.66)

## [holochain\_keystore-0.0.64](crates/holochain_keystore/CHANGELOG.md#0.0.64)

## [holochain\_sqlite-0.0.63](crates/holochain_sqlite/CHANGELOG.md#0.0.63)

## [hdk-0.0.160](crates/hdk/CHANGELOG.md#0.0.160)

## [holochain\_zome\_types-0.0.55](crates/holochain_zome_types/CHANGELOG.md#0.0.55)

**BREAKING CHANGE**: Rename `AuthorizeZomeCallSigningKey` to `GrantZomeCallCapability` & remove parameter `provenance`. [\#1647](https://github.com/holochain/holochain/pull/1647)

## [hdi-0.1.8](crates/hdi/CHANGELOG.md#0.1.8)

## [hdk\_derive-0.0.54](crates/hdk_derive/CHANGELOG.md#0.0.54)

# 20221103.145333

## [holochain\_cli-0.0.66](crates/holochain_cli/CHANGELOG.md#0.0.66)

## [holochain\_cli\_sandbox-0.0.62](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.62)

## [holochain\_cli\_bundle-0.0.61](crates/holochain_cli_bundle/CHANGELOG.md#0.0.61)

## [holochain-0.0.171](crates/holochain/CHANGELOG.md#0.0.171)

## [holochain\_test\_wasm\_common-0.0.60](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.60)

## [holochain\_conductor\_api-0.0.68](crates/holochain_conductor_api/CHANGELOG.md#0.0.68)

## [holochain\_wasm\_test\_utils-0.0.67](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.67)

## [holochain\_cascade-0.0.70](crates/holochain_cascade/CHANGELOG.md#0.0.70)

## [holochain\_state-0.0.68](crates/holochain_state/CHANGELOG.md#0.0.68)

## [holochain\_p2p-0.0.65](crates/holochain_p2p/CHANGELOG.md#0.0.65)

## [holochain\_types-0.0.65](crates/holochain_types/CHANGELOG.md#0.0.65)

- Fixed a bug where DNA modifiers specified in a hApp manifest would not be respected when specifying a `network_seed` in a `InstallAppBundlePayload`. [\#1642](https://github.com/holochain/holochain/pull/1642)

## [holochain\_keystore-0.0.63](crates/holochain_keystore/CHANGELOG.md#0.0.63)

## [holochain\_sqlite-0.0.62](crates/holochain_sqlite/CHANGELOG.md#0.0.62)

## [hdk-0.0.159](crates/hdk/CHANGELOG.md#0.0.159)

## [holochain\_zome\_types-0.0.54](crates/holochain_zome_types/CHANGELOG.md#0.0.54)

# 20221102.014648

## [holochain\_cli-0.0.65](crates/holochain_cli/CHANGELOG.md#0.0.65)

## [holochain\_cli\_sandbox-0.0.61](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.61)

## [holochain\_cli\_bundle-0.0.60](crates/holochain_cli_bundle/CHANGELOG.md#0.0.60)

## [holochain-0.0.170](crates/holochain/CHANGELOG.md#0.0.170)

- Add call to authorize a zome call signing key to Admin API [\#1641](https://github.com/holochain/holochain/pull/1641)
- Add call to request DNA definition to Admin API [\#1641](https://github.com/holochain/holochain/pull/1641)

## [holochain\_test\_wasm\_common-0.0.59](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.59)

## [holochain\_conductor\_api-0.0.67](crates/holochain_conductor_api/CHANGELOG.md#0.0.67)

## [holochain\_wasm\_test\_utils-0.0.66](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.66)

## [holochain\_cascade-0.0.69](crates/holochain_cascade/CHANGELOG.md#0.0.69)

## [holochain\_state-0.0.67](crates/holochain_state/CHANGELOG.md#0.0.67)

## [holochain\_p2p-0.0.64](crates/holochain_p2p/CHANGELOG.md#0.0.64)

## [holochain\_types-0.0.64](crates/holochain_types/CHANGELOG.md#0.0.64)

## [holochain\_keystore-0.0.62](crates/holochain_keystore/CHANGELOG.md#0.0.62)

## [holochain\_sqlite-0.0.61](crates/holochain_sqlite/CHANGELOG.md#0.0.61)

## [hdk-0.0.158](crates/hdk/CHANGELOG.md#0.0.158)

## [holochain\_zome\_types-0.0.53](crates/holochain_zome_types/CHANGELOG.md#0.0.53)

## [hdi-0.1.7](crates/hdi/CHANGELOG.md#0.1.7)

## [hdk\_derive-0.0.53](crates/hdk_derive/CHANGELOG.md#0.0.53)

## [holochain\_integrity\_types-0.0.23](crates/holochain_integrity_types/CHANGELOG.md#0.0.23)

## [holo\_hash-0.0.35](crates/holo_hash/CHANGELOG.md#0.0.35)

# 20221026.192152

## [holochain\_cli-0.0.64](crates/holochain_cli/CHANGELOG.md#0.0.64)

## [holochain\_cli\_sandbox-0.0.60](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.60)

## [holochain\_cli\_bundle-0.0.59](crates/holochain_cli_bundle/CHANGELOG.md#0.0.59)

- Adds `--recursive` command to `hc web-app pack` and `hc app pack` which packs all bundled dependencies for the given manifest. So `hc app pack ./workdir --recursive` will first go to each of the DNA manifests which have their location specified as bundled in the app manifest, pack each of them, and finally pack the app itself. `hc web-app pack ./workdir --recursive` will first pack the app recursively first if specified as bundled, and then pack the web-app manifest itself.

## [holochain-0.0.169](crates/holochain/CHANGELOG.md#0.0.169)

## [holochain\_test\_wasm\_common-0.0.58](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.58)

## [holochain\_conductor\_api-0.0.66](crates/holochain_conductor_api/CHANGELOG.md#0.0.66)

## [holochain\_wasm\_test\_utils-0.0.65](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.65)

## [holochain\_cascade-0.0.68](crates/holochain_cascade/CHANGELOG.md#0.0.68)

## [holochain\_state-0.0.66](crates/holochain_state/CHANGELOG.md#0.0.66)

## [holochain\_p2p-0.0.63](crates/holochain_p2p/CHANGELOG.md#0.0.63)

## [holochain\_types-0.0.63](crates/holochain_types/CHANGELOG.md#0.0.63)

## [holochain\_keystore-0.0.61](crates/holochain_keystore/CHANGELOG.md#0.0.61)

## [holochain\_sqlite-0.0.60](crates/holochain_sqlite/CHANGELOG.md#0.0.60)

## [kitsune\_p2p-0.0.50](crates/kitsune_p2p/CHANGELOG.md#0.0.50)

## [kitsune\_p2p\_proxy-0.0.37](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.37)

## [kitsune\_p2p\_transport\_quic-0.0.37](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.37)

## [kitsune\_p2p\_types-0.0.37](crates/kitsune_p2p_types/CHANGELOG.md#0.0.37)

## [hdk-0.0.157](crates/hdk/CHANGELOG.md#0.0.157)

- Pin the *hdi* dependency version. [\#1605](https://github.com/holochain/holochain/pull/1605)

## [holochain\_zome\_types-0.0.52](crates/holochain_zome_types/CHANGELOG.md#0.0.52)

## [kitsune\_p2p\_dht-0.0.9](crates/kitsune_p2p_dht/CHANGELOG.md#0.0.9)

## [hdi-0.1.6](crates/hdi/CHANGELOG.md#0.1.6)

## [hdk\_derive-0.0.52](crates/hdk_derive/CHANGELOG.md#0.0.52)

## [holochain\_integrity\_types-0.0.22](crates/holochain_integrity_types/CHANGELOG.md#0.0.22)

# 20221019.014538

## [holochain\_cli-0.0.63](crates/holochain_cli/CHANGELOG.md#0.0.63)

## [holochain\_cli\_sandbox-0.0.59](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.59)

## [holochain\_cli\_bundle-0.0.58](crates/holochain_cli_bundle/CHANGELOG.md#0.0.58)

- Adds experimental `--raw` command to hc unpack commands (e.g. `hc dna unpack`) which allows an invalid manifest to still be unpacked. This can help to “salvage” a bundle which is no longer compatible with the current Holochain version, correcting the manifest so that it can be re-packed into a valid bundle.

## [holochain-0.0.168](crates/holochain/CHANGELOG.md#0.0.168)

- Fixes bug that causes crash when starting a conductor with a clone cell installed

## [holochain\_test\_wasm\_common-0.0.57](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.57)

## [holochain\_conductor\_api-0.0.65](crates/holochain_conductor_api/CHANGELOG.md#0.0.65)

## [holochain\_wasm\_test\_utils-0.0.64](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.64)

## [holochain\_cascade-0.0.67](crates/holochain_cascade/CHANGELOG.md#0.0.67)

## [holochain\_state-0.0.65](crates/holochain_state/CHANGELOG.md#0.0.65)

## [holochain\_p2p-0.0.62](crates/holochain_p2p/CHANGELOG.md#0.0.62)

## [holochain\_types-0.0.62](crates/holochain_types/CHANGELOG.md#0.0.62)

## [mr\_bundle-0.0.17](crates/mr_bundle/CHANGELOG.md#0.0.17)

## [hdk-0.0.156](crates/hdk/CHANGELOG.md#0.0.156)

## [hdi-0.1.5](crates/hdi/CHANGELOG.md#0.1.5)

# 20221012.015828

## [holochain\_cli-0.0.62](crates/holochain_cli/CHANGELOG.md#0.0.62)

## [holochain\_cli\_sandbox-0.0.58](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.58)

## [holochain\_cli\_bundle-0.0.57](crates/holochain_cli_bundle/CHANGELOG.md#0.0.57)

## [holochain-0.0.167](crates/holochain/CHANGELOG.md#0.0.167)

- Adds `SweetConductorConfig`, which adds a few builder methods for constructing variations of the standard ConductorConfig

## [holochain\_conductor\_api-0.0.64](crates/holochain_conductor_api/CHANGELOG.md#0.0.64)

## [holochain\_wasm\_test\_utils-0.0.63](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.63)

## [holochain\_cascade-0.0.66](crates/holochain_cascade/CHANGELOG.md#0.0.66)

## [holochain\_state-0.0.64](crates/holochain_state/CHANGELOG.md#0.0.64)

## [holochain\_p2p-0.0.61](crates/holochain_p2p/CHANGELOG.md#0.0.61)

## [holochain\_types-0.0.61](crates/holochain_types/CHANGELOG.md#0.0.61)

- Added `WebAppManifestCurrentBuilder` and exposed it.

## [holochain\_keystore-0.0.60](crates/holochain_keystore/CHANGELOG.md#0.0.60)

## [holochain\_sqlite-0.0.59](crates/holochain_sqlite/CHANGELOG.md#0.0.59)

## [kitsune\_p2p-0.0.49](crates/kitsune_p2p/CHANGELOG.md#0.0.49)

# 20221005.164304

## [holochain\_cli-0.0.61](crates/holochain_cli/CHANGELOG.md#0.0.61)

## [holochain\_cli\_sandbox-0.0.57](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.57)

## [holochain\_cli\_bundle-0.0.56](crates/holochain_cli_bundle/CHANGELOG.md#0.0.56)

## [holochain-0.0.166](crates/holochain/CHANGELOG.md#0.0.166)

- Fix restore clone cell by cell id. This used to fail with a “CloneCellNotFound” error. [\#1603](https://github.com/holochain/holochain/pull/1603)

## [holochain\_test\_wasm\_common-0.0.56](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.56)

## [holochain\_conductor\_api-0.0.63](crates/holochain_conductor_api/CHANGELOG.md#0.0.63)

## [holochain\_wasm\_test\_utils-0.0.62](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.62)

## [holochain\_cascade-0.0.65](crates/holochain_cascade/CHANGELOG.md#0.0.65)

## [holochain\_state-0.0.63](crates/holochain_state/CHANGELOG.md#0.0.63)

## [holochain\_p2p-0.0.60](crates/holochain_p2p/CHANGELOG.md#0.0.60)

## [holochain\_types-0.0.60](crates/holochain_types/CHANGELOG.md#0.0.60)

## [holochain\_keystore-0.0.59](crates/holochain_keystore/CHANGELOG.md#0.0.59)

## [holochain\_sqlite-0.0.58](crates/holochain_sqlite/CHANGELOG.md#0.0.58)

## [hdk-0.0.155](crates/hdk/CHANGELOG.md#0.0.155)

## [holochain\_zome\_types-0.0.51](crates/holochain_zome_types/CHANGELOG.md#0.0.51)

## [hdi-0.1.4](crates/hdi/CHANGELOG.md#0.1.4)

## [hdk\_derive-0.0.51](crates/hdk_derive/CHANGELOG.md#0.0.51)

## [holochain\_integrity\_types-0.0.21](crates/holochain_integrity_types/CHANGELOG.md#0.0.21)

## [holo\_hash-0.0.34](crates/holo_hash/CHANGELOG.md#0.0.34)

# 20220930.014733

## [holochain\_cli-0.0.60](crates/holochain_cli/CHANGELOG.md#0.0.60)

## [holochain\_cli\_sandbox-0.0.56](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.56)

## [holochain\_cli\_bundle-0.0.55](crates/holochain_cli_bundle/CHANGELOG.md#0.0.55)

## [holochain-0.0.165](crates/holochain/CHANGELOG.md#0.0.165)

- Revert requiring DNA modifiers when registering a DNA. These modifiers were optional before and were made mandatory by accident.

## [holochain\_conductor\_api-0.0.62](crates/holochain_conductor_api/CHANGELOG.md#0.0.62)

## [holochain\_wasm\_test\_utils-0.0.61](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.61)

## [holochain\_cascade-0.0.64](crates/holochain_cascade/CHANGELOG.md#0.0.64)

## [holochain\_state-0.0.62](crates/holochain_state/CHANGELOG.md#0.0.62)

## [holochain\_p2p-0.0.59](crates/holochain_p2p/CHANGELOG.md#0.0.59)

## [holochain\_types-0.0.59](crates/holochain_types/CHANGELOG.md#0.0.59)

## [holochain\_keystore-0.0.58](crates/holochain_keystore/CHANGELOG.md#0.0.58)

## [holochain\_sqlite-0.0.57](crates/holochain_sqlite/CHANGELOG.md#0.0.57)

## [kitsune\_p2p-0.0.48](crates/kitsune_p2p/CHANGELOG.md#0.0.48)

## [kitsune\_p2p\_proxy-0.0.36](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.36)

## [kitsune\_p2p\_transport\_quic-0.0.36](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.36)

## [kitsune\_p2p\_types-0.0.36](crates/kitsune_p2p_types/CHANGELOG.md#0.0.36)

# 20220928.014801

## [holochain\_cli-0.0.59](crates/holochain_cli/CHANGELOG.md#0.0.59)

## [holochain\_cli\_sandbox-0.0.55](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.55)

## [holochain\_cli\_bundle-0.0.54](crates/holochain_cli_bundle/CHANGELOG.md#0.0.54)

## [holochain-0.0.164](crates/holochain/CHANGELOG.md#0.0.164)

- Add App API call to archive an existing clone cell. [\#1578](https://github.com/holochain/holochain/pull/1578)
- Add Admin API call to restore an archived clone cell. [\#1578](https://github.com/holochain/holochain/pull/1578)
- Add Admin API call to delete all archived clone cells of an app’s role. For example, there is a base cell with role `document` and clones `document.0`, `document.1` etc.; this call deletes all clones permanently that have been archived before. This is not reversable; clones cannot be restored afterwards. [\#1578](https://github.com/holochain/holochain/pull/1578)

## [holochain\_test\_wasm\_common-0.0.55](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.55)

## [holochain\_conductor\_api-0.0.61](crates/holochain_conductor_api/CHANGELOG.md#0.0.61)

## [holochain\_wasm\_test\_utils-0.0.60](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.60)

## [holochain\_cascade-0.0.63](crates/holochain_cascade/CHANGELOG.md#0.0.63)

## [holochain\_state-0.0.61](crates/holochain_state/CHANGELOG.md#0.0.61)

## [holochain\_p2p-0.0.58](crates/holochain_p2p/CHANGELOG.md#0.0.58)

## [holochain\_types-0.0.58](crates/holochain_types/CHANGELOG.md#0.0.58)

- **BREAKING CHANGE**: `network_seed`, `origin_time` and `properties` are combined in a new struct `DnaModifiers`. API calls `RegisterDna`, `InstallAppBundle` and `CreateCloneCell` require this new struct as a substruct under the field `modifiers` now. [\#1578](https://github.com/holochain/holochain/pull/1578)
  - This means that all DNAs which set these fields will have to be rebuilt, and any code using the API will have to be updated (the @holochain/client Javascript client will be updated accordingly).
- **BREAKING CHANGE**: `origin_time` is a required field now in the `integrity` section of a DNA manifest.

## [holochain\_keystore-0.0.57](crates/holochain_keystore/CHANGELOG.md#0.0.57)

## [holochain\_sqlite-0.0.56](crates/holochain_sqlite/CHANGELOG.md#0.0.56)

## [kitsune\_p2p-0.0.47](crates/kitsune_p2p/CHANGELOG.md#0.0.47)

## [kitsune\_p2p\_proxy-0.0.35](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.35)

## [kitsune\_p2p\_transport\_quic-0.0.35](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.35)

## [kitsune\_p2p\_types-0.0.35](crates/kitsune_p2p_types/CHANGELOG.md#0.0.35)

## [hdk-0.0.154](crates/hdk/CHANGELOG.md#0.0.154)

## [holochain\_zome\_types-0.0.50](crates/holochain_zome_types/CHANGELOG.md#0.0.50)

- Revised the changelog for 0.0.48 to note that changes to `ChainQueryFilter` in that version were breaking changes, please read the log for that version for more detail.

## [kitsune\_p2p\_dht-0.0.8](crates/kitsune_p2p_dht/CHANGELOG.md#0.0.8)

## [hdi-0.1.3](crates/hdi/CHANGELOG.md#0.1.3)

## [hdk\_derive-0.0.50](crates/hdk_derive/CHANGELOG.md#0.0.50)

## [holochain\_integrity\_types-0.0.20](crates/holochain_integrity_types/CHANGELOG.md#0.0.20)

## [holo\_hash-0.0.33](crates/holo_hash/CHANGELOG.md#0.0.33)

## [kitsune\_p2p\_dht\_arc-0.0.16](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.16)

# 20220921.145054

## [holochain\_cli-0.0.58](crates/holochain_cli/CHANGELOG.md#0.0.58)

## [holochain\_cli\_sandbox-0.0.54](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.54)

## [holochain\_cli\_bundle-0.0.53](crates/holochain_cli_bundle/CHANGELOG.md#0.0.53)

## [holochain-0.0.163](crates/holochain/CHANGELOG.md#0.0.163)

- Fixed rare “arc is not quantizable” panic, issuing a warning instead. [\#1577](https://github.com/holochain/holochain/pull/1577)

## [holochain\_test\_wasm\_common-0.0.54](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.54)

## [holochain\_conductor\_api-0.0.60](crates/holochain_conductor_api/CHANGELOG.md#0.0.60)

## [holochain\_wasm\_test\_utils-0.0.59](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.59)

## [holochain\_cascade-0.0.62](crates/holochain_cascade/CHANGELOG.md#0.0.62)

## [holochain\_state-0.0.60](crates/holochain_state/CHANGELOG.md#0.0.60)

## [holochain\_p2p-0.0.57](crates/holochain_p2p/CHANGELOG.md#0.0.57)

## [holochain\_types-0.0.57](crates/holochain_types/CHANGELOG.md#0.0.57)

- Renamed `SweetEasyInline` to `SweetInlineZomes`
- Renamed `InlineZome::callback` to `InlineZome::function`

## [holochain\_keystore-0.0.56](crates/holochain_keystore/CHANGELOG.md#0.0.56)

## [holochain\_sqlite-0.0.55](crates/holochain_sqlite/CHANGELOG.md#0.0.55)

## [kitsune\_p2p-0.0.46](crates/kitsune_p2p/CHANGELOG.md#0.0.46)

## [kitsune\_p2p\_proxy-0.0.34](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.34)

## [kitsune\_p2p\_transport\_quic-0.0.34](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.34)

## [kitsune\_p2p\_types-0.0.34](crates/kitsune_p2p_types/CHANGELOG.md#0.0.34)

## [hdk-0.0.153](crates/hdk/CHANGELOG.md#0.0.153)

## [holochain\_zome\_types-0.0.49](crates/holochain_zome_types/CHANGELOG.md#0.0.49)

## [kitsune\_p2p\_dht-0.0.7](crates/kitsune_p2p_dht/CHANGELOG.md#0.0.7)

# 20220914.013149

## [holochain\_cli-0.0.57](crates/holochain_cli/CHANGELOG.md#0.0.57)

## [holochain\_cli\_sandbox-0.0.53](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.53)

## [holochain\_cli\_bundle-0.0.52](crates/holochain_cli_bundle/CHANGELOG.md#0.0.52)

## [holochain-0.0.162](crates/holochain/CHANGELOG.md#0.0.162)

- **BREAKING CHANGE**: Implement App API call `CreateCloneCell`. **Role ids must not contain a dot `.` any more.** Clone ids make use of the dot as a delimiter to separate role id and clone index. [\#1547](https://github.com/holochain/holochain/pull/1547)
- Remove conductor config legacy keystore config options. These config options have been broken since we removed legacy lair in \#1518, hence this fix itself is not a breaking change. Also adds the `lair_server_in_proc` keystore config option as the new default to run an embedded lair server inside the conductor process, no longer requiring a separate system process. [\#1571](https://github.com/holochain/holochain/pull/1571)

## [holochain\_test\_wasm\_common-0.0.53](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.53)

## [holochain\_conductor\_api-0.0.59](crates/holochain_conductor_api/CHANGELOG.md#0.0.59)

- Include cloned cells in App API call `AppInfo`. [\#1547](https://github.com/holochain/holochain/pull/1547)
- **BREAKING CHANGE:** The `AddRecords` admin api method has been changed to `GraftRecords`, and the functionality has changed accordingly. See the docs for that method to understand the changes.
  - In short, the `truncate` parameter has been removed. If you desire that functionality, simply pass a fully valid chain in for “grafting”, which will have the effect of removing all existing records. If you just want to append records to the existing chain, just pass in a collection of new records, with the first one pointing to the last existing record.

## [holochain\_wasm\_test\_utils-0.0.58](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.58)

## [holochain\_cascade-0.0.61](crates/holochain_cascade/CHANGELOG.md#0.0.61)

## [holochain\_state-0.0.59](crates/holochain_state/CHANGELOG.md#0.0.59)

## [holochain\_p2p-0.0.56](crates/holochain_p2p/CHANGELOG.md#0.0.56)

## [holochain\_types-0.0.56](crates/holochain_types/CHANGELOG.md#0.0.56)

- Add function to add a clone cell to an app. [\#1547](https://github.com/holochain/holochain/pull/1547)

## [holochain\_keystore-0.0.55](crates/holochain_keystore/CHANGELOG.md#0.0.55)

## [holochain\_sqlite-0.0.54](crates/holochain_sqlite/CHANGELOG.md#0.0.54)

## [kitsune\_p2p-0.0.45](crates/kitsune_p2p/CHANGELOG.md#0.0.45)

## [kitsune\_p2p\_proxy-0.0.33](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.33)

## [kitsune\_p2p\_transport\_quic-0.0.33](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.33)

## [kitsune\_p2p\_types-0.0.33](crates/kitsune_p2p_types/CHANGELOG.md#0.0.33)

## [mr\_bundle-0.0.16](crates/mr_bundle/CHANGELOG.md#0.0.16)

## [holochain\_util-0.0.12](crates/holochain_util/CHANGELOG.md#0.0.12)

## [hdk-0.0.152](crates/hdk/CHANGELOG.md#0.0.152)

## [holochain\_zome\_types-0.0.48](crates/holochain_zome_types/CHANGELOG.md#0.0.48)

- Add function to set DNA name. [\#1547](https://github.com/holochain/holochain/pull/1547)
- **BREAKING CHANGE** - `ChainQueryFilter` gets a new field, which may cause DNAs built with prior versions to break due to a deserialization error. Rebuild your DNA if so.
- There is now a `ChainQueryFilter::descending()` function which will cause the query results to be returned in descending order. This can be reversed by calling `ChainQueryFilter::ascending()`. The default order is still ascending. [\#1539](https://github.com/holochain/holochain/pull/1539)

## [kitsune\_p2p\_dht-0.0.6](crates/kitsune_p2p_dht/CHANGELOG.md#0.0.6)

## [hdi-0.1.2](crates/hdi/CHANGELOG.md#0.1.2)

## [hdk\_derive-0.0.49](crates/hdk_derive/CHANGELOG.md#0.0.49)

## [holochain\_integrity\_types-0.0.19](crates/holochain_integrity_types/CHANGELOG.md#0.0.19)

## [kitsune\_p2p\_timestamp-0.0.14](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.0.14)

## [holo\_hash-0.0.32](crates/holo_hash/CHANGELOG.md#0.0.32)

## [kitsune\_p2p\_dht\_arc-0.0.15](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.15)

# 20220908.155008

## [holochain\_cli-0.0.56](crates/holochain_cli/CHANGELOG.md#0.0.56)

## [holochain\_cli\_sandbox-0.0.52](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.52)

## [holochain\_cli\_bundle-0.0.51](crates/holochain_cli_bundle/CHANGELOG.md#0.0.51)

## [holochain-0.0.161](crates/holochain/CHANGELOG.md#0.0.161)

## [holochain\_test\_wasm\_common-0.0.52](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.52)

## [holochain\_conductor\_api-0.0.58](crates/holochain_conductor_api/CHANGELOG.md#0.0.58)

## [holochain\_wasm\_test\_utils-0.0.57](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.57)

## [holochain\_cascade-0.0.60](crates/holochain_cascade/CHANGELOG.md#0.0.60)

## [holochain\_state-0.0.58](crates/holochain_state/CHANGELOG.md#0.0.58)

## [holochain\_p2p-0.0.55](crates/holochain_p2p/CHANGELOG.md#0.0.55)

## [holochain\_types-0.0.55](crates/holochain_types/CHANGELOG.md#0.0.55)

## [holochain\_keystore-0.0.54](crates/holochain_keystore/CHANGELOG.md#0.0.54)

## [holochain\_sqlite-0.0.53](crates/holochain_sqlite/CHANGELOG.md#0.0.53)

## [kitsune\_p2p-0.0.44](crates/kitsune_p2p/CHANGELOG.md#0.0.44)

- Fixes a regression where a node can prematurely end a gossip round if their partner signals that they are done sending data, even if the node itself still has more data to send, which can lead to persistent timeouts between the two nodes. [\#1553](https://github.com/holochain/holochain/pull/1553)

## [kitsune\_p2p\_proxy-0.0.32](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.32)

## [kitsune\_p2p\_transport\_quic-0.0.32](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.32)

## [kitsune\_p2p\_types-0.0.32](crates/kitsune_p2p_types/CHANGELOG.md#0.0.32)

## [hdk-0.0.151](crates/hdk/CHANGELOG.md#0.0.151)

## [holochain\_zome\_types-0.0.47](crates/holochain_zome_types/CHANGELOG.md#0.0.47)

## [kitsune\_p2p\_dht-0.0.5](crates/kitsune_p2p_dht/CHANGELOG.md#0.0.5)

## [hdi-0.1.1](crates/hdi/CHANGELOG.md#0.1.1)

## [hdk\_derive-0.0.48](crates/hdk_derive/CHANGELOG.md#0.0.48)

## [holochain\_integrity\_types-0.0.18](crates/holochain_integrity_types/CHANGELOG.md#0.0.18)

# 20220907.100911

## [holochain-0.0.160](crates/holochain/CHANGELOG.md#0.0.160)

## [holochain\_test\_wasm\_common-0.0.51](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.51)

## [holochain\_cascade-0.0.59](crates/holochain_cascade/CHANGELOG.md#0.0.59)

## [hdk-0.0.150](crates/hdk/CHANGELOG.md#0.0.150)

## [hdi-0.1.0](crates/hdi/CHANGELOG.md#0.1.0)

- Initial minor version bump. This indicates our impression that we have made significant progress towards stabilizing the detereministic integrity layer’s API. [\#1550](https://github.com/holochain/holochain/pull/1550)

# 20220907.014838

## [holochain\_cli-0.0.55](crates/holochain_cli/CHANGELOG.md#0.0.55)

## [holochain\_cli\_sandbox-0.0.51](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.51)

## [holochain\_cli\_bundle-0.0.50](crates/holochain_cli_bundle/CHANGELOG.md#0.0.50)

## [holochain-0.0.159](crates/holochain/CHANGELOG.md#0.0.159)

- Updates TLS certificate handling so that multiple conductors can share the same lair, but use different TLS certificates by storing a “tag” in the conductor state database. This should not be a breaking change, but *will* result in a new TLS certificate being used per conductor. [\#1519](https://github.com/holochain/holochain/pull/1519)

## [holochain\_test\_wasm\_common-0.0.50](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.50)

## [holochain\_conductor\_api-0.0.57](crates/holochain_conductor_api/CHANGELOG.md#0.0.57)

## [holochain\_wasm\_test\_utils-0.0.56](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.56)

## [holochain\_cascade-0.0.58](crates/holochain_cascade/CHANGELOG.md#0.0.58)

## [holochain\_state-0.0.57](crates/holochain_state/CHANGELOG.md#0.0.57)

## [holochain\_p2p-0.0.54](crates/holochain_p2p/CHANGELOG.md#0.0.54)

## [holochain\_types-0.0.54](crates/holochain_types/CHANGELOG.md#0.0.54)

## [holochain\_keystore-0.0.53](crates/holochain_keystore/CHANGELOG.md#0.0.53)

- Add lair disconnect detection / reconnect loop with backoff for keystore resiliency. [\#1529](https://github.com/holochain/holochain/pull/1529)

## [holochain\_sqlite-0.0.52](crates/holochain_sqlite/CHANGELOG.md#0.0.52)

## [kitsune\_p2p-0.0.43](crates/kitsune_p2p/CHANGELOG.md#0.0.43)

- Increases all gossip bandwidth rate limits to 10mbps, up from 0.1mbps, allowing for gossip of larger entries
- Adds `gossip_burst_ratio` to `KitsuneTuningParams`, allowing tuning of bandwidth bursts
- Fixes a bug where a too-large gossip payload could put the rate limiter into an infinite loop

## [kitsune\_p2p\_proxy-0.0.31](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.31)

## [kitsune\_p2p\_transport\_quic-0.0.31](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.31)

## [kitsune\_p2p\_types-0.0.31](crates/kitsune_p2p_types/CHANGELOG.md#0.0.31)

## [hdk-0.0.149](crates/hdk/CHANGELOG.md#0.0.149)

## [holochain\_zome\_types-0.0.46](crates/holochain_zome_types/CHANGELOG.md#0.0.46)

## [kitsune\_p2p\_dht-0.0.4](crates/kitsune_p2p_dht/CHANGELOG.md#0.0.4)

## [hdi-0.0.21](crates/hdi/CHANGELOG.md#0.0.21)

## [hdk\_derive-0.0.47](crates/hdk_derive/CHANGELOG.md#0.0.47)

## [holochain\_integrity\_types-0.0.17](crates/holochain_integrity_types/CHANGELOG.md#0.0.17)

## [kitsune\_p2p\_timestamp-0.0.13](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.0.13)

# 20220831.015922

## [holochain\_cli-0.0.54](crates/holochain_cli/CHANGELOG.md#0.0.54)

## [holochain\_cli\_sandbox-0.0.50](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.50)

## [holochain\_cli\_bundle-0.0.49](crates/holochain_cli_bundle/CHANGELOG.md#0.0.49)

## [holochain-0.0.158](crates/holochain/CHANGELOG.md#0.0.158)

## [holochain\_test\_wasm\_common-0.0.49](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.49)

## [holochain\_conductor\_api-0.0.56](crates/holochain_conductor_api/CHANGELOG.md#0.0.56)

## [holochain\_wasm\_test\_utils-0.0.55](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.55)

## [holochain\_cascade-0.0.57](crates/holochain_cascade/CHANGELOG.md#0.0.57)

## [holochain\_state-0.0.56](crates/holochain_state/CHANGELOG.md#0.0.56)

## [holochain\_p2p-0.0.53](crates/holochain_p2p/CHANGELOG.md#0.0.53)

## [holochain\_types-0.0.53](crates/holochain_types/CHANGELOG.md#0.0.53)

## [holochain\_keystore-0.0.52](crates/holochain_keystore/CHANGELOG.md#0.0.52)

## [holochain\_sqlite-0.0.51](crates/holochain_sqlite/CHANGELOG.md#0.0.51)

## [hdk-0.0.148](crates/hdk/CHANGELOG.md#0.0.148)

## [holochain\_zome\_types-0.0.45](crates/holochain_zome_types/CHANGELOG.md#0.0.45)

## [hdi-0.0.20](crates/hdi/CHANGELOG.md#0.0.20)

- Adds `must_get_agent_activity` which allows depending on an agents source chain by using a deterministic hash bounded range query. [\#1502](https://github.com/holochain/holochain/pull/1502)

## [hdk\_derive-0.0.46](crates/hdk_derive/CHANGELOG.md#0.0.46)

## [holochain\_integrity\_types-0.0.16](crates/holochain_integrity_types/CHANGELOG.md#0.0.16)

- Adds `ChainFilter` type for use in `must_get_agent_activity`. This allows specifying a chain top hash to start from and then creates a range either to genesis or `unit` a given hash or after `take`ing a number of actions. The range iterates backwards from the given chain top till it reaches on of the above possible chain bottoms. For this reason it will never contain forks. [\#1502](https://github.com/holochain/holochain/pull/1502)

# 20220824.014353

## [holochain\_cli-0.0.53](crates/holochain_cli/CHANGELOG.md#0.0.53)

## [holochain\_cli\_sandbox-0.0.49](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.49)

## [holochain-0.0.157](crates/holochain/CHANGELOG.md#0.0.157)

## [holochain\_conductor\_api-0.0.55](crates/holochain_conductor_api/CHANGELOG.md#0.0.55)

## [holochain\_cascade-0.0.56](crates/holochain_cascade/CHANGELOG.md#0.0.56)

## [holochain\_state-0.0.55](crates/holochain_state/CHANGELOG.md#0.0.55)

# 20220823.103320

## [holochain-0.0.156](crates/holochain/CHANGELOG.md#0.0.156)

- Effectively disable Wasm metering by setting the cranelift cost\_function to always return 0. This is meant as a temporary stop-gap and give us time to figure out a configurable approach. [\#1535](https://github.com/holochain/holochain/pull/1535)

# 20220820.111904

## [holochain\_cli-0.0.52](crates/holochain_cli/CHANGELOG.md#0.0.52)

## [holochain\_cli\_sandbox-0.0.48](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.48)

## [holochain\_cli\_bundle-0.0.48](crates/holochain_cli_bundle/CHANGELOG.md#0.0.48)

## [holochain-0.0.155](crates/holochain/CHANGELOG.md#0.0.155)

- **BREAKING CHANGE** - Removes legacy lair. You must now use lair-keystore \>= 0.2.0 with holochain. It is recommended to abandon your previous holochain agents, as there is not a straight forward migration path. To migrate: [dump the old keys](https://github.com/holochain/lair/blob/v0.0.11/crates/lair_keystore/src/bin/lair-keystore/main.rs#L38) -\> [write a utility to re-encode them](https://github.com/holochain/lair/tree/hc_seed_bundle-v0.1.2/crates/hc_seed_bundle) -\> [then import them to the new lair](https://github.com/holochain/lair/tree/lair_keystore-v0.2.0/crates/lair_keystore#lair-keystore-import-seed---help) – [\#1518](https://github.com/holochain/holochain/pull/1518)
- New solution for adding `hdi_version_req` field to the output of `--build-info` argument. [\#1523](https://github.com/holochain/holochain/pull/1523)

## [holochain\_test\_wasm\_common-0.0.48](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.48)

## [holochain\_conductor\_api-0.0.54](crates/holochain_conductor_api/CHANGELOG.md#0.0.54)

## [holochain\_wasm\_test\_utils-0.0.54](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.54)

## [holochain\_cascade-0.0.55](crates/holochain_cascade/CHANGELOG.md#0.0.55)

## [holochain\_state-0.0.54](crates/holochain_state/CHANGELOG.md#0.0.54)

## [holochain\_p2p-0.0.52](crates/holochain_p2p/CHANGELOG.md#0.0.52)

## [holochain\_types-0.0.52](crates/holochain_types/CHANGELOG.md#0.0.52)

## [holochain\_keystore-0.0.51](crates/holochain_keystore/CHANGELOG.md#0.0.51)

## [holochain\_sqlite-0.0.50](crates/holochain_sqlite/CHANGELOG.md#0.0.50)

## [kitsune\_p2p-0.0.42](crates/kitsune_p2p/CHANGELOG.md#0.0.42)

## [kitsune\_p2p\_proxy-0.0.30](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.30)

## [kitsune\_p2p\_transport\_quic-0.0.30](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.30)

## [kitsune\_p2p\_types-0.0.30](crates/kitsune_p2p_types/CHANGELOG.md#0.0.30)

## [hdk-0.0.147](crates/hdk/CHANGELOG.md#0.0.147)

## [hdi-0.0.19](crates/hdi/CHANGELOG.md#0.0.19)

## [hdk\_derive-0.0.45](crates/hdk_derive/CHANGELOG.md#0.0.45)

# 20220817.013233

## [holochain\_cli-0.0.51](crates/holochain_cli/CHANGELOG.md#0.0.51)

## [holochain\_cli\_sandbox-0.0.47](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.47)

- **BREAKING CHANGE** - `hc sandbox` updated to use new (0.y.z) lair api. Any old sandboxes will no longer function. It is recommended to create new sandboxes, as there is not a straight forward migration path. To migrate: [dump the old keys](https://github.com/holochain/lair/blob/v0.0.11/crates/lair_keystore/src/bin/lair-keystore/main.rs#L38) -\> [write a utility to re-encode them](https://github.com/holochain/lair/tree/hc_seed_bundle-v0.1.2/crates/hc_seed_bundle) -\> [then import them to the new lair](https://github.com/holochain/lair/tree/lair_keystore-v0.2.0/crates/lair_keystore#lair-keystore-import-seed---help) – [\#1515](https://github.com/holochain/holochain/pull/1515)

## [holochain\_cli\_bundle-0.0.47](crates/holochain_cli_bundle/CHANGELOG.md#0.0.47)

## [holochain-0.0.154](crates/holochain/CHANGELOG.md#0.0.154)

- Revert: “Add the `hdi_version_req` key:value field to the output of the `--build-info` argument” because it broke. [\#1521](https://github.com/holochain/holochain/pull/1521)
  
  Reason: it causes a build failure of the *holochain*  crate on crates.io

## [holochain\_test\_wasm\_common-0.0.47](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.47)

## [holochain\_conductor\_api-0.0.53](crates/holochain_conductor_api/CHANGELOG.md#0.0.53)

## [holochain\_wasm\_test\_utils-0.0.53](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.53)

## [holochain\_cascade-0.0.54](crates/holochain_cascade/CHANGELOG.md#0.0.54)

## [holochain\_state-0.0.53](crates/holochain_state/CHANGELOG.md#0.0.53)

## [holochain\_p2p-0.0.51](crates/holochain_p2p/CHANGELOG.md#0.0.51)

## [holochain\_types-0.0.51](crates/holochain_types/CHANGELOG.md#0.0.51)

## [holochain\_keystore-0.0.50](crates/holochain_keystore/CHANGELOG.md#0.0.50)

## [holochain\_sqlite-0.0.49](crates/holochain_sqlite/CHANGELOG.md#0.0.49)

## [kitsune\_p2p-0.0.41](crates/kitsune_p2p/CHANGELOG.md#0.0.41)

## [kitsune\_p2p\_proxy-0.0.29](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.29)

## [kitsune\_p2p\_transport\_quic-0.0.29](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.29)

## [kitsune\_p2p\_types-0.0.29](crates/kitsune_p2p_types/CHANGELOG.md#0.0.29)

## [mr\_bundle-0.0.15](crates/mr_bundle/CHANGELOG.md#0.0.15)

## [holochain\_util-0.0.11](crates/holochain_util/CHANGELOG.md#0.0.11)

## [hdk-0.0.146](crates/hdk/CHANGELOG.md#0.0.146)

## [holochain\_zome\_types-0.0.44](crates/holochain_zome_types/CHANGELOG.md#0.0.44)

## [kitsune\_p2p\_dht-0.0.3](crates/kitsune_p2p_dht/CHANGELOG.md#0.0.3)

## [hdi-0.0.18](crates/hdi/CHANGELOG.md#0.0.18)

## [hdk\_derive-0.0.44](crates/hdk_derive/CHANGELOG.md#0.0.44)

## [holochain\_integrity\_types-0.0.15](crates/holochain_integrity_types/CHANGELOG.md#0.0.15)

## [kitsune\_p2p\_timestamp-0.0.12](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.0.12)

# 20220810.012252

## [holochain-0.0.153](crates/holochain/CHANGELOG.md#0.0.153)

- Add the `hdi_version_req` key:value field to the output of the `--build-info` argument

## [holochain\_test\_wasm\_common-0.0.46](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.46)

## [holochain\_wasm\_test\_utils-0.0.52](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.52)

## [holochain\_cascade-0.0.53](crates/holochain_cascade/CHANGELOG.md#0.0.53)

## [hdk-0.0.145](crates/hdk/CHANGELOG.md#0.0.145)

## [hdi-0.0.17](crates/hdi/CHANGELOG.md#0.0.17)

# 20220803.124141

## [holochain\_cli-0.0.50](crates/holochain_cli/CHANGELOG.md#0.0.50)

## [holochain\_cli\_sandbox-0.0.46](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.46)

## [holochain\_cli\_bundle-0.0.46](crates/holochain_cli_bundle/CHANGELOG.md#0.0.46)

## [holochain-0.0.152](crates/holochain/CHANGELOG.md#0.0.152)

- Adds `AdminRequest::UpdateCoordinators` that allows swapping coordinator zomes for a running happ.

## [holochain\_test\_wasm\_common-0.0.45](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.45)

## [holochain\_conductor\_api-0.0.52](crates/holochain_conductor_api/CHANGELOG.md#0.0.52)

## [holochain\_wasm\_test\_utils-0.0.51](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.51)

## [holochain\_cascade-0.0.52](crates/holochain_cascade/CHANGELOG.md#0.0.52)

## [holochain\_state-0.0.52](crates/holochain_state/CHANGELOG.md#0.0.52)

## [holochain\_p2p-0.0.50](crates/holochain_p2p/CHANGELOG.md#0.0.50)

## [holochain\_types-0.0.50](crates/holochain_types/CHANGELOG.md#0.0.50)

## [holochain\_keystore-0.0.49](crates/holochain_keystore/CHANGELOG.md#0.0.49)

## [holochain\_sqlite-0.0.48](crates/holochain_sqlite/CHANGELOG.md#0.0.48)

## [hdk-0.0.144](crates/hdk/CHANGELOG.md#0.0.144)

- Docs: Add example how to get a typed path from a path to `path` module [\#1505](https://github.com/holochain/holochain/pull/1505)
- Exposed `TypedPath` type in the hdk prelude for easy access from zomes.

## [holochain\_zome\_types-0.0.43](crates/holochain_zome_types/CHANGELOG.md#0.0.43)

## [hdi-0.0.16](crates/hdi/CHANGELOG.md#0.0.16)

- Docs: Add `OpType` helper example to HDI validation section [\#1505](https://github.com/holochain/holochain/pull/1505)

## [hdk\_derive-0.0.43](crates/hdk_derive/CHANGELOG.md#0.0.43)

## [holochain\_integrity\_types-0.0.14](crates/holochain_integrity_types/CHANGELOG.md#0.0.14)

# 20220728.122329

- nix-shell: exclude most holonix components by default to reduce shell size [\#1498](https://github.com/holochain/holochain/pull/1498)

## [holochain\_cli-0.0.49](crates/holochain_cli/CHANGELOG.md#0.0.49)

## [holochain\_cli\_sandbox-0.0.45](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.45)

- BREAKING CHANGE - Refactor: Property `integrity.uid` of DNA Yaml files renamed to `integrity.network_seed`. Functionality has not changed. [\#1493](https://github.com/holochain/holochain/pull/1493)

## [holochain\_cli\_bundle-0.0.45](crates/holochain_cli_bundle/CHANGELOG.md#0.0.45)

- BREAKING CHANGE - Refactor: Property `integrity.uid` of DNA Yaml files renamed to `integrity.network_seed`. Functionality has not changed. [\#1493](https://github.com/holochain/holochain/pull/1493)

## [holochain-0.0.151](crates/holochain/CHANGELOG.md#0.0.151)

- BREAKING CHANGE - Refactor: Property `integrity.uid` of DNA Yaml files renamed to `integrity.network_seed`. Functionality has not changed. [\#1493](https://github.com/holochain/holochain/pull/1493)
- Allow deterministic bindings (dna\_info() & zome\_info()) to the genesis self check [\#1491](https://github.com/holochain/holochain/pull/1491).

## [holochain\_test\_wasm\_common-0.0.44](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.44)

## [holochain\_conductor\_api-0.0.51](crates/holochain_conductor_api/CHANGELOG.md#0.0.51)

## [holochain\_wasm\_test\_utils-0.0.50](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.50)

## [holochain\_cascade-0.0.51](crates/holochain_cascade/CHANGELOG.md#0.0.51)

## [holochain\_state-0.0.51](crates/holochain_state/CHANGELOG.md#0.0.51)

## [holochain\_p2p-0.0.49](crates/holochain_p2p/CHANGELOG.md#0.0.49)

## [holochain\_types-0.0.49](crates/holochain_types/CHANGELOG.md#0.0.49)

- BREAKING CHANGE - Refactor: Property `integrity.uid` of DNA Yaml files renamed to `integrity.network_seed`. Functionality has not changed. [\#1493](https://github.com/holochain/holochain/pull/1493)

## [holochain\_keystore-0.0.48](crates/holochain_keystore/CHANGELOG.md#0.0.48)

## [holochain\_sqlite-0.0.47](crates/holochain_sqlite/CHANGELOG.md#0.0.47)

## [kitsune\_p2p-0.0.40](crates/kitsune_p2p/CHANGELOG.md#0.0.40)

## [kitsune\_p2p\_proxy-0.0.28](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.28)

## [kitsune\_p2p\_transport\_quic-0.0.28](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.28)

## [kitsune\_p2p\_types-0.0.28](crates/kitsune_p2p_types/CHANGELOG.md#0.0.28)

## [mr\_bundle-0.0.14](crates/mr_bundle/CHANGELOG.md#0.0.14)

- Fix inconsistent bundle writting due to unordered map of bundle resources

## [hdk-0.0.143](crates/hdk/CHANGELOG.md#0.0.143)

- Docs: Add documentation on `get_links` argument `link_type`. [\#1486](https://github.com/holochain/holochain/pull/1486)
- Docs: Intra-link to `wasm_error` and `WasmErrorInner`. [\#1486](https://github.com/holochain/holochain/pull/1486)

## [holochain\_zome\_types-0.0.42](crates/holochain_zome_types/CHANGELOG.md#0.0.42)

- BREAKING CHANGE - Refactor: Property `integrity.uid` of DNA Yaml files renamed to `integrity.network_seed`. Functionality has not changed. [\#1493](https://github.com/holochain/holochain/pull/1493)

## [kitsune\_p2p\_dht-0.0.2](crates/kitsune_p2p_dht/CHANGELOG.md#0.0.2)

## [hdi-0.0.15](crates/hdi/CHANGELOG.md#0.0.15)

- Adds the `OpHelper` trait to create the `OpType` convenience type to help with writing validation code. [\#1488](https://github.com/holochain/holochain/pull/1488)
- Docs: Add documentation on `LinkTypeFilterExt`. [\#1486](https://github.com/holochain/holochain/pull/1486)

## [hdk\_derive-0.0.42](crates/hdk_derive/CHANGELOG.md#0.0.42)

## [holochain\_integrity\_types-0.0.13](crates/holochain_integrity_types/CHANGELOG.md#0.0.13)

- BREAKING CHANGE - Refactor: Property `integrity.uid` of DNA Yaml files renamed to `integrity.network_seed`. Functionality has not changed. [\#1493](https://github.com/holochain/holochain/pull/1493)

## [holo\_hash-0.0.31](crates/holo_hash/CHANGELOG.md#0.0.31)

- BREAKING CHANGE - Refactor: Property `integrity.uid` of DNA Yaml files renamed to `integrity.network_seed`. Functionality has not changed. [\#1493](https://github.com/holochain/holochain/pull/1493)

## [kitsune\_p2p\_dht\_arc-0.0.14](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.14)

## [fixt-0.0.14](crates/fixt/CHANGELOG.md#0.0.14)

# 20220713.013021

- **BREAKING**: the `holochain_deterministic_integrity` crate has been renamed to `hdi`

## [holochain\_cli-0.0.48](crates/holochain_cli/CHANGELOG.md#0.0.48)

## [holochain\_cli\_sandbox-0.0.44](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.44)

## [holochain\_cli\_bundle-0.0.44](crates/holochain_cli_bundle/CHANGELOG.md#0.0.44)

## [holochain-0.0.150](crates/holochain/CHANGELOG.md#0.0.150)

## [holochain\_test\_wasm\_common-0.0.43](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.43)

## [holochain\_conductor\_api-0.0.50](crates/holochain_conductor_api/CHANGELOG.md#0.0.50)

## [holochain\_wasm\_test\_utils-0.0.49](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.49)

## [holochain\_cascade-0.0.50](crates/holochain_cascade/CHANGELOG.md#0.0.50)

## [holochain\_state-0.0.50](crates/holochain_state/CHANGELOG.md#0.0.50)

## [holochain\_p2p-0.0.48](crates/holochain_p2p/CHANGELOG.md#0.0.48)

## [holochain\_types-0.0.48](crates/holochain_types/CHANGELOG.md#0.0.48)

## [holochain\_keystore-0.0.47](crates/holochain_keystore/CHANGELOG.md#0.0.47)

## [holochain\_sqlite-0.0.46](crates/holochain_sqlite/CHANGELOG.md#0.0.46)

## [hdk-0.0.142](crates/hdk/CHANGELOG.md#0.0.142)

## [holochain\_zome\_types-0.0.41](crates/holochain_zome_types/CHANGELOG.md#0.0.41)

## [hdi-0.0.14](crates/hdi/CHANGELOG.md#0.0.14)

- Docs: replace occurrences of `hdk_entry_def` and `entry_def!` with `hdk_entry_helper`.

## [hdk\_derive-0.0.41](crates/hdk_derive/CHANGELOG.md#0.0.41)

# 20220710.155915

## [holochain\_cli-0.0.47](crates/holochain_cli/CHANGELOG.md#0.0.47)

## [holochain\_cli\_sandbox-0.0.43](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.43)

## [holochain\_cli\_bundle-0.0.43](crates/holochain_cli_bundle/CHANGELOG.md#0.0.43)

## [holochain-0.0.149](crates/holochain/CHANGELOG.md#0.0.149)

## [holochain\_test\_wasm\_common-0.0.42](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.42)

## [holochain\_conductor\_api-0.0.49](crates/holochain_conductor_api/CHANGELOG.md#0.0.49)

## [holochain\_wasm\_test\_utils-0.0.48](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.48)

## [holochain\_cascade-0.0.49](crates/holochain_cascade/CHANGELOG.md#0.0.49)

## [holochain\_state-0.0.49](crates/holochain_state/CHANGELOG.md#0.0.49)

## [holochain\_p2p-0.0.47](crates/holochain_p2p/CHANGELOG.md#0.0.47)

## [holochain\_types-0.0.47](crates/holochain_types/CHANGELOG.md#0.0.47)

## [holochain\_keystore-0.0.46](crates/holochain_keystore/CHANGELOG.md#0.0.46)

## [holochain\_sqlite-0.0.45](crates/holochain_sqlite/CHANGELOG.md#0.0.45)

## [hdk-0.0.141](crates/hdk/CHANGELOG.md#0.0.141)

- Docs: Add section on coordinator zomes and link to HDI crate.

## [holochain\_zome\_types-0.0.40](crates/holochain_zome_types/CHANGELOG.md#0.0.40)

## [holochain\_deterministic\_integrity-0.0.13](crates/hdi/CHANGELOG.md#0.0.13)

- Docs: crate level documentation for `holochain_deterministic_integrity`.

### Added

## [hdk\_derive-0.0.40](crates/hdk_derive/CHANGELOG.md#0.0.40)

## [holochain\_integrity\_types-0.0.12](crates/holochain_integrity_types/CHANGELOG.md#0.0.12)

# 20220706.013407

## [holochain\_cli-0.0.46](crates/holochain_cli/CHANGELOG.md#0.0.46)

## [holochain\_cli\_sandbox-0.0.42](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.42)

## [holochain\_cli\_bundle-0.0.42](crates/holochain_cli_bundle/CHANGELOG.md#0.0.42)

## [holochain-0.0.148](crates/holochain/CHANGELOG.md#0.0.148)

- Added networking logic for enzymatic countersigning [\#1472](https://github.com/holochain/holochain/pull/1472)
- Countersigning authority response network message changed to a session negotiation enum [/\#1472](https://github.com/holochain/holochain/pull/1472)

## [holochain\_conductor\_api-0.0.48](crates/holochain_conductor_api/CHANGELOG.md#0.0.48)

## [holochain\_wasm\_test\_utils-0.0.47](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.47)

## [holochain\_cascade-0.0.48](crates/holochain_cascade/CHANGELOG.md#0.0.48)

## [holochain\_state-0.0.48](crates/holochain_state/CHANGELOG.md#0.0.48)

## [holochain\_p2p-0.0.46](crates/holochain_p2p/CHANGELOG.md#0.0.46)

## [holochain\_types-0.0.46](crates/holochain_types/CHANGELOG.md#0.0.46)

# 20220701.181019

## [holochain\_cli-0.0.45](crates/holochain_cli/CHANGELOG.md#0.0.45)

## [holochain\_cli\_sandbox-0.0.41](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.41)

## [holochain\_cli\_bundle-0.0.41](crates/holochain_cli_bundle/CHANGELOG.md#0.0.41)

## [holochain-0.0.147](crates/holochain/CHANGELOG.md#0.0.147)

## [holochain\_test\_wasm\_common-0.0.41](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.41)

## [holochain\_conductor\_api-0.0.47](crates/holochain_conductor_api/CHANGELOG.md#0.0.47)

## [holochain\_wasm\_test\_utils-0.0.46](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.46)

## [holochain\_cascade-0.0.47](crates/holochain_cascade/CHANGELOG.md#0.0.47)

## [holochain\_state-0.0.47](crates/holochain_state/CHANGELOG.md#0.0.47)

## [holochain\_p2p-0.0.45](crates/holochain_p2p/CHANGELOG.md#0.0.45)

## [holochain\_types-0.0.45](crates/holochain_types/CHANGELOG.md#0.0.45)

## [holochain\_keystore-0.0.45](crates/holochain_keystore/CHANGELOG.md#0.0.45)

## [holochain\_sqlite-0.0.44](crates/holochain_sqlite/CHANGELOG.md#0.0.44)

## [kitsune\_p2p-0.0.39](crates/kitsune_p2p/CHANGELOG.md#0.0.39)

## [kitsune\_p2p\_proxy-0.0.27](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.27)

## [kitsune\_p2p\_transport\_quic-0.0.27](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.27)

## [kitsune\_p2p\_types-0.0.27](crates/kitsune_p2p_types/CHANGELOG.md#0.0.27)

## [hdk-0.0.140](crates/hdk/CHANGELOG.md#0.0.140)

## [holochain\_zome\_types-0.0.39](crates/holochain_zome_types/CHANGELOG.md#0.0.39)

## [kitsune\_p2p\_dht-0.0.1](crates/kitsune_p2p_dht/CHANGELOG.md#0.0.1)

## [holochain\_deterministic\_integrity-0.0.12](crates/hdi/CHANGELOG.md#0.0.12)

## [hdk\_derive-0.0.39](crates/hdk_derive/CHANGELOG.md#0.0.39)

## [holochain\_integrity\_types-0.0.11](crates/holochain_integrity_types/CHANGELOG.md#0.0.11)

## [kitsune\_p2p\_timestamp-0.0.11](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.0.11)

## [holo\_hash-0.0.30](crates/holo_hash/CHANGELOG.md#0.0.30)

## [kitsune\_p2p\_dht\_arc-0.0.13](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.13)

# 20220629.012044

## [holochain\_cli-0.0.44](crates/holochain_cli/CHANGELOG.md#0.0.44)

## [holochain\_cli\_sandbox-0.0.40](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.40)

## [holochain\_cli\_bundle-0.0.40](crates/holochain_cli_bundle/CHANGELOG.md#0.0.40)

## [holochain-0.0.146](crates/holochain/CHANGELOG.md#0.0.146)

## [holochain\_test\_wasm\_common-0.0.40](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.40)

## [holochain\_conductor\_api-0.0.46](crates/holochain_conductor_api/CHANGELOG.md#0.0.46)

## [holochain\_wasm\_test\_utils-0.0.45](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.45)

## [holochain\_cascade-0.0.46](crates/holochain_cascade/CHANGELOG.md#0.0.46)

## [holochain\_state-0.0.46](crates/holochain_state/CHANGELOG.md#0.0.46)

## [holochain\_p2p-0.0.44](crates/holochain_p2p/CHANGELOG.md#0.0.44)

## [holochain\_types-0.0.44](crates/holochain_types/CHANGELOG.md#0.0.44)

## [holochain\_keystore-0.0.44](crates/holochain_keystore/CHANGELOG.md#0.0.44)

## [holochain\_sqlite-0.0.43](crates/holochain_sqlite/CHANGELOG.md#0.0.43)

## [kitsune\_p2p-0.0.38](crates/kitsune_p2p/CHANGELOG.md#0.0.38)

## [kitsune\_p2p\_proxy-0.0.26](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.26)

## [kitsune\_p2p\_transport\_quic-0.0.26](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.26)

## [kitsune\_p2p\_types-0.0.26](crates/kitsune_p2p_types/CHANGELOG.md#0.0.26)

## [hdk-0.0.139](crates/hdk/CHANGELOG.md#0.0.139)

- **BREAKING CHANGE:** Anchor functions, `TypedPath` and `create_link` take `ScopedLinkType: TryFrom<T>` instead of `LinkType: From<T>`.
- **BREAKING CHANGE:** `create_entry` takes `ScopedEntryDefIndex: TryFrom<T>` instead of `EntryDefIndex: TryFrom<T>`.
- **BREAKING CHANGE:** `get_links` and `get_link_details` take `impl LinkTypeFilterExt` instead of `TryInto<LinkTypeRanges>`.
- hdk: **BREAKING CHANGE** `x_salsa20_poly1305_*` functions have been properly implemented. Any previous `KeyRef`s will no longer work. These new functions DO NOT work with legacy lair `v0.0.z`, you must use NEW lair `v0.y.z` (v0.2.0 as of this PR). [\#1446](https://github.com/holochain/holochain/pull/1446)

## [holochain\_zome\_types-0.0.38](crates/holochain_zome_types/CHANGELOG.md#0.0.38)

## [holochain\_deterministic\_integrity-0.0.11](crates/hdi/CHANGELOG.md#0.0.11)

- `EntryTypesHelper`: `try_from_local_type` is removed and `try_from_global_type` becomes `deserialize_from_type`.
- `LinkTypesHelper` is removed.
- `LinkTypeFilterExt` is added to allow extra types to convert to `LinkTypeFilter`.

## [hdk\_derive-0.0.38](crates/hdk_derive/CHANGELOG.md#0.0.38)

- `hdk_to_global_types` is removed.
- `hdk_to_local_types` becomes `hdk_to_coordinates`.

## [holochain\_integrity\_types-0.0.10](crates/holochain_integrity_types/CHANGELOG.md#0.0.10)

- `ZomeId` added back to `CreateLink` and `AppEntryType`.
- `ScopedZomeTypesSet` has been simplified for easier use. Global and local types have been removed in favor of scoping `EntryDefIndex` and `LinkType` with the `ZomeId` of where they were defined.
- `LinkTypeRanges` has been removed.
- `LinkTypeFilter` replaces `LinkTypeRanges` as a more simplified way of filtering on `get_links`. `..` can be used to get all links from a zomes dependencies.
- `GlobalZomeTypeId` and `LocalZomeTypeId` removed.
- Links from integrity zomes that are not part of a coordinators dependency list are no longer accessible.
- In preparation for rate limiting, the inner Action structs which support app-defined “weights”, viz. `Create`, `Update`, `Delete`, and `CreateLink`, now have a `weight` field. This is currently set to a default value of “no weight”, but will later be used to store the app-defined weight.
  - A bit of deeper detail on this change: each of these action structs is now generic over the weight field, to allow “weighed” and “unweighed” versions of that header. This is necessary to be able to express these actions both before and after they have undergone the weighing process.

# 20220622.133046

## [holochain\_cli-0.0.43](crates/holochain_cli/CHANGELOG.md#0.0.43)

## [holochain\_cli\_sandbox-0.0.39](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.39)

## [holochain\_cli\_bundle-0.0.39](crates/holochain_cli_bundle/CHANGELOG.md#0.0.39)

## [holochain-0.0.145](crates/holochain/CHANGELOG.md#0.0.145)

**MAJOR BREAKING CHANGE\!** This release includes a rename of two Holochain core concepts, which results in a LOT of changes to public APIs and type names:

- “Element” has been renamed to “Record”
- “Header” has been renamed to “Action”

All names which include these words have also been renamed accordingly.

As Holochain has evolved, the meaning behind these concepts, as well as our understanding of them, has evolved as well, to the point that the original names are no longer adequate descriptors. We chose new names to help better reflect what these concepts mean, to bring more clarity to how we write and talk about Holochain.

## [holochain\_test\_wasm\_common-0.0.39](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.39)

## [holochain\_conductor\_api-0.0.45](crates/holochain_conductor_api/CHANGELOG.md#0.0.45)

## [holochain\_wasm\_test\_utils-0.0.44](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.44)

## [holochain\_cascade-0.0.45](crates/holochain_cascade/CHANGELOG.md#0.0.45)

## [holochain\_state-0.0.45](crates/holochain_state/CHANGELOG.md#0.0.45)

## [holochain\_p2p-0.0.43](crates/holochain_p2p/CHANGELOG.md#0.0.43)

## [holochain\_types-0.0.43](crates/holochain_types/CHANGELOG.md#0.0.43)

## [holochain\_keystore-0.0.43](crates/holochain_keystore/CHANGELOG.md#0.0.43)

## [holochain\_sqlite-0.0.42](crates/holochain_sqlite/CHANGELOG.md#0.0.42)

## [kitsune\_p2p-0.0.37](crates/kitsune_p2p/CHANGELOG.md#0.0.37)

## [kitsune\_p2p\_proxy-0.0.25](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.25)

## [kitsune\_p2p\_transport\_quic-0.0.25](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.25)

## [kitsune\_p2p\_types-0.0.25](crates/kitsune_p2p_types/CHANGELOG.md#0.0.25)

## [hdk-0.0.138](crates/hdk/CHANGELOG.md#0.0.138)

- hdk: Bump rand version + fix getrandom (used by rand\_core and rand) to fetch randomness from host system when compiled to WebAssembly. [\#1445](https://github.com/holochain/holochain/pull/1445)

## [holochain\_zome\_types-0.0.37](crates/holochain_zome_types/CHANGELOG.md#0.0.37)

## [holochain\_deterministic\_integrity-0.0.10](crates/hdi/CHANGELOG.md#0.0.10)

## [hdk\_derive-0.0.37](crates/hdk_derive/CHANGELOG.md#0.0.37)

## [holochain\_integrity\_types-0.0.9](crates/holochain_integrity_types/CHANGELOG.md#0.0.9)

- Countersigning now accepts optional additional signers but the first must be the enzyme [\#1394](https://github.com/holochain/holochain/pull/1394)
- The first agent in countersigning is always the enzyme if enzymatic [\#1394](https://github.com/holochain/holochain/pull/1394)

## [kitsune\_p2p\_timestamp-0.0.10](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.0.10)

## [holo\_hash-0.0.29](crates/holo_hash/CHANGELOG.md#0.0.29)

## [kitsune\_p2p\_dht\_arc-0.0.12](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.12)

## [fixt-0.0.13](crates/fixt/CHANGELOG.md#0.0.13)

# 20220616.084359

- Docs: Update OS support in repository README and link to developer environment setup.

## [holochain\_cli-0.0.42](crates/holochain_cli/CHANGELOG.md#0.0.42)

## [holochain\_cli\_sandbox-0.0.38](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.38)

## [holochain\_cli\_bundle-0.0.38](crates/holochain_cli_bundle/CHANGELOG.md#0.0.38)

## [holochain-0.0.144](crates/holochain/CHANGELOG.md#0.0.144)

- Add functional stub for `x_salsa20_poly1305_shared_secret_create_random` [\#1410](https://github.com/holochain/holochain/pull/1410)
- Add functional stub for `x_salsa20_poly1305_shared_secret_export` [\#1410](https://github.com/holochain/holochain/pull/1410)
- Add functional stub for `x_salsa20_poly1305_shared_secret_ingest` [\#1410](https://github.com/holochain/holochain/pull/1410)
- Limit conductor calls to `10_000_000_000` Wasm operations [\#1386](https://github.com/holochain/holochain/pull/1386)

## [holochain\_test\_wasm\_common-0.0.38](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.38)

## [holochain\_conductor\_api-0.0.44](crates/holochain_conductor_api/CHANGELOG.md#0.0.44)

## [holochain\_wasm\_test\_utils-0.0.43](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.43)

## [holochain\_cascade-0.0.44](crates/holochain_cascade/CHANGELOG.md#0.0.44)

## [holochain\_state-0.0.44](crates/holochain_state/CHANGELOG.md#0.0.44)

## [holochain\_p2p-0.0.42](crates/holochain_p2p/CHANGELOG.md#0.0.42)

## [holochain\_types-0.0.42](crates/holochain_types/CHANGELOG.md#0.0.42)

### Integrity / Coordinator Changes [\#1325](https://github.com/holochain/holochain/pull/1325)

### Added

- `GlobalZomeTypes` type that holds all a dna’s zome types.
- `ToSqlStatement` trait for converting a type to a SQL statement.
- `InlineZomeSet` for creating a set of integrity and coordinator inline zomes.
- `DnaManifest` takes dependencies for coordinator zomes. These are the names of integrity zomes and must be within the same manifest.
- `DnaManifest` verifies that all zome names are unique.
- `DnaManifest` verifies that dependency names exists and are integrity zomes.
- `DnaFile` can hot swap coordinator zomes. Existing zomes are replaced and new zome names are appended.

### Changed

- `DnaStore` is now a `RibosomeStore`.
- `DnaManifest` now has an integrity key for all values that will change the dna hash.
- `DnaManifest` now has an optional coordinator key for adding coordinators zomes on install.

## [holochain\_keystore-0.0.42](crates/holochain_keystore/CHANGELOG.md#0.0.42)

## [holochain\_sqlite-0.0.41](crates/holochain_sqlite/CHANGELOG.md#0.0.41)

## [kitsune\_p2p-0.0.36](crates/kitsune_p2p/CHANGELOG.md#0.0.36)

## [mr\_bundle-0.0.13](crates/mr_bundle/CHANGELOG.md#0.0.13)

## [hdk-0.0.137](crates/hdk/CHANGELOG.md#0.0.137)

- hdk: Use newest wasmer and introduces `wasm_error!` macro to capture line numbers for wasm errors [\#1380](https://github.com/holochain/holochain/pull/1380)
- Docs: Restructure main page sections and add several intra-doc lnks [\#1418](https://github.com/holochain/holochain/pull/1418)
- hdk: Add functional stub for `x_salsa20_poly1305_shared_secret_create_random` [\#1410](https://github.com/holochain/holochain/pull/1410)
- hdk: Add functional stub for `x_salsa20_poly1305_shared_secret_export` [\#1410](https://github.com/holochain/holochain/pull/1410)
- hdk: Add functional stub for `x_salsa20_poly1305_shared_secret_ingest` [\#1410](https://github.com/holochain/holochain/pull/1410)
- Bump wasmer to 0.0.80 [\#1386](https://github.com/holochain/holochain/pull/1386)

### Integrity / Coordinator Changes [\#1325](https://github.com/holochain/holochain/pull/1325)

### Added

- `get_links` and `get_link_details` take a `TryInto<LinkTypesRages>`. See the link test wasm for examples.

### Removed

- `entry_def_index` and `entry_type` macros are no longer needed.

### Changed

- `call` and `call_remote` now take an `Into<ZomeName>` instead of a `ZomeName`.
- `create_link` takes a `TryInto<LinkType>` instead of an `Into<LinkType>`.
- `update` takes `UpdateInput` instead of a `HeaderHash` and `CreateInput`.
- `create_entry` takes a type that can try into an `EntryDefIndex` and `EntryVisibility` instead of implementing `EntryDefRegistration`.
- `update_entry` takes the previous header hash and a try into `Entry` instead of a `EntryDefRegistration`.
- `Path` now must be `typed(LinkType)` to use any functionality that creates or gets links.

## [holochain\_zome\_types-0.0.36](crates/holochain_zome_types/CHANGELOG.md#0.0.36)

- Bump wasmer to 0.0.80 [\#1386](https://github.com/holochain/holochain/pull/1386)

### Integrity / Coordinator Changes [\#1325](https://github.com/holochain/holochain/pull/1325)

### Added

- `ZomeDef` now holds dependencies for the zome.
- `EntryDefLocation` is either an `EntryDefIndex` or a `CapClaim` or a `CapGrant`.

### Changed

- Zomes are now generic over integrity and coordinator.

- `ZomeDef` is now wrapped in either `IntegrityZomeDef` or `CoordinatorZomeDef`.

- `GetLinksInput` takes a `LinkTypeRanges` for filtering on `LinkType`.

- `CreateInput` takes an `EntryDefLocation` for and an `EntryVisibility` for the entry.

- `UpdateInput` doesn’t take a `CreateInput` anymore.

- `UpdateInput` takes an `Entry` and `ChainTopOrdering`.

- `DnaDef` has split zomes into integrity and coordinator.

- `DnaDef` coordinator zomes do not change the `DnaHash`.

- Docs: Describe init callback and link to WASM examples [\#1418](https://github.com/holochain/holochain/pull/1418)

## [holochain\_deterministic\_integrity-0.0.9](crates/hdi/CHANGELOG.md#0.0.9)

- Bump wasmer to 0.0.80 [\#1386](https://github.com/holochain/holochain/pull/1386)

### Integrity / Coordinator Changes [\#1325](https://github.com/holochain/holochain/pull/1325)

### Added

- `EntryTypesHelper` helper trait for deserializing to the correct `Entry`.
- `LinkTypesHelper` helper trait for creating `LinkTypeRanges` that fit the current local scope.

### Removed

- `register_entry!` macro as it is no longer needed. Use `hdk_derive::hdk_entry_defs`.

## [hdk\_derive-0.0.36](crates/hdk_derive/CHANGELOG.md#0.0.36)

## [holochain\_integrity\_types-0.0.8](crates/holochain_integrity_types/CHANGELOG.md#0.0.8)

- KeyRef (opaque reference to a secretbox shared secret) is now an unsized byte slice [\#1410](https://github.com/holochain/holochain/pull/1410)

### Integrity / Coordinator Changes [\#1325](https://github.com/holochain/holochain/pull/1325)

### Added

- `ZomeInfo` now contains the `ScopedZomeTypesSet`. This is all the zome types that are in scope for the calling zome.
- `LinkTypeRanges` for are used querying of links.
- `ScopedZomeTypesSet` and `ScopedZomeTypes` for scoping between local and global zome types.
- `GlobalZomeTypeId` and `LocalZomeTypeId` for identifying zome types within different scopes.
- `UnitEnum` trait for associating an enum with non-unit variants with an equivalent unit variants.
- `EntryDefRegistration` for associating entry defs with entry types.

### Removed

- `EntryDefs::entry_def_index_from_id` is removed because it’s no longer possible to go from an `EntryDefId` to a `GlobalZomeTypeId` as `EntryDefId` is not globally unique.
- `ZomeInfo::matches_entry_def_id` for the same reason as `EntryDefs::entry_def_index_from_id`
- `require_validation_type` is removed because it is no longer used.
- `ZomeId` from `CreateLink` as it’s no longer needed because `LinkType` is a `GlobalZomeTypeId`.
- `ZomeId` from `AppEntryType` as it’s no longer needed because `EntryDefIndex` is a `GlobalZomeTypeId`

### Changed

- ZomeName is now a `Cow<'static, str>` instead of a `String`.

## [holo\_hash-0.0.28](crates/holo_hash/CHANGELOG.md#0.0.28)

## [fixt-0.0.12](crates/fixt/CHANGELOG.md#0.0.12)

# 20220608.011447

## [holochain\_cli-0.0.41](crates/holochain_cli/CHANGELOG.md#0.0.41)

## [holochain\_cli\_sandbox-0.0.37](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.37)

## [holochain\_cli\_bundle-0.0.37](crates/holochain_cli_bundle/CHANGELOG.md#0.0.37)

## [holochain-0.0.143](crates/holochain/CHANGELOG.md#0.0.143)

## [holochain\_test\_wasm\_common-0.0.37](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.37)

## [holochain\_conductor\_api-0.0.43](crates/holochain_conductor_api/CHANGELOG.md#0.0.43)

## [holochain\_wasm\_test\_utils-0.0.42](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.42)

## [holochain\_cascade-0.0.43](crates/holochain_cascade/CHANGELOG.md#0.0.43)

## [holochain\_state-0.0.43](crates/holochain_state/CHANGELOG.md#0.0.43)

## [holochain\_p2p-0.0.41](crates/holochain_p2p/CHANGELOG.md#0.0.41)

## [holochain\_types-0.0.41](crates/holochain_types/CHANGELOG.md#0.0.41)

## [holochain\_keystore-0.0.41](crates/holochain_keystore/CHANGELOG.md#0.0.41)

- Docs: Crate README generated from crate level doc comments [\#1392](https://github.com/holochain/holochain/pull/1392).

## [hdk-0.0.136](crates/hdk/CHANGELOG.md#0.0.136)

- Docs: Crate README generated from crate level doc comments [\#1392](https://github.com/holochain/holochain/pull/1392).

# 20220601.012853

## [holochain\_cli-0.0.40](crates/holochain_cli/CHANGELOG.md#0.0.40)

## [holochain\_cli\_sandbox-0.0.36](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.36)

## [holochain\_cli\_bundle-0.0.36](crates/holochain_cli_bundle/CHANGELOG.md#0.0.36)

## [holochain-0.0.142](crates/holochain/CHANGELOG.md#0.0.142)

## [holochain\_websocket-0.0.39](crates/holochain_websocket/CHANGELOG.md#0.0.39)

## [holochain\_test\_wasm\_common-0.0.36](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.36)

## [holochain\_conductor\_api-0.0.42](crates/holochain_conductor_api/CHANGELOG.md#0.0.42)

## [holochain\_wasm\_test\_utils-0.0.41](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.41)

## [holochain\_cascade-0.0.42](crates/holochain_cascade/CHANGELOG.md#0.0.42)

## [holochain\_state-0.0.42](crates/holochain_state/CHANGELOG.md#0.0.42)

## [holochain\_p2p-0.0.40](crates/holochain_p2p/CHANGELOG.md#0.0.40)

## [holochain\_types-0.0.40](crates/holochain_types/CHANGELOG.md#0.0.40)

## [holochain\_keystore-0.0.40](crates/holochain_keystore/CHANGELOG.md#0.0.40)

## [holochain\_sqlite-0.0.40](crates/holochain_sqlite/CHANGELOG.md#0.0.40)

## [kitsune\_p2p-0.0.35](crates/kitsune_p2p/CHANGELOG.md#0.0.35)

## [hdk-0.0.135](crates/hdk/CHANGELOG.md#0.0.135)

## [holochain\_zome\_types-0.0.35](crates/holochain_zome_types/CHANGELOG.md#0.0.35)

## [holochain\_deterministic\_integrity-0.0.8](crates/hdi/CHANGELOG.md#0.0.8)

## [hdk\_derive-0.0.35](crates/hdk_derive/CHANGELOG.md#0.0.35)

## [holochain\_integrity\_types-0.0.7](crates/holochain_integrity_types/CHANGELOG.md#0.0.7)

## [holo\_hash-0.0.27](crates/holo_hash/CHANGELOG.md#0.0.27)

# 20220525.012131

## [holochain\_cli-0.0.39](crates/holochain_cli/CHANGELOG.md#0.0.39)

## [holochain\_cli\_sandbox-0.0.35](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.35)

## [holochain\_cli\_bundle-0.0.35](crates/holochain_cli_bundle/CHANGELOG.md#0.0.35)

## [holochain-0.0.141](crates/holochain/CHANGELOG.md#0.0.141)

## [holochain\_test\_wasm\_common-0.0.35](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.35)

## [holochain\_conductor\_api-0.0.41](crates/holochain_conductor_api/CHANGELOG.md#0.0.41)

- Docs: Unify and clean up docs for admin and app interface and conductor config. [\#1391](https://github.com/holochain/holochain/pull/1391)

## [holochain\_wasm\_test\_utils-0.0.40](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.40)

## [holochain\_cascade-0.0.41](crates/holochain_cascade/CHANGELOG.md#0.0.41)

## [holochain\_state-0.0.41](crates/holochain_state/CHANGELOG.md#0.0.41)

## [holochain\_p2p-0.0.39](crates/holochain_p2p/CHANGELOG.md#0.0.39)

## [holochain\_types-0.0.39](crates/holochain_types/CHANGELOG.md#0.0.39)

## [holochain\_keystore-0.0.39](crates/holochain_keystore/CHANGELOG.md#0.0.39)

## [holochain\_sqlite-0.0.39](crates/holochain_sqlite/CHANGELOG.md#0.0.39)

## [kitsune\_p2p-0.0.34](crates/kitsune_p2p/CHANGELOG.md#0.0.34)

## [mr\_bundle-0.0.12](crates/mr_bundle/CHANGELOG.md#0.0.12)

## [hdk-0.0.134](crates/hdk/CHANGELOG.md#0.0.134)

## [holochain\_zome\_types-0.0.34](crates/holochain_zome_types/CHANGELOG.md#0.0.34)

## [holochain\_deterministic\_integrity-0.0.7](crates/hdi/CHANGELOG.md#0.0.7)

- Fix broken wasm tracing. [PR](https://github.com/holochain/holochain/pull/1389).

## [hdk\_derive-0.0.34](crates/hdk_derive/CHANGELOG.md#0.0.34)

## [holochain\_integrity\_types-0.0.6](crates/holochain_integrity_types/CHANGELOG.md#0.0.6)

## [holo\_hash-0.0.26](crates/holo_hash/CHANGELOG.md#0.0.26)

# 20220518.010753

## [holochain\_cli-0.0.38](crates/holochain_cli/CHANGELOG.md#0.0.38)

## [holochain\_cli\_sandbox-0.0.34](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.34)

## [holochain\_cli\_bundle-0.0.34](crates/holochain_cli_bundle/CHANGELOG.md#0.0.34)

## [holochain-0.0.140](crates/holochain/CHANGELOG.md#0.0.140)

## [holochain\_websocket-0.0.38](crates/holochain_websocket/CHANGELOG.md#0.0.38)

## [holochain\_test\_wasm\_common-0.0.34](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.34)

## [holochain\_conductor\_api-0.0.40](crates/holochain_conductor_api/CHANGELOG.md#0.0.40)

## [holochain\_wasm\_test\_utils-0.0.39](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.39)

## [holochain\_cascade-0.0.40](crates/holochain_cascade/CHANGELOG.md#0.0.40)

## [holochain\_state-0.0.40](crates/holochain_state/CHANGELOG.md#0.0.40)

## [holochain\_p2p-0.0.38](crates/holochain_p2p/CHANGELOG.md#0.0.38)

## [holochain\_types-0.0.38](crates/holochain_types/CHANGELOG.md#0.0.38)

## [holochain\_keystore-0.0.38](crates/holochain_keystore/CHANGELOG.md#0.0.38)

## [holochain\_sqlite-0.0.38](crates/holochain_sqlite/CHANGELOG.md#0.0.38)

## [kitsune\_p2p-0.0.33](crates/kitsune_p2p/CHANGELOG.md#0.0.33)

## [hdk-0.0.133](crates/hdk/CHANGELOG.md#0.0.133)

## [holochain\_deterministic\_integrity-0.0.6](crates/hdi/CHANGELOG.md#0.0.6)

# 20220511.012519

## [holochain\_cli-0.0.37](crates/holochain_cli/CHANGELOG.md#0.0.37)

## [holochain\_cli\_sandbox-0.0.33](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.33)

## [holochain\_cli\_bundle-0.0.33](crates/holochain_cli_bundle/CHANGELOG.md#0.0.33)

## [holochain-0.0.139](crates/holochain/CHANGELOG.md#0.0.139)

- Update lair to 0.1.3 - largely just documentation updates, but also re-introduces some dependency pinning to fix mismatch client/server version check [\#1377](https://github.com/holochain/holochain/pull/1377)

## [holochain\_websocket-0.0.37](crates/holochain_websocket/CHANGELOG.md#0.0.37)

## [holochain\_test\_wasm\_common-0.0.33](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.33)

## [holochain\_conductor\_api-0.0.39](crates/holochain_conductor_api/CHANGELOG.md#0.0.39)

## [holochain\_cascade-0.0.39](crates/holochain_cascade/CHANGELOG.md#0.0.39)

## [holochain\_state-0.0.39](crates/holochain_state/CHANGELOG.md#0.0.39)

## [holochain\_wasm\_test\_utils-0.0.38](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.38)

## [holochain\_p2p-0.0.37](crates/holochain_p2p/CHANGELOG.md#0.0.37)

## [kitsune\_p2p\_bootstrap-0.0.11](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.0.11)

## [holochain\_types-0.0.37](crates/holochain_types/CHANGELOG.md#0.0.37)

## [holochain\_keystore-0.0.37](crates/holochain_keystore/CHANGELOG.md#0.0.37)

## [holochain\_sqlite-0.0.37](crates/holochain_sqlite/CHANGELOG.md#0.0.37)

## [kitsune\_p2p-0.0.32](crates/kitsune_p2p/CHANGELOG.md#0.0.32)

## [kitsune\_p2p\_proxy-0.0.24](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.24)

## [kitsune\_p2p\_transport\_quic-0.0.24](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.24)

## [kitsune\_p2p\_types-0.0.24](crates/kitsune_p2p_types/CHANGELOG.md#0.0.24)

## [hdk-0.0.132](crates/hdk/CHANGELOG.md#0.0.132)

- hdk: Provide `Into<AnyLinkableHash>` impl for `EntryHash` and `HeaderHash`. This allows `create_link` and `get_links` to be used directly with EntryHash and HeaderHash arguments, rather than needing to construct an `AnyLinkableHash` explicitly.

## [holochain\_zome\_types-0.0.33](crates/holochain_zome_types/CHANGELOG.md#0.0.33)

## [holochain\_deterministic\_integrity-0.0.5](crates/hdi/CHANGELOG.md#0.0.5)

## [hdk\_derive-0.0.33](crates/hdk_derive/CHANGELOG.md#0.0.33)

## [holochain\_integrity\_types-0.0.5](crates/holochain_integrity_types/CHANGELOG.md#0.0.5)

## [holo\_hash-0.0.25](crates/holo_hash/CHANGELOG.md#0.0.25)

- Add `Into<AnyLinkableHash>` impl for `EntryHashB64` and `HeaderHashB64`
- Add some helpful methods for converting from a “composite” hash type (`AnyDhtHash` or `AnyLinkableHash`) into their respective primitive types:
  - `AnyDhtHash::into_primitive()`, returns an enum
  - `AnyDhtHash::into_entry_hash()`, returns `Option<EntryHash>`
  - `AnyDhtHash::into_header_hash()`, returns `Option<HeaderHash>`
  - `AnyLinkableHash::into_primitive()`, returns an enum
  - `AnyLinkableHash::into_entry_hash()`, returns `Option<EntryHash>`
  - `AnyLinkableHash::into_header_hash()`, returns `Option<HeaderHash>`
  - `AnyLinkableHash::into_external_hash()`, returns `Option<ExternalHash>`

# 20220505.103150

## [holochain\_cli-0.0.36](crates/holochain_cli/CHANGELOG.md#0.0.36)

## [holochain\_cli\_sandbox-0.0.32](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.32)

## [holochain-0.0.138](crates/holochain/CHANGELOG.md#0.0.138)

## [holochain\_conductor\_api-0.0.38](crates/holochain_conductor_api/CHANGELOG.md#0.0.38)

## [holochain\_cascade-0.0.38](crates/holochain_cascade/CHANGELOG.md#0.0.38)

## [holochain\_state-0.0.38](crates/holochain_state/CHANGELOG.md#0.0.38)

## [holochain\_wasm\_test\_utils-0.0.37](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.37)

# 20220429.205522

- Docs: Fix intra-doc links in all crates [\#1323](https://github.com/holochain/holochain/pull/1323)

## [holochain\_cli-0.0.35](crates/holochain_cli/CHANGELOG.md#0.0.35)

## [holochain\_cli\_sandbox-0.0.31](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.31)

## [holochain\_cli\_bundle-0.0.32](crates/holochain_cli_bundle/CHANGELOG.md#0.0.32)

## [holochain-0.0.137](crates/holochain/CHANGELOG.md#0.0.137)

- Docs: Fix intra-doc links in all crates [\#1323](https://github.com/holochain/holochain/pull/1323)
- Update legacy lair to 0.0.10 - allowing “panicky” flag [\#1349](https://github.com/holochain/holochain/pull/1349)
- Udpate lair to 0.1.1 - allowing usage in path with whitespace [\#1349](https://github.com/holochain/holochain/pull/1349)

## [holochain\_websocket-0.0.36](crates/holochain_websocket/CHANGELOG.md#0.0.36)

## [holochain\_test\_wasm\_common-0.0.32](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.32)

## [holochain\_conductor\_api-0.0.37](crates/holochain_conductor_api/CHANGELOG.md#0.0.37)

- Docs: Fix intra-doc links in crates `holochain_conductor_api` and `holochain_state` [\#1323](https://github.com/holochain/holochain/pull/1323)

## [holochain\_cascade-0.0.37](crates/holochain_cascade/CHANGELOG.md#0.0.37)

## [holochain\_state-0.0.37](crates/holochain_state/CHANGELOG.md#0.0.37)

- Docs: Fix intra-doc links in crates `holochain_conductor_api` and `holochain_state` [\#1323](https://github.com/holochain/holochain/pull/1323)

## [holochain\_wasm\_test\_utils-0.0.36](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.36)

## [holochain\_p2p-0.0.36](crates/holochain_p2p/CHANGELOG.md#0.0.36)

## [kitsune\_p2p\_bootstrap-0.0.10](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.0.10)

## [holochain\_types-0.0.36](crates/holochain_types/CHANGELOG.md#0.0.36)

## [holochain\_keystore-0.0.36](crates/holochain_keystore/CHANGELOG.md#0.0.36)

## [holochain\_sqlite-0.0.36](crates/holochain_sqlite/CHANGELOG.md#0.0.36)

## [kitsune\_p2p-0.0.31](crates/kitsune_p2p/CHANGELOG.md#0.0.31)

## [kitsune\_p2p\_proxy-0.0.23](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.23)

## [kitsune\_p2p\_transport\_quic-0.0.23](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.23)

## [kitsune\_p2p\_types-0.0.23](crates/kitsune_p2p_types/CHANGELOG.md#0.0.23)

## [mr\_bundle-0.0.11](crates/mr_bundle/CHANGELOG.md#0.0.11)

## [holochain\_util-0.0.10](crates/holochain_util/CHANGELOG.md#0.0.10)

## [hdk-0.0.131](crates/hdk/CHANGELOG.md#0.0.131)

- Docs: Fix intra-doc links in all crates [\#1323](https://github.com/holochain/holochain/pull/1323)

## [holochain\_zome\_types-0.0.32](crates/holochain_zome_types/CHANGELOG.md#0.0.32)

- Docs: Fix intra-doc links in all crates [\#1323](https://github.com/holochain/holochain/pull/1323)

## [holochain\_deterministic\_integrity-0.0.4](crates/hdi/CHANGELOG.md#0.0.4)

## [hdk\_derive-0.0.32](crates/hdk_derive/CHANGELOG.md#0.0.32)

## [holochain\_integrity\_types-0.0.4](crates/holochain_integrity_types/CHANGELOG.md#0.0.4)

- Docs: Fix intra-doc links in all crates [\#1323](https://github.com/holochain/holochain/pull/1323)

## [kitsune\_p2p\_timestamp-0.0.9](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.0.9)

## [holo\_hash-0.0.24](crates/holo_hash/CHANGELOG.md#0.0.24)

## [fixt-0.0.11](crates/fixt/CHANGELOG.md#0.0.11)

- Docs: Fix intra-doc links in all crates [\#1323](https://github.com/holochain/holochain/pull/1323)

# 20220421.145237

## [holochain\_cli-0.0.34](crates/holochain_cli/CHANGELOG.md#0.0.34)

## [holochain\_cli\_sandbox-0.0.30](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.30)

## [holochain\_cli\_bundle-0.0.31](crates/holochain_cli_bundle/CHANGELOG.md#0.0.31)

## [holochain-0.0.136](crates/holochain/CHANGELOG.md#0.0.136)

## [holochain\_websocket-0.0.35](crates/holochain_websocket/CHANGELOG.md#0.0.35)

## [holochain\_test\_wasm\_common-0.0.31](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.31)

## [holochain\_conductor\_api-0.0.36](crates/holochain_conductor_api/CHANGELOG.md#0.0.36)

## [holochain\_cascade-0.0.36](crates/holochain_cascade/CHANGELOG.md#0.0.36)

## [holochain\_state-0.0.36](crates/holochain_state/CHANGELOG.md#0.0.36)

## [holochain\_wasm\_test\_utils-0.0.35](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.35)

## [holochain\_p2p-0.0.35](crates/holochain_p2p/CHANGELOG.md#0.0.35)

## [holochain\_types-0.0.35](crates/holochain_types/CHANGELOG.md#0.0.35)

## [holochain\_keystore-0.0.35](crates/holochain_keystore/CHANGELOG.md#0.0.35)

## [holochain\_sqlite-0.0.35](crates/holochain_sqlite/CHANGELOG.md#0.0.35)

## [hdk-0.0.130](crates/hdk/CHANGELOG.md#0.0.130)

## [holochain\_zome\_types-0.0.31](crates/holochain_zome_types/CHANGELOG.md#0.0.31)

## [holochain\_deterministic\_integrity-0.0.3](crates/hdi/CHANGELOG.md#0.0.3)

## [hdk\_derive-0.0.31](crates/hdk_derive/CHANGELOG.md#0.0.31)

## [holochain\_integrity\_types-0.0.3](crates/holochain_integrity_types/CHANGELOG.md#0.0.3)

# 20220414.075333

## [holochain\_cli-0.0.33](crates/holochain_cli/CHANGELOG.md#0.0.33)

## [holochain\_cli\_sandbox-0.0.29](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.29)

## [holochain-0.0.135](crates/holochain/CHANGELOG.md#0.0.135)

## [holochain\_test\_wasm\_common-0.0.30](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.30)

## [holochain\_conductor\_api-0.0.35](crates/holochain_conductor_api/CHANGELOG.md#0.0.35)

## [holochain\_cascade-0.0.35](crates/holochain_cascade/CHANGELOG.md#0.0.35)

## [holochain\_state-0.0.35](crates/holochain_state/CHANGELOG.md#0.0.35)

## [hdk-0.0.129](crates/hdk/CHANGELOG.md#0.0.129)

## [holochain\_deterministic\_integrity-0.0.2](crates/hdi/CHANGELOG.md#0.0.2)

# 20220413.011152

## [holochain\_cli-0.0.32](crates/holochain_cli/CHANGELOG.md#0.0.32)

- Fixed broken links in Rust docs [\#1284](https://github.com/holochain/holochain/pull/1284)

## [holochain\_cli\_sandbox-0.0.28](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.28)

- `hc sandbox` command for installing happs was limited to 16mb websocket message limit and would error if given a large happ bundle. now it won’t.  [\#1322](https://github.com/holochain/holochain/pull/1322)
- Fixed broken links in Rust docs [\#1284](https://github.com/holochain/holochain/pull/1284)

## [holochain\_cli\_bundle-0.0.30](crates/holochain_cli_bundle/CHANGELOG.md#0.0.30)

## [holochain-0.0.134](crates/holochain/CHANGELOG.md#0.0.134)

## [holochain\_websocket-0.0.34](crates/holochain_websocket/CHANGELOG.md#0.0.34)

## [holochain\_test\_wasm\_common-0.0.29](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.29)

## [holochain\_conductor\_api-0.0.34](crates/holochain_conductor_api/CHANGELOG.md#0.0.34)

## [holochain\_cascade-0.0.34](crates/holochain_cascade/CHANGELOG.md#0.0.34)

## [holochain\_state-0.0.34](crates/holochain_state/CHANGELOG.md#0.0.34)

## [holochain\_wasm\_test\_utils-0.0.34](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.34)

## [holochain\_p2p-0.0.34](crates/holochain_p2p/CHANGELOG.md#0.0.34)

## [kitsune\_p2p\_bootstrap-0.0.9](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.0.9)

## [holochain\_types-0.0.34](crates/holochain_types/CHANGELOG.md#0.0.34)

## [holochain\_keystore-0.0.34](crates/holochain_keystore/CHANGELOG.md#0.0.34)

## [holochain\_sqlite-0.0.34](crates/holochain_sqlite/CHANGELOG.md#0.0.34)

## [kitsune\_p2p-0.0.30](crates/kitsune_p2p/CHANGELOG.md#0.0.30)

## [hdk-0.0.128](crates/hdk/CHANGELOG.md#0.0.128)

- hdk: Adds external hash type for data that has a DHT location but does not exist on the DHT [\#1298](https://github.com/holochain/holochain/pull/1298)
- hdk: Adds compound hash type for linkable hashes [\#1308](https://github.com/holochain/holochain/pull/1308)
- hdk: Missing dependencies are fetched async for validation [\#1268](https://github.com/holochain/holochain/pull/1268)

## [holochain\_zome\_types-0.0.30](crates/holochain_zome_types/CHANGELOG.md#0.0.30)

## [holochain\_deterministic\_integrity-0.0.1](crates/hdi/CHANGELOG.md#0.0.1)

## [hdk\_derive-0.0.30](crates/hdk_derive/CHANGELOG.md#0.0.30)

## [holochain\_integrity\_types-0.0.2](crates/holochain_integrity_types/CHANGELOG.md#0.0.2)

# 20220406.010602

## [holochain\_cli\_bundle-0.0.29](crates/holochain_cli_bundle/CHANGELOG.md#0.0.29)

## [holochain-0.0.133](crates/holochain/CHANGELOG.md#0.0.133)

## [holochain\_websocket-0.0.33](crates/holochain_websocket/CHANGELOG.md#0.0.33)

## [holochain\_test\_wasm\_common-0.0.28](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.28)

## [holochain\_conductor\_api-0.0.33](crates/holochain_conductor_api/CHANGELOG.md#0.0.33)

## [holochain\_cascade-0.0.33](crates/holochain_cascade/CHANGELOG.md#0.0.33)

## [holochain\_state-0.0.33](crates/holochain_state/CHANGELOG.md#0.0.33)

## [holochain\_wasm\_test\_utils-0.0.33](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.33)

## [holochain\_p2p-0.0.33](crates/holochain_p2p/CHANGELOG.md#0.0.33)

## [kitsune\_p2p\_bootstrap-0.0.8](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.0.8)

## [holochain\_types-0.0.33](crates/holochain_types/CHANGELOG.md#0.0.33)

## [holochain\_keystore-0.0.33](crates/holochain_keystore/CHANGELOG.md#0.0.33)

## [holochain\_sqlite-0.0.33](crates/holochain_sqlite/CHANGELOG.md#0.0.33)

## [kitsune\_p2p-0.0.29](crates/kitsune_p2p/CHANGELOG.md#0.0.29)

## [mr\_bundle-0.0.10](crates/mr_bundle/CHANGELOG.md#0.0.10)

## [hdk\_derive-0.0.29](crates/hdk_derive/CHANGELOG.md#0.0.29)

## [holochain\_zome\_types-0.0.29](crates/holochain_zome_types/CHANGELOG.md#0.0.29)

## [holochain\_integrity\_types-0.0.1](crates/holochain_integrity_types/CHANGELOG.md#0.0.1)

## [kitsune\_p2p\_timestamp-0.0.8](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.0.8)

- **BREAKING**: All chrono logic is behind the `chrono` feature flag which is on by default. If you are using this crate with `no-default-features` you will no longer have access to any chrono related functionality.

## [holo\_hash-0.0.23](crates/holo_hash/CHANGELOG.md#0.0.23)

# 20220330.010719

## [holochain-0.0.132](crates/holochain/CHANGELOG.md#0.0.132)

## [holochain\_test\_wasm\_common-0.0.27](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.27)

## [holochain\_cascade-0.0.32](crates/holochain_cascade/CHANGELOG.md#0.0.32)

## [holochain\_websocket-0.0.32](crates/holochain_websocket/CHANGELOG.md#0.0.32)

## [holochain\_conductor\_api-0.0.32](crates/holochain_conductor_api/CHANGELOG.md#0.0.32)

## [holochain\_state-0.0.32](crates/holochain_state/CHANGELOG.md#0.0.32)

## [holochain\_wasm\_test\_utils-0.0.32](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.32)

## [holochain\_p2p-0.0.32](crates/holochain_p2p/CHANGELOG.md#0.0.32)

## [kitsune\_p2p\_bootstrap-0.0.7](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.0.7)

## [holochain\_cli\_bundle-0.0.28](crates/holochain_cli_bundle/CHANGELOG.md#0.0.28)

## [holochain\_types-0.0.32](crates/holochain_types/CHANGELOG.md#0.0.32)

## [holochain\_keystore-0.0.32](crates/holochain_keystore/CHANGELOG.md#0.0.32)

## [holochain\_sqlite-0.0.32](crates/holochain_sqlite/CHANGELOG.md#0.0.32)

## [kitsune\_p2p-0.0.28](crates/kitsune_p2p/CHANGELOG.md#0.0.28)

## [kitsune\_p2p\_proxy-0.0.22](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.22)

## [kitsune\_p2p\_transport\_quic-0.0.22](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.22)

## [kitsune\_p2p\_types-0.0.22](crates/kitsune_p2p_types/CHANGELOG.md#0.0.22)

## [hdk-0.0.127](crates/hdk/CHANGELOG.md#0.0.127)

## [hdk\_derive-0.0.28](crates/hdk_derive/CHANGELOG.md#0.0.28)

## [holochain\_zome\_types-0.0.28](crates/holochain_zome_types/CHANGELOG.md#0.0.28)

## [holo\_hash-0.0.22](crates/holo_hash/CHANGELOG.md#0.0.22)

## [kitsune\_p2p\_dht\_arc-0.0.11](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.11)

- **BREAKING** Arcs are now “unidirectional”, meaning rather than the agent location defining the centerpoint of the storage arc, the agent location defines the left edge of the arc.

This is a huge change, particularly to gossip behavior. With bidirectional arcs, when peers have roughly equivalently sized arcs, half of the peers who have overlapping arcs will not see each other or gossip with each other because their centerpoints are not contained within each others’ arcs. With unidirectional arcs, this problem is removed at the expense of making peer discovery asymmmetrical, which we have found to have no adverse effects.

## [fixt-0.0.10](crates/fixt/CHANGELOG.md#0.0.10)

# 20220323.023956

## [holochain-0.0.131](crates/holochain/CHANGELOG.md#0.0.131)

- When joining the network set arc size to previous value if available instead of full to avoid network load [1287](https://github.com/holochain/holochain/pull/1287)

## [holochain\_test\_wasm\_common-0.0.26](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.26)

## [holochain\_cascade-0.0.31](crates/holochain_cascade/CHANGELOG.md#0.0.31)

## [holochain\_websocket-0.0.31](crates/holochain_websocket/CHANGELOG.md#0.0.31)

## [holochain\_conductor\_api-0.0.31](crates/holochain_conductor_api/CHANGELOG.md#0.0.31)

## [holochain\_state-0.0.31](crates/holochain_state/CHANGELOG.md#0.0.31)

## [holochain\_wasm\_test\_utils-0.0.31](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.31)

## [holochain\_p2p-0.0.31](crates/holochain_p2p/CHANGELOG.md#0.0.31)

## [kitsune\_p2p\_bootstrap-0.0.6](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.0.6)

## [holochain\_cli\_bundle-0.0.27](crates/holochain_cli_bundle/CHANGELOG.md#0.0.27)

## [holochain\_types-0.0.31](crates/holochain_types/CHANGELOG.md#0.0.31)

## [holochain\_keystore-0.0.31](crates/holochain_keystore/CHANGELOG.md#0.0.31)

## [holochain\_sqlite-0.0.31](crates/holochain_sqlite/CHANGELOG.md#0.0.31)

## [kitsune\_p2p-0.0.27](crates/kitsune_p2p/CHANGELOG.md#0.0.27)

## [kitsune\_p2p\_proxy-0.0.21](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.21)

## [kitsune\_p2p\_transport\_quic-0.0.21](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.21)

## [kitsune\_p2p\_types-0.0.21](crates/kitsune_p2p_types/CHANGELOG.md#0.0.21)

## [mr\_bundle-0.0.9](crates/mr_bundle/CHANGELOG.md#0.0.9)

## [holochain\_util-0.0.9](crates/holochain_util/CHANGELOG.md#0.0.9)

## [hdk-0.0.126](crates/hdk/CHANGELOG.md#0.0.126)

- Docs: Explain how hashes in Holochain are composed and its components on the module page for `hdk::hash` [\#1299](https://github.com/holochain/holochain/pull/1299).

# 20220316.022611

## [holochain-0.0.130](crates/holochain/CHANGELOG.md#0.0.130)

- Workflow errors generally now log rather than abort the current app [1279](https://github.com/holochain/holochain/pull/1279/files)

## [holochain\_test\_wasm\_common-0.0.25](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.25)

## [holochain\_cascade-0.0.30](crates/holochain_cascade/CHANGELOG.md#0.0.30)

## [holochain\_cli-0.0.31](crates/holochain_cli/CHANGELOG.md#0.0.31)

## [holochain\_cli\_sandbox-0.0.27](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.27)

## [holochain\_websocket-0.0.30](crates/holochain_websocket/CHANGELOG.md#0.0.30)

## [holochain\_conductor\_api-0.0.30](crates/holochain_conductor_api/CHANGELOG.md#0.0.30)

## [holochain\_state-0.0.30](crates/holochain_state/CHANGELOG.md#0.0.30)

## [holochain\_wasm\_test\_utils-0.0.30](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.30)

## [holochain\_p2p-0.0.30](crates/holochain_p2p/CHANGELOG.md#0.0.30)

## [holochain\_cli\_bundle-0.0.26](crates/holochain_cli_bundle/CHANGELOG.md#0.0.26)

## [holochain\_types-0.0.30](crates/holochain_types/CHANGELOG.md#0.0.30)

## [holochain\_keystore-0.0.30](crates/holochain_keystore/CHANGELOG.md#0.0.30)

## [holochain\_sqlite-0.0.30](crates/holochain_sqlite/CHANGELOG.md#0.0.30)

## [hdk-0.0.125](crates/hdk/CHANGELOG.md#0.0.125)

- hdk: link base and target are no longer required to exist on the current DHT and aren’t made available via. validation ops (use must\_get\_entry instead) [\#1266](https://github.com/holochain/holochain/pull/1266)

## [hdk\_derive-0.0.27](crates/hdk_derive/CHANGELOG.md#0.0.27)

## [holochain\_zome\_types-0.0.27](crates/holochain_zome_types/CHANGELOG.md#0.0.27)

# 20220309.134939

## [holochain-0.0.129](crates/holochain/CHANGELOG.md#0.0.129)

## [holochain\_cascade-0.0.29](crates/holochain_cascade/CHANGELOG.md#0.0.29)

## [holochain\_cli-0.0.30](crates/holochain_cli/CHANGELOG.md#0.0.30)

## [holochain\_cli\_sandbox-0.0.26](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.26)

## [holochain\_websocket-0.0.29](crates/holochain_websocket/CHANGELOG.md#0.0.29)

## [holochain\_conductor\_api-0.0.29](crates/holochain_conductor_api/CHANGELOG.md#0.0.29)

## [holochain\_state-0.0.29](crates/holochain_state/CHANGELOG.md#0.0.29)

## [holochain\_wasm\_test\_utils-0.0.29](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.29)

## [holochain\_p2p-0.0.29](crates/holochain_p2p/CHANGELOG.md#0.0.29)

## [kitsune\_p2p\_bootstrap-0.0.5](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.0.5)

## [holochain\_cli\_bundle-0.0.25](crates/holochain_cli_bundle/CHANGELOG.md#0.0.25)

## [holochain\_types-0.0.29](crates/holochain_types/CHANGELOG.md#0.0.29)

## [holochain\_keystore-0.0.29](crates/holochain_keystore/CHANGELOG.md#0.0.29)

## [holochain\_sqlite-0.0.29](crates/holochain_sqlite/CHANGELOG.md#0.0.29)

## [kitsune\_p2p-0.0.26](crates/kitsune_p2p/CHANGELOG.md#0.0.26)

- Allow TLS session keylogging via tuning param `danger_tls_keylog` = `env_keylog`, and environment variable `SSLKEYLOGFILE` (See kitsune\_p2p crate api documentation). [\#1261](https://github.com/holochain/holochain/pull/1261)

## [kitsune\_p2p\_proxy-0.0.20](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.20)

## [kitsune\_p2p\_transport\_quic-0.0.20](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.20)

## [kitsune\_p2p\_types-0.0.20](crates/kitsune_p2p_types/CHANGELOG.md#0.0.20)

# 20220303.215755

## [holochain-0.0.128](crates/holochain/CHANGELOG.md#0.0.128)

- Proxy server chosen from bootstrap server proxy\_list [1242](https://github.com/holochain/holochain/pull/1242)

<!-- end list -->

``` yaml
network:
  transport_pool:
    - type: proxy
      proxy_config:
        type: remote_proxy_client_from_bootstrap
        bootstrap_url: https://bootstrap.holo.host
        fallback_proxy_url: ~
```

## [holochain\_test\_wasm\_common-0.0.24](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.24)

## [holochain\_cascade-0.0.28](crates/holochain_cascade/CHANGELOG.md#0.0.28)

## [holochain\_cli\_sandbox-0.0.25](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.25)

## [holochain\_websocket-0.0.28](crates/holochain_websocket/CHANGELOG.md#0.0.28)

## [holochain\_conductor\_api-0.0.28](crates/holochain_conductor_api/CHANGELOG.md#0.0.28)

## [holochain\_state-0.0.28](crates/holochain_state/CHANGELOG.md#0.0.28)

## [holochain\_wasm\_test\_utils-0.0.28](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.28)

## [holochain\_p2p-0.0.28](crates/holochain_p2p/CHANGELOG.md#0.0.28)

## [kitsune\_p2p\_bootstrap-0.0.4](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.0.4)

## [holochain\_cli-0.0.29](crates/holochain_cli/CHANGELOG.md#0.0.29)

## [holochain\_cli\_bundle-0.0.24](crates/holochain_cli_bundle/CHANGELOG.md#0.0.24)

## [holochain\_types-0.0.28](crates/holochain_types/CHANGELOG.md#0.0.28)

## [holochain\_keystore-0.0.28](crates/holochain_keystore/CHANGELOG.md#0.0.28)

## [holochain\_sqlite-0.0.28](crates/holochain_sqlite/CHANGELOG.md#0.0.28)

## [kitsune\_p2p-0.0.25](crates/kitsune_p2p/CHANGELOG.md#0.0.25)

- BREAKING: Gossip messages no longer contain the hash of the ops being gossiped. This is a breaking protocol change.
- Removed the unmaintained “simple-bloom” gossip module in favor of “sharded-gossip”

## [kitsune\_p2p\_proxy-0.0.19](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.19)

## [kitsune\_p2p\_transport\_quic-0.0.19](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.19)

## [kitsune\_p2p\_types-0.0.19](crates/kitsune_p2p_types/CHANGELOG.md#0.0.19)

## [kitsune\_p2p\_mdns-0.0.3](crates/kitsune_p2p_mdns/CHANGELOG.md#0.0.3)

## [mr\_bundle-0.0.8](crates/mr_bundle/CHANGELOG.md#0.0.8)

## [holochain\_util-0.0.8](crates/holochain_util/CHANGELOG.md#0.0.8)

## [hdk-0.0.124](crates/hdk/CHANGELOG.md#0.0.124)

## [hdk\_derive-0.0.26](crates/hdk_derive/CHANGELOG.md#0.0.26)

## [holochain\_zome\_types-0.0.26](crates/holochain_zome_types/CHANGELOG.md#0.0.26)

## [kitsune\_p2p\_timestamp-0.0.7](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.0.7)

## [holo\_hash-0.0.21](crates/holo_hash/CHANGELOG.md#0.0.21)

## [kitsune\_p2p\_dht\_arc-0.0.10](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.10)

## [fixt-0.0.9](crates/fixt/CHANGELOG.md#0.0.9)

# 20220223.090000

## [holochain-0.0.127](crates/holochain/CHANGELOG.md#0.0.127)

- **BREAKING CHANGE** App validation callbacks are now run per `Op`. There is now only a single validation callback `fn validate(op: Op) -> ExternResult<ValidateCallbackResult>` that is called for each `Op`. See the documentation for `Op` for more details on what data is passed to the callback. There are example use cases in `crates/test_utils/wasm/wasm_workspace/`. For example in the `validate` test wasm. To update an existing app, you to this version all `validate_*` callbacks including `validate_create_link` must be changed to the new `validate(..)` callback. [\#1212](https://github.com/holochain/holochain/pull/1212).

- `RegisterAgentActivity` ops are now validated by app validation.

- Init functions can now make zome calls. [\#1186](https://github.com/holochain/holochain/pull/1186)

- Adds header hashing to `hash` host fn [1227](https://github.com/holochain/holochain/pull/1227)

- Adds blake2b hashing to `hash` host fn [1228](https://github.com/holochain/holochain/pull/1228)

## [kitsune\_p2p\_bootstrap-0.0.3](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.0.3)

## [holochain\_test\_wasm\_common-0.0.23](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.23)

## [holochain\_cascade-0.0.27](crates/holochain_cascade/CHANGELOG.md#0.0.27)

## [holochain\_cli-0.0.28](crates/holochain_cli/CHANGELOG.md#0.0.28)

## [holochain\_cli\_sandbox-0.0.24](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.24)

## [holochain\_websocket-0.0.27](crates/holochain_websocket/CHANGELOG.md#0.0.27)

## [holochain\_conductor\_api-0.0.27](crates/holochain_conductor_api/CHANGELOG.md#0.0.27)

## [holochain\_state-0.0.27](crates/holochain_state/CHANGELOG.md#0.0.27)

## [holochain\_wasm\_test\_utils-0.0.27](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.27)

## [holochain\_p2p-0.0.27](crates/holochain_p2p/CHANGELOG.md#0.0.27)

## [holochain\_cli\_bundle-0.0.23](crates/holochain_cli_bundle/CHANGELOG.md#0.0.23)

- The DNA manifest now requires an `origin_time` Timestamp field, which will be used in the forthcoming gossip optimization.
  - There is a new system validation rule that all Header timestamps (including the initial Dna header) must come after the DNA’s `origin_time` field.
  - `hc dna init` injects the current system time as *microseconds* for the `origin_time` field of the DNA manifest
  - Since this field is not actually hooked up to anything at the moment, if the field is not present in a DNA manifest, a default `origin_time` of `January 1, 2022 12:00:00 AM` will be used instead. Once the new gossip algorithm lands, this default will be removed, and this will become a breaking change for DNA manifests which have not yet added an `origin_time`.

## [holochain\_types-0.0.27](crates/holochain_types/CHANGELOG.md#0.0.27)

## [holochain\_keystore-0.0.27](crates/holochain_keystore/CHANGELOG.md#0.0.27)

## [holochain\_sqlite-0.0.27](crates/holochain_sqlite/CHANGELOG.md#0.0.27)

## [kitsune\_p2p-0.0.24](crates/kitsune_p2p/CHANGELOG.md#0.0.24)

## [kitsune\_p2p\_proxy-0.0.18](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.18)

## [kitsune\_p2p\_transport\_quic-0.0.18](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.18)

## [kitsune\_p2p\_types-0.0.18](crates/kitsune_p2p_types/CHANGELOG.md#0.0.18)

- Sharded DHT arcs is on by default. This means that once the network reaches a certain size, it will split into multiple shards.

## [hdk-0.0.123](crates/hdk/CHANGELOG.md#0.0.123)

## [hdk\_derive-0.0.25](crates/hdk_derive/CHANGELOG.md#0.0.25)

## [holochain\_zome\_types-0.0.25](crates/holochain_zome_types/CHANGELOG.md#0.0.25)

- Adds the `Op` type which is used in the validation callback. [\#1212](https://github.com/holochain/holochain/pull/1212)
- Adds the `SignedHashed<T>` type for any data that can be signed and hashed.
- BREAKING CHANGE: Many hashing algorithms can now be specified although only the `Entry` hash type does anything yet [\#1222](https://github.com/holochain/holochain/pull/1222)

## [kitsune\_p2p\_timestamp-0.0.6](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.0.6)

## [holo\_hash-0.0.20](crates/holo_hash/CHANGELOG.md#0.0.20)

# 20220211.091841

- Bump `holochain_wasmer_*` crates to v0.0.77 which relaxes the version requirements on `serde`. [\#1204](https://github.com/holochain/holochain/pull/1204)

## [holochain-0.0.126](crates/holochain/CHANGELOG.md#0.0.126)

## [kitsune\_p2p\_bootstrap-0.0.2](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.0.2)

## [holochain\_test\_wasm\_common-0.0.22](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.22)

## [holochain\_cascade-0.0.26](crates/holochain_cascade/CHANGELOG.md#0.0.26)

## [holochain\_cli-0.0.27](crates/holochain_cli/CHANGELOG.md#0.0.27)

## [holochain\_cli\_sandbox-0.0.23](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.23)

## [holochain\_websocket-0.0.26](crates/holochain_websocket/CHANGELOG.md#0.0.26)

## [holochain\_conductor\_api-0.0.26](crates/holochain_conductor_api/CHANGELOG.md#0.0.26)

## [holochain\_state-0.0.26](crates/holochain_state/CHANGELOG.md#0.0.26)

## [holochain\_wasm\_test\_utils-0.0.26](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.26)

## [holochain\_p2p-0.0.26](crates/holochain_p2p/CHANGELOG.md#0.0.26)

## [holochain\_cli\_bundle-0.0.22](crates/holochain_cli_bundle/CHANGELOG.md#0.0.22)

## [holochain\_types-0.0.26](crates/holochain_types/CHANGELOG.md#0.0.26)

## [holochain\_keystore-0.0.26](crates/holochain_keystore/CHANGELOG.md#0.0.26)

## [holochain\_sqlite-0.0.26](crates/holochain_sqlite/CHANGELOG.md#0.0.26)

## [kitsune\_p2p-0.0.23](crates/kitsune_p2p/CHANGELOG.md#0.0.23)

- Fixes D-01415 holochain panic on startup [\#1206](https://github.com/holochain/holochain/pull/1206)

## [kitsune\_p2p\_proxy-0.0.17](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.17)

## [kitsune\_p2p\_transport\_quic-0.0.17](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.17)

## [kitsune\_p2p\_types-0.0.17](crates/kitsune_p2p_types/CHANGELOG.md#0.0.17)

## [mr\_bundle-0.0.7](crates/mr_bundle/CHANGELOG.md#0.0.7)

## [holochain\_util-0.0.7](crates/holochain_util/CHANGELOG.md#0.0.7)

## [hdk-0.0.122](crates/hdk/CHANGELOG.md#0.0.122)

- hdk: `delete`, `delete_entry`, and `delete_cap_grant` can all now take a `DeleteInput` as an argument to be able specify `ChainTopOrdering`, congruent with `create` and `update`. This change is backward compatible: a plain `HeaderHash` can still be used as input to `delete`.

## [hdk\_derive-0.0.24](crates/hdk_derive/CHANGELOG.md#0.0.24)

## [holochain\_zome\_types-0.0.24](crates/holochain_zome_types/CHANGELOG.md#0.0.24)

## [holo\_hash-0.0.19](crates/holo_hash/CHANGELOG.md#0.0.19)

## [kitsune\_p2p\_dht\_arc-0.0.9](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.9)

# 20220202.112225

## [holochain-0.0.125](crates/holochain/CHANGELOG.md#0.0.125)

## [kitsune\_p2p\_bootstrap-0.0.1](crates/kitsune_p2p_bootstrap/CHANGELOG.md#0.0.1)

## [holochain\_test\_wasm\_common-0.0.21](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.21)

## [holochain\_cascade-0.0.25](crates/holochain_cascade/CHANGELOG.md#0.0.25)

## [holochain\_cli-0.0.26](crates/holochain_cli/CHANGELOG.md#0.0.26)

## [holochain\_cli\_sandbox-0.0.22](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.22)

## [holochain\_websocket-0.0.25](crates/holochain_websocket/CHANGELOG.md#0.0.25)

## [holochain\_conductor\_api-0.0.25](crates/holochain_conductor_api/CHANGELOG.md#0.0.25)

## [holochain\_state-0.0.25](crates/holochain_state/CHANGELOG.md#0.0.25)

## [holochain\_wasm\_test\_utils-0.0.25](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.25)

## [holochain\_p2p-0.0.25](crates/holochain_p2p/CHANGELOG.md#0.0.25)

## [holochain\_cli\_bundle-0.0.21](crates/holochain_cli_bundle/CHANGELOG.md#0.0.21)

## [holochain\_types-0.0.25](crates/holochain_types/CHANGELOG.md#0.0.25)

## [holochain\_keystore-0.0.25](crates/holochain_keystore/CHANGELOG.md#0.0.25)

## [holochain\_sqlite-0.0.25](crates/holochain_sqlite/CHANGELOG.md#0.0.25)

## [kitsune\_p2p-0.0.22](crates/kitsune_p2p/CHANGELOG.md#0.0.22)

## [kitsune\_p2p\_proxy-0.0.16](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.16)

## [kitsune\_p2p\_transport\_quic-0.0.16](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.16)

## [kitsune\_p2p\_types-0.0.16](crates/kitsune_p2p_types/CHANGELOG.md#0.0.16)

## [hdk-0.0.121](crates/hdk/CHANGELOG.md#0.0.121)

## [hdk\_derive-0.0.23](crates/hdk_derive/CHANGELOG.md#0.0.23)

## [holochain\_zome\_types-0.0.23](crates/holochain_zome_types/CHANGELOG.md#0.0.23)

## [holo\_hash-0.0.18](crates/holo_hash/CHANGELOG.md#0.0.18)

## [kitsune\_p2p\_dht\_arc-0.0.8](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.8)

- New arc resizing algorithm based on `PeerViewBeta`
- In both arc resizing algorithms, instead of aiming for the ideal target arc size, aim for an ideal range. This slack in the system allows all agents to converge on their target more stably, with less oscillation.

# 20220126.200716

- Bump holochain-wasmer to fix a compilation issue. [\#1194](https://github.com/holochain/holochain/pull/1194)

## [holochain-0.0.124](crates/holochain/CHANGELOG.md#0.0.124)

## [holochain\_test\_wasm\_common-0.0.20](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.20)

## [holochain\_cascade-0.0.24](crates/holochain_cascade/CHANGELOG.md#0.0.24)

## [holochain\_cli-0.0.25](crates/holochain_cli/CHANGELOG.md#0.0.25)

## [holochain\_cli\_sandbox-0.0.21](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.21)

## [holochain\_websocket-0.0.24](crates/holochain_websocket/CHANGELOG.md#0.0.24)

## [holochain\_conductor\_api-0.0.24](crates/holochain_conductor_api/CHANGELOG.md#0.0.24)

## [holochain\_state-0.0.24](crates/holochain_state/CHANGELOG.md#0.0.24)

## [holochain\_wasm\_test\_utils-0.0.24](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.24)

## [holochain\_p2p-0.0.24](crates/holochain_p2p/CHANGELOG.md#0.0.24)

## [holochain\_cli\_bundle-0.0.20](crates/holochain_cli_bundle/CHANGELOG.md#0.0.20)

## [holochain\_types-0.0.24](crates/holochain_types/CHANGELOG.md#0.0.24)

## [holochain\_keystore-0.0.24](crates/holochain_keystore/CHANGELOG.md#0.0.24)

## [holochain\_sqlite-0.0.24](crates/holochain_sqlite/CHANGELOG.md#0.0.24)

## [kitsune\_p2p-0.0.21](crates/kitsune_p2p/CHANGELOG.md#0.0.21)

## [hdk-0.0.120](crates/hdk/CHANGELOG.md#0.0.120)

- docs: Add introduction to front-page and move example section up [1172](https://github.com/holochain/holochain/pull/1172)

## [hdk\_derive-0.0.22](crates/hdk_derive/CHANGELOG.md#0.0.22)

## [holochain\_zome\_types-0.0.22](crates/holochain_zome_types/CHANGELOG.md#0.0.22)

## [holo\_hash-0.0.17](crates/holo_hash/CHANGELOG.md#0.0.17)

# 20220120.093525

## [holochain-0.0.123](crates/holochain/CHANGELOG.md#0.0.123)

- Fixes issue where holochain could get stuck in infinite loop when trying to send validation receipts. [\#1181](https://github.com/holochain/holochain/pull/1181).
- Additional networking metric collection and associated admin api `DumpNetworkMetrics { dna_hash: Option<DnaHash> }` for inspection of metrics [\#1160](https://github.com/holochain/holochain/pull/1160)
- **BREAKING CHANGE** - Schema change for metrics database. Holochain will persist historical metrics once per hour, if you do not clear the metrics database it will crash at that point. [\#1183](https://github.com/holochain/holochain/pull/1183)

## [holochain\_test\_wasm\_common-0.0.19](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.19)

## [holochain\_cascade-0.0.23](crates/holochain_cascade/CHANGELOG.md#0.0.23)

## [holochain\_cli-0.0.24](crates/holochain_cli/CHANGELOG.md#0.0.24)

## [holochain\_cli\_sandbox-0.0.20](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.20)

## [holochain\_websocket-0.0.23](crates/holochain_websocket/CHANGELOG.md#0.0.23)

## [holochain\_conductor\_api-0.0.23](crates/holochain_conductor_api/CHANGELOG.md#0.0.23)

## [holochain\_state-0.0.23](crates/holochain_state/CHANGELOG.md#0.0.23)

## [holochain\_wasm\_test\_utils-0.0.23](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.23)

## [holochain\_p2p-0.0.23](crates/holochain_p2p/CHANGELOG.md#0.0.23)

## [holochain\_cli\_bundle-0.0.19](crates/holochain_cli_bundle/CHANGELOG.md#0.0.19)

## [holochain\_types-0.0.23](crates/holochain_types/CHANGELOG.md#0.0.23)

## [holochain\_keystore-0.0.23](crates/holochain_keystore/CHANGELOG.md#0.0.23)

## [holochain\_sqlite-0.0.23](crates/holochain_sqlite/CHANGELOG.md#0.0.23)

## [kitsune\_p2p-0.0.20](crates/kitsune_p2p/CHANGELOG.md#0.0.20)

## [hdk-0.0.119](crates/hdk/CHANGELOG.md#0.0.119)

## [hdk\_derive-0.0.21](crates/hdk_derive/CHANGELOG.md#0.0.21)

## [holochain\_zome\_types-0.0.21](crates/holochain_zome_types/CHANGELOG.md#0.0.21)

## [holo\_hash-0.0.16](crates/holo_hash/CHANGELOG.md#0.0.16)

# 20220106.093622

## [holochain-0.0.122](crates/holochain/CHANGELOG.md#0.0.122)

- Adds better batching to validation workflows for much faster validation. [\#1167](https://github.com/holochain/holochain/pull/1167).

## [holochain\_test\_wasm\_common-0.0.18](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.18)

## [holochain\_cascade-0.0.22](crates/holochain_cascade/CHANGELOG.md#0.0.22)

## [holochain\_cli-0.0.23](crates/holochain_cli/CHANGELOG.md#0.0.23)

## [holochain\_cli\_sandbox-0.0.19](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.19)

## [holochain\_websocket-0.0.22](crates/holochain_websocket/CHANGELOG.md#0.0.22)

## [holochain\_conductor\_api-0.0.22](crates/holochain_conductor_api/CHANGELOG.md#0.0.22)

- Adds the ability to manually insert elements into a source chain using the `AdminRequest::AddElements` command. Please check the docs and PR for more details / warnings on proper usage. [\#1166](https://github.com/holochain/holochain/pull/1166)

## [holochain\_state-0.0.22](crates/holochain_state/CHANGELOG.md#0.0.22)

## [holochain\_wasm\_test\_utils-0.0.22](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.22)

## [holochain\_p2p-0.0.22](crates/holochain_p2p/CHANGELOG.md#0.0.22)

## [holochain\_cli\_bundle-0.0.18](crates/holochain_cli_bundle/CHANGELOG.md#0.0.18)

## [holochain\_types-0.0.22](crates/holochain_types/CHANGELOG.md#0.0.22)

## [holochain\_keystore-0.0.22](crates/holochain_keystore/CHANGELOG.md#0.0.22)

## [holochain\_sqlite-0.0.22](crates/holochain_sqlite/CHANGELOG.md#0.0.22)

## [kitsune\_p2p-0.0.19](crates/kitsune_p2p/CHANGELOG.md#0.0.19)

## [hdk-0.0.118](crates/hdk/CHANGELOG.md#0.0.118)

- hdk: `Path` now split into `Path` and `PathEntry` [1156](https://github.com/holochain/holochain/pull/1156)
- hdk: Minor changes and additions to `Path` methods [1156](https://github.com/holochain/holochain/pull/1156)

## [hdk\_derive-0.0.20](crates/hdk_derive/CHANGELOG.md#0.0.20)

## [holochain\_zome\_types-0.0.20](crates/holochain_zome_types/CHANGELOG.md#0.0.20)

- BREAKING CHANGE: Range filters on chain queries are now INCLUSIVE and support hash bounds [\#1142](https://github.com/holochain/holochain/pull/1142)
- BREAKING CHANGE: Chain queries now support restricting results to a list of entry hashes [\#1142](https://github.com/holochain/holochain/pull/1142)

## [holo\_hash-0.0.15](crates/holo_hash/CHANGELOG.md#0.0.15)

# 20211222.094252

## [holochain-0.0.121](crates/holochain/CHANGELOG.md#0.0.121)

- **BREAKING CHANGE** Removed `app_info` from HDK [1108](https://github.com/holochain/holochain/pull/1108)
- Permissions on host functions now return an error instead of panicking [1141](https://github.com/holochain/holochain/pull/1141)
- Add `--build-info` CLI flag for displaying various information in JSON format. [\#1163](https://github.com/holochain/holochain/pull/1163)

## [holochain\_test\_wasm\_common-0.0.17](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.17)

## [holochain\_cascade-0.0.21](crates/holochain_cascade/CHANGELOG.md#0.0.21)

- Gets won’t return private entries unless you are have committed a header for that entry. [\#1157](https://github.com/holochain/holochain/pull/1157)

## [holochain\_cli-0.0.22](crates/holochain_cli/CHANGELOG.md#0.0.22)

## [holochain\_websocket-0.0.21](crates/holochain_websocket/CHANGELOG.md#0.0.21)

## [holochain\_conductor\_api-0.0.21](crates/holochain_conductor_api/CHANGELOG.md#0.0.21)

## [holochain\_state-0.0.21](crates/holochain_state/CHANGELOG.md#0.0.21)

## [holochain\_wasm\_test\_utils-0.0.21](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.21)

## [holochain\_p2p-0.0.21](crates/holochain_p2p/CHANGELOG.md#0.0.21)

## [holochain\_types-0.0.21](crates/holochain_types/CHANGELOG.md#0.0.21)

## [holochain\_keystore-0.0.21](crates/holochain_keystore/CHANGELOG.md#0.0.21)

## [holochain\_sqlite-0.0.21](crates/holochain_sqlite/CHANGELOG.md#0.0.21)

## [hdk-0.0.117](crates/hdk/CHANGELOG.md#0.0.117)

## [hdk\_derive-0.0.19](crates/hdk_derive/CHANGELOG.md#0.0.19)

## [holochain\_zome\_types-0.0.19](crates/holochain_zome_types/CHANGELOG.md#0.0.19)

## [holo\_hash-0.0.14](crates/holo_hash/CHANGELOG.md#0.0.14)

# 20211215.130843

## [holochain-0.0.120](crates/holochain/CHANGELOG.md#0.0.120)

## [holochain\_cascade-0.0.20](crates/holochain_cascade/CHANGELOG.md#0.0.20)

## [holochain\_cli-0.0.21](crates/holochain_cli/CHANGELOG.md#0.0.21)

## [holochain\_cli\_sandbox-0.0.18](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.18)

## [holochain\_websocket-0.0.20](crates/holochain_websocket/CHANGELOG.md#0.0.20)

## [holochain\_conductor\_api-0.0.20](crates/holochain_conductor_api/CHANGELOG.md#0.0.20)

## [holochain\_state-0.0.20](crates/holochain_state/CHANGELOG.md#0.0.20)

## [holochain\_wasm\_test\_utils-0.0.20](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.20)

## [holochain\_p2p-0.0.20](crates/holochain_p2p/CHANGELOG.md#0.0.20)

## [holochain\_cli\_bundle-0.0.17](crates/holochain_cli_bundle/CHANGELOG.md#0.0.17)

## [holochain\_types-0.0.20](crates/holochain_types/CHANGELOG.md#0.0.20)

## [holochain\_keystore-0.0.20](crates/holochain_keystore/CHANGELOG.md#0.0.20)

## [holochain\_sqlite-0.0.20](crates/holochain_sqlite/CHANGELOG.md#0.0.20)

## [kitsune\_p2p-0.0.18](crates/kitsune_p2p/CHANGELOG.md#0.0.18)

# 20211208.091009

## [holochain-0.0.119](crates/holochain/CHANGELOG.md#0.0.119)

## [holochain\_test\_wasm\_common-0.0.16](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.16)

## [holochain\_cascade-0.0.19](crates/holochain_cascade/CHANGELOG.md#0.0.19)

- Fixes database queries that were running on the runtime thread instead of the background thread. Makes the connections wait for a permit before taking a database connection from the pool. [\#1145](https://github.com/holochain/holochain/pull/1145)

## [holochain\_cli-0.0.20](crates/holochain_cli/CHANGELOG.md#0.0.20)

## [holochain\_cli\_sandbox-0.0.17](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.17)

## [holochain\_websocket-0.0.19](crates/holochain_websocket/CHANGELOG.md#0.0.19)

## [holochain\_conductor\_api-0.0.19](crates/holochain_conductor_api/CHANGELOG.md#0.0.19)

## [holochain\_state-0.0.19](crates/holochain_state/CHANGELOG.md#0.0.19)

## [holochain\_wasm\_test\_utils-0.0.19](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.19)

## [holochain\_p2p-0.0.19](crates/holochain_p2p/CHANGELOG.md#0.0.19)

## [holochain\_cli\_bundle-0.0.16](crates/holochain_cli_bundle/CHANGELOG.md#0.0.16)

## [holochain\_types-0.0.19](crates/holochain_types/CHANGELOG.md#0.0.19)

## [holochain\_keystore-0.0.19](crates/holochain_keystore/CHANGELOG.md#0.0.19)

## [holochain\_sqlite-0.0.19](crates/holochain_sqlite/CHANGELOG.md#0.0.19)

- Adds `basis_hash` index to `DhtOp` table. This makes get queries faster. [\#1143](https://github.com/holochain/holochain/pull/1143)

## [kitsune\_p2p-0.0.17](crates/kitsune_p2p/CHANGELOG.md#0.0.17)

- Agent info is now published as well as gossiped. [\#1115](https://github.com/holochain/holochain/pull/1115)
- BREAKING: Network wire message has changed format so will not be compatible with older versions. [1143](https://github.com/holochain/holochain/pull/1143).
- Fixes to gossip that allows batching of large amounts of data. [1143](https://github.com/holochain/holochain/pull/1143).

## [kitsune\_p2p\_proxy-0.0.15](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.15)

## [kitsune\_p2p\_transport\_quic-0.0.15](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.15)

## [kitsune\_p2p\_types-0.0.15](crates/kitsune_p2p_types/CHANGELOG.md#0.0.15)

## [hdk-0.0.116](crates/hdk/CHANGELOG.md#0.0.116)

## [hdk\_derive-0.0.18](crates/hdk_derive/CHANGELOG.md#0.0.18)

## [holochain\_zome\_types-0.0.18](crates/holochain_zome_types/CHANGELOG.md#0.0.18)

## [holo\_hash-0.0.13](crates/holo_hash/CHANGELOG.md#0.0.13)

## [fixt-0.0.8](crates/fixt/CHANGELOG.md#0.0.8)

# 20211201.111024

## [holochain-0.0.118](crates/holochain/CHANGELOG.md#0.0.118)

- **BREAKING CHANGE** - Gossip now exchanges local peer info with `initiate` and `accept` request types. [\#1114](https://github.com/holochain/holochain/pull/1114).

## [holochain\_cascade-0.0.18](crates/holochain_cascade/CHANGELOG.md#0.0.18)

## [holochain\_cli-0.0.19](crates/holochain_cli/CHANGELOG.md#0.0.19)

## [holochain\_cli\_sandbox-0.0.16](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.16)

## [holochain\_websocket-0.0.18](crates/holochain_websocket/CHANGELOG.md#0.0.18)

## [holochain\_conductor\_api-0.0.18](crates/holochain_conductor_api/CHANGELOG.md#0.0.18)

## [holochain\_state-0.0.18](crates/holochain_state/CHANGELOG.md#0.0.18)

## [holochain\_wasm\_test\_utils-0.0.18](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.18)

## [holochain\_p2p-0.0.18](crates/holochain_p2p/CHANGELOG.md#0.0.18)

## [holochain\_cli\_bundle-0.0.15](crates/holochain_cli_bundle/CHANGELOG.md#0.0.15)

## [holochain\_types-0.0.18](crates/holochain_types/CHANGELOG.md#0.0.18)

## [holochain\_keystore-0.0.18](crates/holochain_keystore/CHANGELOG.md#0.0.18)

## [holochain\_sqlite-0.0.18](crates/holochain_sqlite/CHANGELOG.md#0.0.18)

## [kitsune\_p2p-0.0.16](crates/kitsune_p2p/CHANGELOG.md#0.0.16)

# 20211124.093220

## [holochain-0.0.117](crates/holochain/CHANGELOG.md#0.0.117)

## [holochain\_cascade-0.0.17](crates/holochain_cascade/CHANGELOG.md#0.0.17)

## [holochain\_cli-0.0.18](crates/holochain_cli/CHANGELOG.md#0.0.18)

## [holochain\_cli\_sandbox-0.0.15](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.15)

## [holochain\_websocket-0.0.17](crates/holochain_websocket/CHANGELOG.md#0.0.17)

## [holochain\_conductor\_api-0.0.17](crates/holochain_conductor_api/CHANGELOG.md#0.0.17)

- **BREAKING CHANGES**: db\_sync\_level changes to db\_sync\_strategy. Options are now `Fast` and `Resilient`. Default is `Fast` and should be the standard choice for most use cases. [\#1130](https://github.com/holochain/holochain/pull/1130)

## [holochain\_state-0.0.17](crates/holochain_state/CHANGELOG.md#0.0.17)

- Some databases can handle corruption by wiping the db file and starting again. [\#1039](https://github.com/holochain/holochain/pull/1039).

## [holochain\_wasm\_test\_utils-0.0.17](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.17)

## [holochain\_p2p-0.0.17](crates/holochain_p2p/CHANGELOG.md#0.0.17)

- BREAKING: Wire message `CallRemote` Takes `from_agent`. [\#1091](https://github.com/holochain/holochain/pull/1091)

## [holochain\_cli\_bundle-0.0.14](crates/holochain_cli_bundle/CHANGELOG.md#0.0.14)

## [holochain\_types-0.0.17](crates/holochain_types/CHANGELOG.md#0.0.17)

## [holochain\_keystore-0.0.17](crates/holochain_keystore/CHANGELOG.md#0.0.17)

## [holochain\_sqlite-0.0.17](crates/holochain_sqlite/CHANGELOG.md#0.0.17)

- **BREAKING CHANGES**: All DHT data for the same DNA space is now shared in the same database. All authored data for the same DNA space is also now shared in another database. This requires no changes however data must be manually migrated from the old databases to the new databases. [\#1130](https://github.com/holochain/holochain/pull/1130)

## [kitsune\_p2p-0.0.15](crates/kitsune_p2p/CHANGELOG.md#0.0.15)

- BREAKING: Wire message `Call` no longer takes `from_agent`. [\#1091](https://github.com/holochain/holochain/pull/1091)

## [kitsune\_p2p\_proxy-0.0.14](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.14)

## [kitsune\_p2p\_transport\_quic-0.0.14](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.14)

## [kitsune\_p2p\_types-0.0.14](crates/kitsune_p2p_types/CHANGELOG.md#0.0.14)

## [mr\_bundle-0.0.6](crates/mr_bundle/CHANGELOG.md#0.0.6)

## [holochain\_util-0.0.6](crates/holochain_util/CHANGELOG.md#0.0.6)

# 20211117.094411

## [holochain-0.0.116](crates/holochain/CHANGELOG.md#0.0.116)

## [holochain\_cascade-0.0.16](crates/holochain_cascade/CHANGELOG.md#0.0.16)

## [holochain\_cli-0.0.17](crates/holochain_cli/CHANGELOG.md#0.0.17)

## [holochain\_websocket-0.0.16](crates/holochain_websocket/CHANGELOG.md#0.0.16)

## [holochain\_conductor\_api-0.0.16](crates/holochain_conductor_api/CHANGELOG.md#0.0.16)

## [holochain\_state-0.0.16](crates/holochain_state/CHANGELOG.md#0.0.16)

## [holochain\_wasm\_test\_utils-0.0.16](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.16)

## [holochain\_p2p-0.0.16](crates/holochain_p2p/CHANGELOG.md#0.0.16)

## [holochain\_types-0.0.16](crates/holochain_types/CHANGELOG.md#0.0.16)

## [holochain\_keystore-0.0.16](crates/holochain_keystore/CHANGELOG.md#0.0.16)

## [holochain\_sqlite-0.0.16](crates/holochain_sqlite/CHANGELOG.md#0.0.16)

## [kitsune\_p2p-0.0.14](crates/kitsune_p2p/CHANGELOG.md#0.0.14)

## [kitsune\_p2p\_proxy-0.0.13](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.13)

## [kitsune\_p2p\_transport\_quic-0.0.13](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.13)

## [kitsune\_p2p\_types-0.0.13](crates/kitsune_p2p_types/CHANGELOG.md#0.0.13)

## [mr\_bundle-0.0.5](crates/mr_bundle/CHANGELOG.md#0.0.5)

## [holochain\_util-0.0.5](crates/holochain_util/CHANGELOG.md#0.0.5)

# 20211110.083530

## [holochain-0.0.115](crates/holochain/CHANGELOG.md#0.0.115)

- Fix [issue](https://github.com/holochain/holochain/issues/1100) where private dht ops were being leaked through the incoming ops sender. [1104](https://github.com/holochain/holochain/pull/1104).
- Kitsune now attempts to rebind the network interface in the event of endpoint shutdown. Note, it’s still recommended to bind to `0.0.0.0` as the OS provides additional resiliency for interfaces coming and going. [\#1083](https://github.com/holochain/holochain/pull/1083)
- **BREAKING CHANGE** current chain head including recent writes available in agent info [\#1079](https://github.com/holochain/holochain/pull/1079)
- **BREAKING (If using new lair)** If you are using the new (non-legacy) `lair_server` keystore, you will need to rebuild your keystore, we now pre-hash the passphrase used to access it to mitigate some information leakage. [\#1094](https://github.com/holochain/holochain/pull/1094)
- Better lair signature fallback child process management. The child process will now be properly restarted if it exits. (Note this can take a few millis on Windows, and may result in some signature errors.) [\#1094](https://github.com/holochain/holochain/pull/1094)

## [holochain\_test\_wasm\_common-0.0.15](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.15)

## [holochain\_cascade-0.0.15](crates/holochain_cascade/CHANGELOG.md#0.0.15)

## [holochain\_cli-0.0.16](crates/holochain_cli/CHANGELOG.md#0.0.16)

## [holochain\_cli\_sandbox-0.0.14](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.14)

## [holochain\_websocket-0.0.15](crates/holochain_websocket/CHANGELOG.md#0.0.15)

## [holochain\_conductor\_api-0.0.15](crates/holochain_conductor_api/CHANGELOG.md#0.0.15)

## [holochain\_state-0.0.15](crates/holochain_state/CHANGELOG.md#0.0.15)

## [holochain\_wasm\_test\_utils-0.0.15](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.15)

## [holochain\_p2p-0.0.15](crates/holochain_p2p/CHANGELOG.md#0.0.15)

## [holochain\_cli\_bundle-0.0.13](crates/holochain_cli_bundle/CHANGELOG.md#0.0.13)

## [holochain\_types-0.0.15](crates/holochain_types/CHANGELOG.md#0.0.15)

- FIX: [Bug](https://github.com/holochain/holochain/issues/1101) that was allowing `HeaderWithoutEntry` to shutdown apps. [\#1105](https://github.com/holochain/holochain/pull/1105)

## [holochain\_keystore-0.0.15](crates/holochain_keystore/CHANGELOG.md#0.0.15)

## [holochain\_sqlite-0.0.15](crates/holochain_sqlite/CHANGELOG.md#0.0.15)

- Fixes: Bug where database connections would timeout and return `DatabaseError(DbConnectionPoolError(Error(None)))`. [\#1097](https://github.com/holochain/holochain/pull/1097).

## [kitsune\_p2p-0.0.13](crates/kitsune_p2p/CHANGELOG.md#0.0.13)

## [kitsune\_p2p\_proxy-0.0.12](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.12)

## [kitsune\_p2p\_transport\_quic-0.0.12](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.12)

## [kitsune\_p2p\_types-0.0.12](crates/kitsune_p2p_types/CHANGELOG.md#0.0.12)

## [hdk-0.0.115](crates/hdk/CHANGELOG.md#0.0.115)

## [hdk\_derive-0.0.17](crates/hdk_derive/CHANGELOG.md#0.0.17)

## [holochain\_zome\_types-0.0.17](crates/holochain_zome_types/CHANGELOG.md#0.0.17)

- BREAKING CHANGE: Add all function names in a wasm to the zome info [\#1081](https://github.com/holochain/holochain/pull/1081)
- BREAKING CHANGE: Added a placeholder for zome properties on zome info [\#1080](https://github.com/holochain/holochain/pull/1080)

# 20211103.094627

## [holochain-0.0.114](crates/holochain/CHANGELOG.md#0.0.114)

- `remote_signal` has always been a fire-and-forget operation. Now it also uses the more efficient fire-and-forget “notify” low-level networking plumbing. [\#1075](https://github.com/holochain/holochain/pull/1075)

- **BREAKING CHANGE** `entry_defs` added to `zome_info` and referenced by macros [PR1055](https://github.com/holochain/holochain/pull/1055)

- **BREAKING CHANGE**: The notion of “cell nicknames” (“nicks”) and “app slots” has been unified into the notion of “app roles”. This introduces several breaking changes. In general, you will need to rebuild any app bundles you are using, and potentially update some usages of the admin interface. In particular:
  
  - The `slots` field in App manifests is now called `roles`
  - The `InstallApp` admin method now takes a `role_id` field instead of a `nick` field
  - In the return value for any admin method which lists installed apps, e.g. `ListEnabledApps`, any reference to `"slots"` is now named `"roles"`
  - See [\#1045](https://github.com/holochain/holochain/pull/1045)

- Adds test utils for creating simulated networks. [\#1037](https://github.com/holochain/holochain/pull/1037).

- Conductor can take a mocked network for testing simulated networks. [\#1036](https://github.com/holochain/holochain/pull/1036)

- Added `DumpFullState` to the admin interface, as a more complete form of `DumpState` which returns full `Vec<DhtOp>` instead of just their count, enabling more introspection of the state of the cell [\#1065](https://github.com/holochain/holochain/pull/1065).

- **BREAKING CHANGE** Added function name to call info in HDK. [\#1078](https://github.com/holochain/holochain/pull/1078).

## [holochain\_test\_wasm\_common-0.0.14](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.14)

## [holochain\_cascade-0.0.14](crates/holochain_cascade/CHANGELOG.md#0.0.14)

## [holochain\_cli-0.0.15](crates/holochain_cli/CHANGELOG.md#0.0.15)

## [holochain\_cli\_sandbox-0.0.13](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.13)

## [holochain\_websocket-0.0.14](crates/holochain_websocket/CHANGELOG.md#0.0.14)

## [holochain\_conductor\_api-0.0.14](crates/holochain_conductor_api/CHANGELOG.md#0.0.14)

## [holochain\_state-0.0.14](crates/holochain_state/CHANGELOG.md#0.0.14)

- BREAKING CHANGE. Source chain `query` will now return results in header sequence order ascending.

## [holochain\_wasm\_test\_utils-0.0.14](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.14)

## [holochain\_p2p-0.0.14](crates/holochain_p2p/CHANGELOG.md#0.0.14)

## [holochain\_cli\_bundle-0.0.12](crates/holochain_cli_bundle/CHANGELOG.md#0.0.12)

## [holochain\_types-0.0.14](crates/holochain_types/CHANGELOG.md#0.0.14)

## [holochain\_keystore-0.0.14](crates/holochain_keystore/CHANGELOG.md#0.0.14)

## [holochain\_sqlite-0.0.14](crates/holochain_sqlite/CHANGELOG.md#0.0.14)

## [kitsune\_p2p-0.0.12](crates/kitsune_p2p/CHANGELOG.md#0.0.12)

- BREAKING: Return `ShardedGossipWire::Busy` if we are overloaded with incoming gossip. [\#1076](https://github.com/holochain/holochain/pull/1076)
  - This breaks the current network protocol and will not be compatible with other older versions of holochain (no manual action required).

## [kitsune\_p2p\_proxy-0.0.11](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.11)

## [kitsune\_p2p\_transport\_quic-0.0.11](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.11)

## [kitsune\_p2p\_types-0.0.11](crates/kitsune_p2p_types/CHANGELOG.md#0.0.11)

## [hdk-0.0.114](crates/hdk/CHANGELOG.md#0.0.114)

## [hdk\_derive-0.0.16](crates/hdk_derive/CHANGELOG.md#0.0.16)

## [holochain\_zome\_types-0.0.16](crates/holochain_zome_types/CHANGELOG.md#0.0.16)

## [holo\_hash-0.0.12](crates/holo_hash/CHANGELOG.md#0.0.12)

## [kitsune\_p2p\_dht\_arc-0.0.7](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.7)

# 20211027.100746

## [holochain-0.0.113](crates/holochain/CHANGELOG.md#0.0.113)

- Post commit is now infallible and expects no return value [PR1049](https://github.com/holochain/holochain/pull/1049)
- Always depend on `itertools` to make `cargo build --no-default-features` work [\#1060](https://github.com/holochain/holochain/pull/1060)

## [holochain\_test\_wasm\_common-0.0.13](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.13)

## [holochain\_cascade-0.0.13](crates/holochain_cascade/CHANGELOG.md#0.0.13)

## [holochain\_cli-0.0.14](crates/holochain_cli/CHANGELOG.md#0.0.14)

## [holochain\_cli\_sandbox-0.0.12](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.12)

## [holochain\_websocket-0.0.13](crates/holochain_websocket/CHANGELOG.md#0.0.13)

## [holochain\_conductor\_api-0.0.13](crates/holochain_conductor_api/CHANGELOG.md#0.0.13)

## [holochain\_state-0.0.13](crates/holochain_state/CHANGELOG.md#0.0.13)

## [holochain\_wasm\_test\_utils-0.0.13](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.13)

## [holochain\_p2p-0.0.13](crates/holochain_p2p/CHANGELOG.md#0.0.13)

## [holochain\_cli\_bundle-0.0.11](crates/holochain_cli_bundle/CHANGELOG.md#0.0.11)

## [holochain\_types-0.0.13](crates/holochain_types/CHANGELOG.md#0.0.13)

## [holochain\_keystore-0.0.13](crates/holochain_keystore/CHANGELOG.md#0.0.13)

## [holochain\_sqlite-0.0.13](crates/holochain_sqlite/CHANGELOG.md#0.0.13)

## [hdk-0.0.113](crates/hdk/CHANGELOG.md#0.0.113)

## [hdk\_derive-0.0.15](crates/hdk_derive/CHANGELOG.md#0.0.15)

- `#[hdk_extern(infallible)]` now supports leaving off the return type of a fn [PR1049](https://github.com/holochain/holochain/pull/1049)

## [holochain\_zome\_types-0.0.15](crates/holochain_zome_types/CHANGELOG.md#0.0.15)

- `HeaderHashes` no longer exists [PR1049](https://github.com/holochain/holochain/pull/1049)
- `HeaderHashedVec` no longer exists [PR1049](https://github.com/holochain/holochain/pull/1049)

## [holo\_hash-0.0.11](crates/holo_hash/CHANGELOG.md#0.0.11)

# 20211021.140006

## [holochain-0.0.112](crates/holochain/CHANGELOG.md#0.0.112)

- Always depend on `itertools` to make `cargo build --no-default-features` work [\#1060](https://github.com/holochain/holochain/pull/1060)

## [holochain\_test\_wasm\_common-0.0.12](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.12)

## [holochain\_cascade-0.0.12](crates/holochain_cascade/CHANGELOG.md#0.0.12)

## [holochain\_cli-0.0.13](crates/holochain_cli/CHANGELOG.md#0.0.13)

## [holochain\_cli\_sandbox-0.0.11](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.11)

## [holochain\_websocket-0.0.12](crates/holochain_websocket/CHANGELOG.md#0.0.12)

## [holochain\_conductor\_api-0.0.12](crates/holochain_conductor_api/CHANGELOG.md#0.0.12)

## [holochain\_state-0.0.12](crates/holochain_state/CHANGELOG.md#0.0.12)

## [holochain\_wasm\_test\_utils-0.0.12](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.12)

## [holochain\_p2p-0.0.12](crates/holochain_p2p/CHANGELOG.md#0.0.12)

## [holochain\_cli\_bundle-0.0.10](crates/holochain_cli_bundle/CHANGELOG.md#0.0.10)

## [holochain\_types-0.0.12](crates/holochain_types/CHANGELOG.md#0.0.12)

## [holochain\_keystore-0.0.12](crates/holochain_keystore/CHANGELOG.md#0.0.12)

## [holochain\_sqlite-0.0.12](crates/holochain_sqlite/CHANGELOG.md#0.0.12)

## [hdk-0.0.112](crates/hdk/CHANGELOG.md#0.0.112)

## [hdk\_derive-0.0.14](crates/hdk_derive/CHANGELOG.md#0.0.14)

## [holochain\_zome\_types-0.0.14](crates/holochain_zome_types/CHANGELOG.md#0.0.14)

# 20211020.171211

## [holochain-0.0.111](crates/holochain/CHANGELOG.md#0.0.111)

- `call_info` is now implemented [1047](https://github.com/holochain/holochain/pull/1047)

- `dna_info` now returns `DnaInfo` correctly [\#1044](https://github.com/holochain/holochain/pull/1044)
  
  - `ZomeInfo` no longer includes what is now on `DnaInfo`
  - `ZomeInfo` renames `zome_name` and `zome_id` to `name` and `id`
  - `DnaInfo` includes `name`, `hash`, `properties`

- `post_commit` hook is implemented now [PR 1000](https://github.com/holochain/holochain/pull/1000)

- Bump legacy lair version to 0.0.8 fixing a crash when error message was too long [\#1046](https://github.com/holochain/holochain/pull/1046)

- Options to use new lair keystore [\#1040](https://github.com/holochain/holochain/pull/1040)

<!-- end list -->

``` yaml
keystore:
  type: danger_test_keystore
```

or

``` yaml
keystore:
  type: lair_server
  connection_url: "unix:///my/path/socket?k=Foo"
```

## [holochain\_test\_wasm\_common-0.0.11](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.11)

## [holochain\_cascade-0.0.11](crates/holochain_cascade/CHANGELOG.md#0.0.11)

## [holochain\_cli-0.0.12](crates/holochain_cli/CHANGELOG.md#0.0.12)

## [holochain\_cli\_sandbox-0.0.10](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.10)

## [holochain\_websocket-0.0.11](crates/holochain_websocket/CHANGELOG.md#0.0.11)

## [holochain\_conductor\_api-0.0.11](crates/holochain_conductor_api/CHANGELOG.md#0.0.11)

## [holochain\_state-0.0.11](crates/holochain_state/CHANGELOG.md#0.0.11)

## [holochain\_wasm\_test\_utils-0.0.11](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.11)

## [holochain\_p2p-0.0.11](crates/holochain_p2p/CHANGELOG.md#0.0.11)

## [holochain\_cli\_bundle-0.0.9](crates/holochain_cli_bundle/CHANGELOG.md#0.0.9)

## [holochain\_types-0.0.11](crates/holochain_types/CHANGELOG.md#0.0.11)

## [holochain\_keystore-0.0.11](crates/holochain_keystore/CHANGELOG.md#0.0.11)

## [holochain\_sqlite-0.0.11](crates/holochain_sqlite/CHANGELOG.md#0.0.11)

## [kitsune\_p2p-0.0.11](crates/kitsune_p2p/CHANGELOG.md#0.0.11)

## [kitsune\_p2p\_proxy-0.0.10](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.10)

## [kitsune\_p2p\_transport\_quic-0.0.10](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.10)

## [kitsune\_p2p\_types-0.0.10](crates/kitsune_p2p_types/CHANGELOG.md#0.0.10)

## [hdk-0.0.111](crates/hdk/CHANGELOG.md#0.0.111)

## [hdk\_derive-0.0.13](crates/hdk_derive/CHANGELOG.md#0.0.13)

## [holochain\_zome\_types-0.0.13](crates/holochain_zome_types/CHANGELOG.md#0.0.13)

- `CallInfo` now has `as_at` on it [PR 1047](https://github.com/holochain/holochain/pull/1047)
- Removed `Links` in favour of `Vec<Link>` [PR 1012](https://github.com/holochain/holochain/pull/1012)

## [holo\_hash-0.0.10](crates/holo_hash/CHANGELOG.md#0.0.10)

# 20211013.091723

## [holochain-0.0.110](crates/holochain/CHANGELOG.md#0.0.110)

- Publish now runs on a loop if there are ops still needing receipts. [\#1024](https://github.com/holochain/holochain/pull/1024)
- Batch peer store write so we use less transactions. [\#1007](https://github.com/holochain/holochain/pull/1007/).
- Preparation for new lair api [\#1017](https://github.com/holochain/holochain/pull/1017)
  - there should be no functional changes with this update.
  - adds new lair as an additional dependency and begins preparation for a config-time switch allowing use of new api lair keystore.
- Add method `SweetDnaFile::from_bundle_with_overrides` [\#1030](https://github.com/holochain/holochain/pull/1030)
- Some `SweetConductor::setup_app_*` methods now take anything iterable, instead of array slices, for specifying lists of agents and DNAs [\#1030](https://github.com/holochain/holochain/pull/1030)
- BREAKING conductor config changes [\#1031](https://github.com/holochain/holochain/pull/1031)

Where previously, you might have had:

``` yaml
use_dangerous_test_keystore: false
keystore_path: /my/path
passphrase_service:
  type: danger_insecure_from_config
  passphrase: "test-passphrase"
```

now you will use:

``` yaml
keystore:
  type: lair_server_legacy_deprecated
  keystore_path: /my/path
  danger_passphrase_insecure_from_config: "test-passphrase"
```

or:

``` yaml
keystore:
  type: danger_test_keystore_legacy_deprecated
```

## [holochain\_test\_wasm\_common-0.0.10](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.10)

## [holochain\_cascade-0.0.10](crates/holochain_cascade/CHANGELOG.md#0.0.10)

- Fix authority side get\_links query [\#1027](https://github.com/holochain/holochain/pull/1027).

## [holochain\_cli-0.0.11](crates/holochain_cli/CHANGELOG.md#0.0.11)

## [holochain\_cli\_sandbox-0.0.9](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.9)

## [holochain\_websocket-0.0.10](crates/holochain_websocket/CHANGELOG.md#0.0.10)

## [holochain\_conductor\_api-0.0.10](crates/holochain_conductor_api/CHANGELOG.md#0.0.10)

## [holochain\_state-0.0.10](crates/holochain_state/CHANGELOG.md#0.0.10)

## [holochain\_wasm\_test\_utils-0.0.10](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.10)

## [holochain\_p2p-0.0.10](crates/holochain_p2p/CHANGELOG.md#0.0.10)

## [holochain\_cli\_bundle-0.0.8](crates/holochain_cli_bundle/CHANGELOG.md#0.0.8)

## [holochain\_types-0.0.10](crates/holochain_types/CHANGELOG.md#0.0.10)

## [holochain\_keystore-0.0.10](crates/holochain_keystore/CHANGELOG.md#0.0.10)

## [holochain\_sqlite-0.0.10](crates/holochain_sqlite/CHANGELOG.md#0.0.10)

## [kitsune\_p2p-0.0.10](crates/kitsune_p2p/CHANGELOG.md#0.0.10)

- Check local agents for basis when doing a RPCMulti call. [\#1009](https://github.com/holochain/holochain/pull/1009).

## [kitsune\_p2p\_proxy-0.0.9](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.9)

## [kitsune\_p2p\_transport\_quic-0.0.9](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.9)

## [kitsune\_p2p\_types-0.0.9](crates/kitsune_p2p_types/CHANGELOG.md#0.0.9)

## [hdk-0.0.110](crates/hdk/CHANGELOG.md#0.0.110)

## [hdk\_derive-0.0.12](crates/hdk_derive/CHANGELOG.md#0.0.12)

## [holochain\_zome\_types-0.0.12](crates/holochain_zome_types/CHANGELOG.md#0.0.12)

## [holo\_hash-0.0.9](crates/holo_hash/CHANGELOG.md#0.0.9)

## [kitsune\_p2p\_dht\_arc-0.0.6](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.6)

## [fixt-0.0.7](crates/fixt/CHANGELOG.md#0.0.7)

# 20211006.105406

## [holochain-0.0.109](crates/holochain/CHANGELOG.md#0.0.109)

- Make validation run concurrently up to 50 DhtOps. This allows us to make progress on other ops when waiting for the network. [\#1005](https://github.com/holochain/holochain/pull/1005)
- FIX: Prevent the conductor from trying to join cells to the network that are already in the process of joining. [\#1006](https://github.com/holochain/holochain/pull/1006)

## [holochain\_test\_wasm\_common-0.0.9](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.9)

## [holochain\_cascade-0.0.9](crates/holochain_cascade/CHANGELOG.md#0.0.9)

## [holochain\_cli-0.0.10](crates/holochain_cli/CHANGELOG.md#0.0.10)

## [holochain\_cli\_sandbox-0.0.8](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.8)

## [holochain\_websocket-0.0.9](crates/holochain_websocket/CHANGELOG.md#0.0.9)

## [holochain\_conductor\_api-0.0.9](crates/holochain_conductor_api/CHANGELOG.md#0.0.9)

## [holochain\_state-0.0.9](crates/holochain_state/CHANGELOG.md#0.0.9)

- Fixed a bug when creating an entry with `ChainTopOrdering::Relaxed`, in which the header was created and stored in the Source Chain, but the actual entry was not.
- Geneis ops will no longer run validation for the authored node and only genesis self check will run. [\#995](https://github.com/holochain/holochain/pull/995)

## [holochain\_wasm\_test\_utils-0.0.9](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.9)

## [holochain\_p2p-0.0.9](crates/holochain_p2p/CHANGELOG.md#0.0.9)

## [holochain\_cli\_bundle-0.0.7](crates/holochain_cli_bundle/CHANGELOG.md#0.0.7)

## [holochain\_types-0.0.9](crates/holochain_types/CHANGELOG.md#0.0.9)

## [holochain\_keystore-0.0.9](crates/holochain_keystore/CHANGELOG.md#0.0.9)

- Update to lair 0.0.7 which updates to rusqlite 0.26.0 [\#1023](https://github.com/holochain/holochain/pull/1023)
  - provides `bundled-sqlcipher-vendored-openssl` to ease build process on non-windows systems (windows is still using `bundled` which doesn’t provide at-rest encryption).

## [holochain\_sqlite-0.0.9](crates/holochain_sqlite/CHANGELOG.md#0.0.9)

- Update to rusqlite 0.26.0 [\#1023](https://github.com/holochain/holochain/pull/1023)
  - provides `bundled-sqlcipher-vendored-openssl` to ease build process on non-windows systems (windows is still using `bundled` which doesn’t provide at-rest encryption).

## [kitsune\_p2p-0.0.9](crates/kitsune_p2p/CHANGELOG.md#0.0.9)

- Fix rpc\_multi bug that caused all request to wait 3 seconds. [\#1009](https://github.com/holochain/holochain/pull/1009/)
- Fix to gossip’s round initiate. We were not timing out a round if there was no response to an initiate message. [\#1014](https://github.com/holochain/holochain/pull/1014).
- Make gossip only initiate with agents that have info that is not expired. [\#1014](https://github.com/holochain/holochain/pull/1014).

## [kitsune\_p2p\_proxy-0.0.8](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.8)

## [kitsune\_p2p\_transport\_quic-0.0.8](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.8)

## [kitsune\_p2p\_types-0.0.8](crates/kitsune_p2p_types/CHANGELOG.md#0.0.8)

## [kitsune\_p2p\_dht\_arc-0.0.5](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.5)

## [hdk-0.0.109](crates/hdk/CHANGELOG.md#0.0.109)

## [hdk\_derive-0.0.11](crates/hdk_derive/CHANGELOG.md#0.0.11)

## [holochain\_zome\_types-0.0.11](crates/holochain_zome_types/CHANGELOG.md#0.0.11)

## [kitsune\_p2p\_timestamp-0.0.5](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.0.5)

## [holo\_hash-0.0.8](crates/holo_hash/CHANGELOG.md#0.0.8)

# 20210929.090317

## [holochain-0.0.108](crates/holochain/CHANGELOG.md#0.0.108)

- Refactor conductor to use parking lot rw lock instead of tokio rw lock. (Faster and prevents deadlocks.). [\#979](https://github.com/holochain/holochain/pull/979).

### Changed

- The scheduler should work now

## [holochain\_test\_wasm\_common-0.0.8](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.8)

## [holochain\_cascade-0.0.8](crates/holochain_cascade/CHANGELOG.md#0.0.8)

## [holochain\_cli-0.0.9](crates/holochain_cli/CHANGELOG.md#0.0.9)

## [holochain\_websocket-0.0.8](crates/holochain_websocket/CHANGELOG.md#0.0.8)

## [holochain\_conductor\_api-0.0.8](crates/holochain_conductor_api/CHANGELOG.md#0.0.8)

## [holochain\_state-0.0.8](crates/holochain_state/CHANGELOG.md#0.0.8)

## [holochain\_wasm\_test\_utils-0.0.8](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.8)

## [holochain\_p2p-0.0.8](crates/holochain_p2p/CHANGELOG.md#0.0.8)

## [holochain\_types-0.0.8](crates/holochain_types/CHANGELOG.md#0.0.8)

## [holochain\_keystore-0.0.8](crates/holochain_keystore/CHANGELOG.md#0.0.8)

## [holochain\_sqlite-0.0.8](crates/holochain_sqlite/CHANGELOG.md#0.0.8)

## [kitsune\_p2p-0.0.8](crates/kitsune_p2p/CHANGELOG.md#0.0.8)

### Changed

- `query_gossip_agents`, `query_agent_info_signed`, and `query_agent_info_signed_near_basis` are now unified into a single `query_agents` call in `KitsuneP2pEvent`

## [kitsune\_p2p\_proxy-0.0.7](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.7)

## [kitsune\_p2p\_transport\_quic-0.0.7](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.7)

## [kitsune\_p2p\_types-0.0.7](crates/kitsune_p2p_types/CHANGELOG.md#0.0.7)

- Adds a prototype protocol for checking consistency in a sharded network.

## [kitsune\_p2p\_dht\_arc-0.0.4](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.4)

## [hdk-0.0.108](crates/hdk/CHANGELOG.md#0.0.108)

## [hdk\_derive-0.0.10](crates/hdk_derive/CHANGELOG.md#0.0.10)

### Added

- Added support for `#[hdk_extern(infallible)]`

## [holochain\_zome\_types-0.0.10](crates/holochain_zome_types/CHANGELOG.md#0.0.10)

## [kitsune\_p2p\_timestamp-0.0.4](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.0.4)

# 20210922.083906

- Adds experimental feature for one storage agent per space to kitsune tuning params. `gossip_single_storage_arc_per_space`.
- Adds the ability to lower the synchronous level for the sqlite backend to the conductor config. `db_sync_level`. See [sqlite documentation](https://www.sqlite.org/pragma.html#pragma_synchronous). This allows running on slower HDD but can result in corrupted databases and is not recommended for production or SSDs.
- Fixes bug where WAL mode was set on every opening connection.

## [holochain-0.0.107](crates/holochain/CHANGELOG.md#0.0.107)

## [holochain\_test\_wasm\_common-0.0.7](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.7)

## [holochain\_cascade-0.0.7](crates/holochain_cascade/CHANGELOG.md#0.0.7)

## [holochain\_cli-0.0.8](crates/holochain_cli/CHANGELOG.md#0.0.8)

## [holochain\_cli\_sandbox-0.0.7](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.7)

## [holochain\_websocket-0.0.7](crates/holochain_websocket/CHANGELOG.md#0.0.7)

## [holochain\_conductor\_api-0.0.7](crates/holochain_conductor_api/CHANGELOG.md#0.0.7)

## [holochain\_state-0.0.7](crates/holochain_state/CHANGELOG.md#0.0.7)

## [holochain\_wasm\_test\_utils-0.0.7](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.7)

## [holochain\_p2p-0.0.7](crates/holochain_p2p/CHANGELOG.md#0.0.7)

## [holochain\_cli\_bundle-0.0.6](crates/holochain_cli_bundle/CHANGELOG.md#0.0.6)

## [holochain\_types-0.0.7](crates/holochain_types/CHANGELOG.md#0.0.7)

- Added helper functions to `WebAppBundle` and `AppManifest` to be able to handle these types better in consuming applications.

## [holochain\_keystore-0.0.7](crates/holochain_keystore/CHANGELOG.md#0.0.7)

## [holochain\_sqlite-0.0.7](crates/holochain_sqlite/CHANGELOG.md#0.0.7)

## [kitsune\_p2p-0.0.7](crates/kitsune_p2p/CHANGELOG.md#0.0.7)

## [kitsune\_p2p\_proxy-0.0.6](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.6)

## [kitsune\_p2p\_transport\_quic-0.0.6](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.6)

## [kitsune\_p2p\_types-0.0.6](crates/kitsune_p2p_types/CHANGELOG.md#0.0.6)

## [kitsune\_p2p\_dht\_arc-0.0.3](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.3)

## [kitsune\_p2p\_mdns-0.0.2](crates/kitsune_p2p_mdns/CHANGELOG.md#0.0.2)

## [mr\_bundle-0.0.4](crates/mr_bundle/CHANGELOG.md#0.0.4)

## [holochain\_util-0.0.4](crates/holochain_util/CHANGELOG.md#0.0.4)

## [hdk-0.0.107](crates/hdk/CHANGELOG.md#0.0.107)

### Changed

- hdk: `schedule` function now takes a String giving a function name to schedule, rather than a Duration

## [hdk\_derive-0.0.9](crates/hdk_derive/CHANGELOG.md#0.0.9)

## [holochain\_zome\_types-0.0.9](crates/holochain_zome_types/CHANGELOG.md#0.0.9)

### Added

- Added `Schedule` enum to define schedules

## [kitsune\_p2p\_timestamp-0.0.3](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.0.3)

## [holo\_hash-0.0.7](crates/holo_hash/CHANGELOG.md#0.0.7)

## [fixt-0.0.6](crates/fixt/CHANGELOG.md#0.0.6)

# 20210916.085414

## [holochain-0.0.106](crates/holochain/CHANGELOG.md#0.0.106)

### Changed

- HDK `sys_time` now returns a `holochain_zome_types::prelude::Timestamp` instead of a `core::time::Duration`.
- Exposes `UninstallApp` in the conductor admin API.

## [holochain\_test\_wasm\_common-0.0.6](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.6)

## [holochain\_cascade-0.0.6](crates/holochain_cascade/CHANGELOG.md#0.0.6)

## [holochain\_cli-0.0.7](crates/holochain_cli/CHANGELOG.md#0.0.7)

- Added the `hc web-app` sub-command for bundling up a UI with a previously created hApp bundle.  It uses the same same behavior as `hc dna` and `hc app` to specify the .yaml manifest file.

## [holochain\_cli\_sandbox-0.0.6](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.6)

- Added `UninstallApp` command.

## [holochain\_websocket-0.0.6](crates/holochain_websocket/CHANGELOG.md#0.0.6)

## [holochain\_conductor\_api-0.0.6](crates/holochain_conductor_api/CHANGELOG.md#0.0.6)

## [holochain\_state-0.0.6](crates/holochain_state/CHANGELOG.md#0.0.6)

## [holochain\_wasm\_test\_utils-0.0.6](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.6)

## [holochain\_p2p-0.0.6](crates/holochain_p2p/CHANGELOG.md#0.0.6)

## [holochain\_cli\_bundle-0.0.5](crates/holochain_cli_bundle/CHANGELOG.md#0.0.5)

- Added the `hc web-app` subcommand, with the exact same behaviour and functionality as `hc dna` and `hc app`.

## [holochain\_types-0.0.6](crates/holochain_types/CHANGELOG.md#0.0.6)

- Added `WebAppManifest` to support `.webhapp` bundles. This is necessary to package hApps together with web UIs, to export to the Launcher and Holo.

## [holochain\_keystore-0.0.6](crates/holochain_keystore/CHANGELOG.md#0.0.6)

## [holochain\_sqlite-0.0.6](crates/holochain_sqlite/CHANGELOG.md#0.0.6)

## [kitsune\_p2p-0.0.6](crates/kitsune_p2p/CHANGELOG.md#0.0.6)

## [kitsune\_p2p\_proxy-0.0.5](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.5)

## [kitsune\_p2p\_transport\_quic-0.0.5](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.5)

## [kitsune\_p2p\_types-0.0.5](crates/kitsune_p2p_types/CHANGELOG.md#0.0.5)

## [hdk-0.0.106](crates/hdk/CHANGELOG.md#0.0.106)

## [hdk\_derive-0.0.8](crates/hdk_derive/CHANGELOG.md#0.0.8)

## [holochain\_zome\_types-0.0.8](crates/holochain_zome_types/CHANGELOG.md#0.0.8)

## [kitsune\_p2p\_timestamp-0.0.2](crates/kitsune_p2p_timestamp/CHANGELOG.md#0.0.2)

## [holo\_hash-0.0.6](crates/holo_hash/CHANGELOG.md#0.0.6)

### Fixed

- Crate now builds with `--no-default-features`

# 20210901.105419

***Note***: The following crates could not be published to crates.io due to build errors:

- hdk\_derive-0.0.7
- hdk-0.0.105
- holochain\_state-0.0.5
- holochain\_conductor\_api-0.0.5
- holochain\_cascade-0.0.5”,
- holochain\_test\_wasm\_common-0.0.5
- holochain-0.0.105

## [holochain-0.0.105](crates/holochain/CHANGELOG.md#0.0.105)

## [holochain\_test\_wasm\_common-0.0.5](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.5)

## [holochain\_cascade-0.0.5](crates/holochain_cascade/CHANGELOG.md#0.0.5)

## [holochain\_cli-0.0.6](crates/holochain_cli/CHANGELOG.md#0.0.6)

## [holochain\_websocket-0.0.5](crates/holochain_websocket/CHANGELOG.md#0.0.5)

## [holochain\_conductor\_api-0.0.5](crates/holochain_conductor_api/CHANGELOG.md#0.0.5)

## [holochain\_state-0.0.5](crates/holochain_state/CHANGELOG.md#0.0.5)

## [holochain\_wasm\_test\_utils-0.0.5](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.5)

## [holochain\_p2p-0.0.5](crates/holochain_p2p/CHANGELOG.md#0.0.5)

## [holochain\_types-0.0.5](crates/holochain_types/CHANGELOG.md#0.0.5)

## [holochain\_keystore-0.0.5](crates/holochain_keystore/CHANGELOG.md#0.0.5)

## [holochain\_sqlite-0.0.5](crates/holochain_sqlite/CHANGELOG.md#0.0.5)

## [kitsune\_p2p-0.0.5](crates/kitsune_p2p/CHANGELOG.md#0.0.5)

## [hdk-0.0.105](crates/hdk/CHANGELOG.md#0.0.105)

## [hdk\_derive-0.0.7](crates/hdk_derive/CHANGELOG.md#0.0.7)

## [holochain\_zome\_types-0.0.7](crates/holochain_zome_types/CHANGELOG.md#0.0.7)

# 20210825.101130

## [holochain-0.0.104](crates/holochain/CHANGELOG.md#0.0.104)

- Updates lair to 0.0.4 which pins rcgen to 0.8.11 to work around [https://github.com/est31/rcgen/issues/63](https://github.com/est31/rcgen/issues/63)

## [holochain\_test\_wasm\_common-0.0.4](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.4)

## [holochain\_cascade-0.0.4](crates/holochain_cascade/CHANGELOG.md#0.0.4)

## [holochain\_cli-0.0.5](crates/holochain_cli/CHANGELOG.md#0.0.5)

## [holochain\_cli\_sandbox-0.0.5](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.5)

## [holochain\_websocket-0.0.4](crates/holochain_websocket/CHANGELOG.md#0.0.4)

## [holochain\_conductor\_api-0.0.4](crates/holochain_conductor_api/CHANGELOG.md#0.0.4)

## [holochain\_state-0.0.4](crates/holochain_state/CHANGELOG.md#0.0.4)

## [holochain\_wasm\_test\_utils-0.0.4](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.4)

## [holochain\_p2p-0.0.4](crates/holochain_p2p/CHANGELOG.md#0.0.4)

## [holochain\_cli\_bundle-0.0.4](crates/holochain_cli_bundle/CHANGELOG.md#0.0.4)

## [holochain\_types-0.0.4](crates/holochain_types/CHANGELOG.md#0.0.4)

## [holochain\_keystore-0.0.4](crates/holochain_keystore/CHANGELOG.md#0.0.4)

## [holochain\_sqlite-0.0.4](crates/holochain_sqlite/CHANGELOG.md#0.0.4)

## [kitsune\_p2p-0.0.4](crates/kitsune_p2p/CHANGELOG.md#0.0.4)

## [kitsune\_p2p\_proxy-0.0.4](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.4)

## [kitsune\_p2p\_transport\_quic-0.0.4](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.4)

## [kitsune\_p2p\_types-0.0.4](crates/kitsune_p2p_types/CHANGELOG.md#0.0.4)

## [hdk-0.0.104](crates/hdk/CHANGELOG.md#0.0.104)

## [hdk\_derive-0.0.6](crates/hdk_derive/CHANGELOG.md#0.0.6)

## [holochain\_zome\_types-0.0.6](crates/holochain_zome_types/CHANGELOG.md#0.0.6)

### Changed

- `CreateInput`, `DeleteInput`, `DeleteLinkInput` structs invented for zome io
- `EntryDefId` merged into `CreateInput`

### Added

- `ChainTopOrdering` enum added to define chain top ordering behaviour on write

# 20210817.185301

## [holochain-0.0.103](crates/holochain/CHANGELOG.md#0.0.103)

### Fixed

- This release solves the issues with installing happ bundles or registering DNA via the admin API concurrently. [\#881](https://github.com/holochain/holochain/pull/881).

### Changed

- Header builder now uses chain top timestamp for new headers if in the future
- Timestamps in headers require strict inequality in sys validation

## [holochain\_test\_wasm\_common-0.0.3](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.3)

## [holochain\_cascade-0.0.3](crates/holochain_cascade/CHANGELOG.md#0.0.3)

## [holochain\_cli-0.0.4](crates/holochain_cli/CHANGELOG.md#0.0.4)

## [holochain\_cli\_sandbox-0.0.4](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.4)

## [holochain\_websocket-0.0.3](crates/holochain_websocket/CHANGELOG.md#0.0.3)

## [holochain\_conductor\_api-0.0.3](crates/holochain_conductor_api/CHANGELOG.md#0.0.3)

- BREAKING: CONDUCTOR CONFIG CHANGE–related to update to lair 0.0.3
  - `passphrase_service` is now required
    - The only implemented option is `danger_insecure_from_config`

#### Example

``` yaml
---
passphrase_service:
  type: danger_insecure_from_config
  passphrase: "foobar"
```

## [holochain\_state-0.0.3](crates/holochain_state/CHANGELOG.md#0.0.3)

## [holochain\_wasm\_test\_utils-0.0.3](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.3)

## [holochain\_p2p-0.0.3](crates/holochain_p2p/CHANGELOG.md#0.0.3)

## [holochain\_cli\_bundle-0.0.3](crates/holochain_cli_bundle/CHANGELOG.md#0.0.3)

## [holochain\_types-0.0.3](crates/holochain_types/CHANGELOG.md#0.0.3)

## [holochain\_keystore-0.0.3](crates/holochain_keystore/CHANGELOG.md#0.0.3)

- Updated to lair 0.0.3
  - switch to sqlite/sqlcipher for keystore backing database
  - enable encryption via passphrase (not on windows)

## [holochain\_sqlite-0.0.3](crates/holochain_sqlite/CHANGELOG.md#0.0.3)

## [kitsune\_p2p-0.0.3](crates/kitsune_p2p/CHANGELOG.md#0.0.3)

## [kitsune\_p2p\_proxy-0.0.3](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.3)

## [kitsune\_p2p\_transport\_quic-0.0.3](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.3)

## [kitsune\_p2p\_types-0.0.3](crates/kitsune_p2p_types/CHANGELOG.md#0.0.3)

## [kitsune\_p2p\_dht\_arc-0.0.2](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.2)

## [mr\_bundle-0.0.3](crates/mr_bundle/CHANGELOG.md#0.0.3)

## [holochain\_util-0.0.3](crates/holochain_util/CHANGELOG.md#0.0.3)

## [hdk-0.0.103](crates/hdk/CHANGELOG.md#0.0.103)

### Changed

- hdk: `sys_time` returns `Timestamp` instead of `Duration`

### Added

- hdk: Added `accept_countersigning_preflight_request`

- hdk: Added `session_times_from_millis`

- hdk: Now supports creating and updating countersigned entries

- hdk: Now supports deserializing countersigned entries in app entry `try_from`

- hdk: implements multi-call for:
  
  - `remote_call`
  - `call`
  - `get`
  - `get_details`
  - `get_links`
  - `get_link_details`
  
  We strictly only needed `remote_call` for countersigning, but feedback from the community was that having to sequentially loop over these common HDK functions is a pain point, so we enabled all of them to be async over a vector of inputs.

## [hdk\_derive-0.0.5](crates/hdk_derive/CHANGELOG.md#0.0.5)

## [holochain\_zome\_types-0.0.5](crates/holochain_zome_types/CHANGELOG.md#0.0.5)

### Added

- Countersigning related functions and structs

## [holo\_hash-0.0.5](crates/holo_hash/CHANGELOG.md#0.0.5)

## [fixt-0.0.5](crates/fixt/CHANGELOG.md#0.0.5)

# 20210722.172107

## [holochain-0.0.102](crates/holochain/CHANGELOG.md#0.0.102)

### Known Issues :exclamation:

- We’ve become aware of a bug that locks up the conductor when installing happ bundles or registering DNA via the admin API concurrently. Please perform these actions sequentially until we’ve resolved the bug.

### Fixed

- Concurrent zome calls could cause the `init()` zome callback to run multiple times concurrently, causing `HeadMoved` errors. This is fixed, so that `init()` can only ever run once.
  - If a zome call has been waiting for another zome call to finish running `init()` for longer than 30 seconds, it will timeout.

### Changed

- Apps now have a more complex status. Apps now can be either enabled/disabled as well as running/stopped, the combination of which is captured by three distinctly named states:
  - “Running” (enabled + running) -\> The app is running normally
  - “Paused” (enabled + stopped) -\> The app is currently stopped due to some minor problem in one of its cells such as failed network access, but will start running again as soon as it’s able. Some Cells may still be running normally.
  - “Disabled” (disabled + stopped) -\> The app is stopped and will remain so until explicitly enabled via `EnableApp` admin method. Apps can be disabled manually via `DisableApp`, or automatically due to an unrecoverable error in a Cell.
- Some admin methods are deprecated due to the app status changes:
  - `ActivateApp` is deprecated in favor of `EnableApp`
  - `DeactivateApp` is deprecated in favor of `DisableApp`
- Apps will be automatically Paused if not all of their cells are able to join the network during startup

### Added

- `InstallAppBundle` command added to admin conductor API. [\#665](https://github.com/holochain/holochain/pull/665)
- `DnaSource` in conductor\_api `RegisterDna` call now can take a `DnaBundle` [\#665](https://github.com/holochain/holochain/pull/665)
- New admin interface methods:
  - `EnableApp` (replaces `ActivateApp`)
  - `DisableApp` (replaces `DeactivateApp`)
  - `StartApp` (used to attempt to manually restart a Paused app)
- Using the 3 level PLRU instance cache from latest holochain wasmer `v0.0.72`

## [holochain\_test\_wasm\_common-0.0.2](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.2)

## [holochain\_cascade-0.0.2](crates/holochain_cascade/CHANGELOG.md#0.0.2)

## [holochain\_cli-0.0.3](crates/holochain_cli/CHANGELOG.md#0.0.3)

## [holochain\_cli\_sandbox-0.0.3](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.3)

## [holochain\_websocket-0.0.2](crates/holochain_websocket/CHANGELOG.md#0.0.2)

## [holochain\_conductor\_api-0.0.2](crates/holochain_conductor_api/CHANGELOG.md#0.0.2)

## [holochain\_state-0.0.2](crates/holochain_state/CHANGELOG.md#0.0.2)

## [holochain\_wasm\_test\_utils-0.0.2](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.2)

## [holochain\_p2p-0.0.2](crates/holochain_p2p/CHANGELOG.md#0.0.2)

## [holochain\_cli\_bundle-0.0.2](crates/holochain_cli_bundle/CHANGELOG.md#0.0.2)

## [holochain\_types-0.0.2](crates/holochain_types/CHANGELOG.md#0.0.2)

## [holochain\_keystore-0.0.2](crates/holochain_keystore/CHANGELOG.md#0.0.2)

## [holochain\_sqlite-0.0.2](crates/holochain_sqlite/CHANGELOG.md#0.0.2)

## [kitsune\_p2p-0.0.2](crates/kitsune_p2p/CHANGELOG.md#0.0.2)

## [kitsune\_p2p\_proxy-0.0.2](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.2)

## [kitsune\_p2p\_transport\_quic-0.0.2](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.2)

## [kitsune\_p2p\_types-0.0.2](crates/kitsune_p2p_types/CHANGELOG.md#0.0.2)

## [mr\_bundle-0.0.2](crates/mr_bundle/CHANGELOG.md#0.0.2)

## [holochain\_util-0.0.2](crates/holochain_util/CHANGELOG.md#0.0.2)

## [hdk-0.0.102](crates/hdk/CHANGELOG.md#0.0.102)

### Changed

- hdk: fixed wrong order of recipient and sender in `x_25519_x_salsa20_poly1305_decrypt`

## [hdk\_derive-0.0.4](crates/hdk_derive/CHANGELOG.md#0.0.4)

## [holochain\_zome\_types-0.0.4](crates/holochain_zome_types/CHANGELOG.md#0.0.4)

## [holo\_hash-0.0.4](crates/holo_hash/CHANGELOG.md#0.0.4)

## [fixt-0.0.4](crates/fixt/CHANGELOG.md#0.0.4)

# 20210624.155736

***:exclamation: Performance impact***

Please navigate to the holochain crate release notes further down for details on the performance impact in this release.

## [holochain-0.0.101](crates/holochain/CHANGELOG.md#0.0.101)

This version contains breaking changes to the conductor API as well as a major upgrade to the underlying Wasm runtime.

***:exclamation: Performance impact***

The version of wasmer that is used in this holochain release contains bugs in the scoping of wasmer modules vs. instances, such that it blocks the proper release of memory and slows down execution of concurrent Wasm instances. While we were able to at least mitigate these effects and are coordinating with wasmer to find a proper solution as soon as possible.

The severity of these issues increases with cell concurrency, i.e. using multiple cells with the same DNA. Application development with a single conductor and a few cells are expected to work well unless your machine has serious resource restrictions.

### Added

- `InstallAppBundle` command added to admin conductor API. [\#665](https://github.com/holochain/holochain/pull/665)
- `DnaSource` in conductor\_api `RegisterDna` call now can take a `DnaBundle` [\#665](https://github.com/holochain/holochain/pull/665)

### Removed

- BREAKING:  `InstallAppDnaPayload` in admin conductor API `InstallApp` command now only accepts a hash.  Both properties and path have been removed as per deprecation warning.  Use either `RegisterDna` or `InstallAppBundle` instead. [\#665](https://github.com/holochain/holochain/pull/665)
- BREAKING: `DnaSource(Path)` in conductor\_api `RegisterDna` call now must point to `DnaBundle` as created by `hc dna pack` not a `DnaFile` created by `dna_util` [\#665](https://github.com/holochain/holochain/pull/665)

### CHANGED

- Updated to a version of `holochain_wasmer` that includes a migration to wasmer v2+. [\#773](https://github.com/holochain/holochain/pull/773/files), [\#801](https://github.com/holochain/holochain/pull/80), [\#836](https://github.com/holochain/holochain/pull/836)
- Introduced a simple instance cache to mitigate and potentially outweigh the effects of the aforementioned wasmer conditions [\#848](https://github.com/holochain/holochain/pull/848)

## [holochain\_test\_wasm\_common-0.0.1](crates/holochain_test_wasm_common/CHANGELOG.md#0.0.1)

## [holochain\_cascade-0.0.1](crates/holochain_cascade/CHANGELOG.md#0.0.1)

## [holochain\_cli-0.0.2](crates/holochain_cli/CHANGELOG.md#0.0.2)

### Removed

- temporarily removed `install_app` from `hc`: its not clear if we should restore yet as mostly should be using `install_app_bundle` [\#665](https://github.com/holochain/holochain/pull/665)

## [holochain\_cli\_sandbox-0.0.2](crates/holochain_cli_sandbox/CHANGELOG.md#0.0.2)

## [holochain\_websocket-0.0.1](crates/holochain_websocket/CHANGELOG.md#0.0.1)

## [holochain\_conductor\_api-0.0.1](crates/holochain_conductor_api/CHANGELOG.md#0.0.1)

## [holochain\_state-0.0.1](crates/holochain_state/CHANGELOG.md#0.0.1)

## [holochain\_wasm\_test\_utils-0.0.1](crates/holochain_wasm_test_utils/CHANGELOG.md#0.0.1)

## [holochain\_p2p-0.0.1](crates/holochain_p2p/CHANGELOG.md#0.0.1)

## [holochain\_cli\_bundle-0.0.1](crates/holochain_cli_bundle/CHANGELOG.md#0.0.1)

## [holochain\_types-0.0.1](crates/holochain_types/CHANGELOG.md#0.0.1)

### Changed

- BREAKING: All references to `"uuid"` in the context of DNA has been renamed to `"uid"` to reflect that these IDs are not universally unique, but merely unique with regards to the zome code (the genotype) [\#727](https://github.com/holochain/holochain/pull/727)

## [holochain\_keystore-0.0.1](crates/holochain_keystore/CHANGELOG.md#0.0.1)

## [holochain\_sqlite-0.0.1](crates/holochain_sqlite/CHANGELOG.md#0.0.1)

## [kitsune\_p2p-0.0.1](crates/kitsune_p2p/CHANGELOG.md#0.0.1)

## [kitsune\_p2p\_proxy-0.0.1](crates/kitsune_p2p_proxy/CHANGELOG.md#0.0.1)

## [kitsune\_p2p\_transport\_quic-0.0.1](crates/kitsune_p2p_transport_quic/CHANGELOG.md#0.0.1)

## [kitsune\_p2p\_types-0.0.1](crates/kitsune_p2p_types/CHANGELOG.md#0.0.1)

## [kitsune\_p2p\_dht\_arc-0.0.1](crates/kitsune_p2p_dht_arc/CHANGELOG.md#0.0.1)

## [kitsune\_p2p\_mdns-0.0.1](crates/kitsune_p2p_mdns/CHANGELOG.md#0.0.1)

## [mr\_bundle-0.0.1](crates/mr_bundle/CHANGELOG.md#0.0.1)

## [holochain\_util-0.0.1](crates/holochain_util/CHANGELOG.md#0.0.1)

## [hdk-0.0.101](crates/hdk/CHANGELOG.md#0.0.101)

### Changed

- Added `HdkT` trait to support mocking the host and native rust unit tests

### Added

- Added `sign_ephemeral` and `sign_ephemeral_raw`

## [hdk\_derive-0.0.3](crates/hdk_derive/CHANGELOG.md#0.0.3)

## [holochain\_zome\_types-0.0.3](crates/holochain_zome_types/CHANGELOG.md#0.0.3)

### Changed

- `Signature` is a 64 byte ‘secure primitive’

## [holo\_hash-0.0.3](crates/holo_hash/CHANGELOG.md#0.0.3)

## [fixt-0.0.3](crates/fixt/CHANGELOG.md#0.0.3)

### Changed

- Named bytes fixturators like `SixtyFourBytes` are now fixed length arrays

### Added

- Added `SixtyFourBytesVec` to work like the old `Vec<u8>` implementation

# \[20210304.120604\]

This will include the hdk-0.0.100 release.

## [hdk-0.0.100](crates/hdk/CHANGELOG.md#0.0.100)

### Changed

- hdk: fixup the autogenerated hdk documentation.

# 20210226.155101

This release was initiated for publishing the HDK at version *0.0.100-alpha.1*. We are in the process of redefining the release process around this repository so rough edges are still expected at this point.

### Added

- Added App Validation workflow that runs app validation as authority [\#330](https://github.com/holochain/holochain/pull/330)
- Added validation package to entry defs see for usage [\#344](https://github.com/holochain/holochain/pull/344)
- Implemented the `emit_signals` host function [\#371](https://github.com/holochain/holochain/pull/371), which broadcasts a signal across all app interfaces (fine-grained pub/sub to be done in future work)
- get\_details on a HeaderHash now returns the updates if it’s an entry header
- call host fn (This is an actual function not a macro). Allows you to call a zome that is installed on the same conductor. [\#453](https://github.com/holochain/holochain/pull/453)
- Added create link HeaderHash to the Link type
- `remote_signal` host function to send a signal to a list of agents without blocking on the responses. See [\#546](https://github.com/holochain/holochain/pull/546) or the docs for the hdk.
- `hc` utility. Work with DNA and hApp bundle files, set up sandbox environments for testing and development purposes, make direct admin calls to running conductors, and more.

### Changed

- BREAKING: get\_details and get\_links\_details return SignedHeaderHashed instead of the header types [\#390](https://github.com/holochain/holochain/pull/390)
- BREAKING: ZomeInfo now returns the ZomeId [\#390](https://github.com/holochain/holochain/pull/390)
- BREAKING: HoloHash now serializes as a plain 39-byte sequence, instead of a `{hash, hash_type}` structure [\#459](https://github.com/holochain/holochain/pull/459)
- BREAKING: (Almost) all HDK functions have been converted from macros to functions [\#478](https://github.com/holochain/holochain/pull/478)
- Admin interface method `install_app` has its `app_id` field renamed to `installed_app_id` so as not to conflict with the future concept of an “app id”
- Admin interface method `list_active_app_ids` renamed to `list_active_apps`
- BREAKING: JSON replaced with YAML for DNA Properties as well as the DNA manifest (dna.yaml instead of dna.json) [\#592](https://github.com/holochain/holochain/pull/592)
- BREAKING: format of AppInfo changed

### Removed

- The `dna_util` has absorbed by the new `hc` utility.

### Fixed

- If installing the same app\_id twice, previously the second installation would overwrite the first. Now it is an error to do so.
