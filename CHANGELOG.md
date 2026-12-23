# Changelog

Version = tag (number scheme 0.N.x: appending = x, a break = N). No tag is set by the work branch.

## 0.5.0

### English

- 0.5.0 (breaking, pre-V1 working version, only lightly tested, may change): minimums raised to the 0.9 contract line, the one wave with the os layer: fs-kernel-interfaces and fs-kernel-catalogs 0.9.0, fs-kernel-signing 0.8.7, fs-kernel-types 0.2.6. The feature `fake` now also needs `fs-kernel-way` 0.15.1 (feature `fake`), because `Caller::Connection` holds the one `fs_kernel_way::Caller` and a test makes one with `Caller::made_up`; the fake stage and the tests changed in that shape only (no logic change). Consumers: fs-os-rpm (same wave), fs-os-deb, fs-module-packages. AI help: written with Claude (Sonnet 5.5).
- Changed (behaviour; AI-assisted by Claude Sonnet 5.5): in the detail of a `failed` refusal a line break or tab becomes one space (two stderr lines no longer run together) and U+2028 and U+2029 are removed with the other direction and zero-width marks.

## 0.4.0

### English

- 0.4.0 (breaking, pre-V1 working version, only lightly tested, may change): minimums raised to the 0.8 line (see below) and the command `package.origin`.
- Added (additive, pre-V1 working version, only lightly tested, may change): the command `package.origin` (served by [`serves`], read, same door and no right beyond `package.state`'s) and `Origin` (`Unknown` or `Known { signatures, repo }`): where an installed package came from. `signatures` holds EVERY signature the system reads (`SignatureClaim::KeyId` of 16 lower-case hex digits, or `SignatureClaim::Fingerprint` of 40 or 64); `repo` is a hint (`RepoId`) that never decides. The ids are newtypes checked at the edge. `Origin::signed_by(&Fingerprint)` is the one rule: a key id names the signer only when it equals the LAST 16 digits of the signer's full fingerprint, a fingerprint only in full, and ANY signature may name it; Unknown and a repository alone never match. The answer text is `unknown` or `known key:<id> fingerprint:<hex> repo:<id>` (`Origin::reply`, `Origin::from_reply`; text that does not parse is Unknown). `Packages::origin` and `SystemFormat::origin` default to Unknown, so no existing format changes; a system that cannot be asked also answers `unknown`. Honest limit: a signature id read from an installed package is an unverified claim; it only selects which packages may be OFFERED an update, the update's own signed fetch and verify stays the security. Kit: `fake::check_package_origin` (rows PO1 to PO6: has key, has repo, unreadable and says-nothing are unknown, argument refused). AI help: written with Claude (Sonnet 5.5).

- Changed (breaking, pre-V1 working version, only lightly tested, may change): minimums raised to the latest 0.8 patch line: fs-kernel-interfaces, fs-kernel-catalogs and fs-kernel-signing 0.8.6, fs-kernel-types 0.2.5 (lock refreshed).

- Changed (behaviour; AI-assisted by Claude Sonnet 5.5): the detail of a `failed` refusal is at most 256 bytes: a longer one is cut at a character border and ends in `...` (the whole text stays within the limit); control characters and direction/zero-width marks are removed first (foreign text must not steer the caller's screen or log). Added: `refusal::DETAIL_MAX` (public const, 256).
- Changed (card N1, before release; `package.origin` is unreleased): `Fingerprint::key_id` is `Option<KeyId>`: only a 40-digit (version 4) fingerprint has one (its last 16 digits); a 64-digit (version 6) fingerprint has none, since by RFC 9580 its key id is the FIRST 64 bits. A version 6 signer is matched only by the full fingerprint. AI help: written with Claude (Sonnet 5.5).

## 0.3.0

### English

- 0.3.0 (breaking, pre-V1 working version, only lightly tested, may change): ported to the 0.8 contracts: `fs-kernel-interfaces` 0.8 (was `fs-interfaces` 0.7), `fs-kernel-catalogs` 0.8, `fs-kernel-signing` 0.8, `fs-kernel-types` 0.2 for the tests; the crate paths in the code are `fs_kernel_interfaces` and `fs_kernel_types`. No other code change; all 22 tests pass. The crate is published to the registry `freesynergy` (`publish = ["freesynergy"]`; the repo has the release callers written by `fs-release repo-init`), so the os packages stop pinning it by git revision. Fixed (security floor, found by the Windows job): `Launch::of` split the path at `/` only, so on Windows a `..` after a backslash passed (`C:\usr\..\bin\x`); it now splits at the separators of the platform (`std::path::is_separator`) and, on Windows, also refuses what Windows reads as something else: a part ending in a dot or a space (`.. `, `...`), a `:` after the drive letter (alternate data streams) and the reserved device names (`windows_name::parts_are_plain`, tested on every platform). Tests of the launch path use an absolute path of the platform they run on (a `/usr/...` path is not absolute on Windows). Written with AI help (Claude Sonnet 5.5, controller C13).
- Added (additive, pre-V1 working version, only lightly tested, may change): the question `package.launchable` (served by `serves`) and `Launch`: the program of an installed package a person may start, as the one resolved absolute path the system found among the package's own files, nothing else (no argument, no environment, nothing a caller names). Answers `launch <path>` or `none`; a system that cannot be asked answers `none`. `Packages::launchable` and `SystemFormat::launchable` default to none, so no existing format changes. Basis of `program.open` of fs-module-packages (Open before the object layer, decided 21.12.2026). AI help: written with Claude (Sonnet 5.5).
- Added (additive, pre-V1 working version, only lightly tested, may change): the command `package.running` (served by [`serves`]) and `Running` (`Yes`, `No`, `Unknown`): whether a program of the installed package runs now, so update and removal can refuse while it does (PK-10b of fs-module-packages). `Packages::running` and `SystemFormat::running` have a default that answers `Unknown`, so no existing format changes; a system that cannot be asked also answers `unknown`, never `no`. The command takes only the package, no argument. AI help: written with Claude (Sonnet 5.5).
- 0.2.0 (breaking, pre-V1 working version, only lightly tested, may change): ported to the 0.7.0 contracts (registry crates, `fs-kernel-interfaces` 0.7.0 behind `fs-interfaces`). No 0.6 compatibility layer. `Refusal` is built with `Refusal::from_wire` (its fields are private now). A run that failed is `failed` with status 502 (new `failed()`), not 500: the contract drops the detail of every 500, and `not-put-back: ...` must still be told. `invalid` is 422, as in the contract. `fake::command` builds a `Package` command. The test stage `Shelf` puts only bytes that match their proof (`Staged::new` is checked now), so the test of a stage with other bytes than proved is gone: it cannot be built any more. rust-version 1.95.
- Contract: fs-kernel-interfaces c4c42e60 (v0.6.1). Pin only, no code change.
- Command `package.state` (contract fs-kernel-interfaces 6441b0b9, 0.6.1): absent, present with its version, or unknown. Every format built on this library serves it.
- Contract: fs-kernel-interfaces 14ae29a3 (0.6.0). The fields of `Context` are private there: sender, person and actor are read with `person()` / `actor()`, the conformance rules make a second sender with `Context::from_connection`. Rules unchanged.
- Several packages in one run (card INST-MULTI): argument `transaction`, command `package.commit`, `Bounds` given to the backend, `Together` for one run of the package manager, `fake::transaction_conformance`. Contract: fs-kernel-interfaces dc036fbe.
- Contract: fs-kernel-interfaces 1c94220f. The SHA-256 of the staged bytes is `Digest::of` of the contract; the crate no longer depends on `sha2`.
- `transaction_conformance` has three more rules: a withdrawn file that is staged again still cancels, a run that says ok must have arrived, only what the commit switched is put back. A `package.commit` with an argument is refused before it uses the name up.
- Contract: fs-kernel-interfaces 90f14a5 (v0.5.4). The connection of a transaction is read from the sender (`Context::link`); `run_on` and the crate's own `Connection` are removed. A sender tied to no or a dead connection gets `no-connection`; only the connection, person and actor of the first note may add or commit.
- Written with the help of Claude (Anthropic).

### Deutsch

- 0.2.0 (bricht, Arbeitsstand vor V1, nur leicht getestet): auf die 0.7.0-Verträge umgestellt, keine 0.6-Kompatibilitätsschicht. Ein gescheiterter Lauf ist `failed` mit Status 502 statt 500 (der Vertrag lässt bei 500 das Detail weg). rust-version 1.95.
- Vertrag: fs-kernel-interfaces c4c42e60 (v0.6.1). Nur der Pin, kein Code geaendert.
- Befehl `package.state` (Vertrag fs-kernel-interfaces 6441b0b9, 0.6.1): nicht da, da mit Version, oder unbekannt. Jedes Format auf dieser Bibliothek bedient ihn.
- Vertrag: fs-kernel-interfaces 14ae29a3 (0.6.0). Die Felder von `Context` sind dort privat: Absender, Person und Akteur werden mit `person()` / `actor()` gelesen, die Konformitaetsregeln bauen einen zweiten Absender mit `Context::from_connection`. Regeln unveraendert.
- Mehrere Pakete in einem Lauf (Karte INST-MULTI): Argument `transaction`, Befehl `package.commit`, `Bounds` als Angabe an das backend, `Together` fuer einen Lauf des Paketverwalters, `fake::transaction_conformance`. Vertrag: fs-kernel-interfaces dc036fbe.
- Vertrag: fs-kernel-interfaces 1c94220f. Der SHA-256 der bereitgelegten Bytes ist `Digest::of` des Vertrags; die crate haengt nicht mehr an `sha2`.
- `transaction_conformance` hat drei weitere Regeln: eine zurueckgezogene und neu bereitgelegte Datei bricht trotzdem ab, ein Lauf, der ok sagt, muss angekommen sein, zurueckgestellt wird nur, was der commit umgestellt hat. Ein `package.commit` mit Argument wird abgelehnt, bevor er den Namen verbraucht.
- Vertrag: fs-kernel-interfaces 90f14a5 (v0.5.4). Die Verbindung einer Transaktion wird vom Absender gelesen (`Context::link`); `run_on` und die eigene `Connection` der crate sind entfernt. Ein Absender ohne oder mit beendeter Verbindung bekommt `no-connection`; nur Verbindung, Person und Akteur des ersten Vermerks duerfen ergaenzen oder abschliessen.
- Mit Hilfe von Claude (Anthropic) geschrieben.

## 0.1.0

### English

- First version: the door, the way back and the rules of a system package, once for tar.gz, rpm and deb; conformance run behind the feature `fake`. Moved from fs-os-targz, fs-os-rpm and fs-os-deb.
- Compared with those: unknown or repeated arguments are refused on every command; a system that already is as asked answers ok in both directions; the file must be what was asked, before and after the install; a system that cannot be asked is not changed; a removal that said it went well must have removed.
- Written with the help of Claude (Anthropic).

### Deutsch

- Erste Fassung: die Tür, der Rückweg und die Regeln eines Systempakets, einmal für tar.gz, rpm und deb; Konformitätslauf hinter dem Feature `fake`. Aus fs-os-targz, fs-os-rpm und fs-os-deb verschoben.
- Gegenüber diesen: unbekannte oder doppelte Argumente werden bei jedem Befehl abgelehnt; ein System, das schon ist wie gewünscht, antwortet in beiden Richtungen ok; die Datei muss vor und nach dem Installieren das Gewünschte sein; ein System, das sich nicht befragen lässt, wird nicht verändert; ein Entfernen, das Erfolg meldet, muss auch entfernt haben.
