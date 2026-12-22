# fs-lib-package-command

What a package command of the os contract (`fs_kernel_interfaces::object::os`) means, and the rules that hold around it. Every package format uses it; it knows no format, starts no program and touches no file.

A format implements `Packages` and hands its commands to `run` (`serves` says which keys these are).

- **The door:** record = package name; `version`, `digest`, `source`, `transaction` and nothing else, each at most once; `source` at most 2048 bytes without control characters. The bytes come from the `Stage`: the proof must be for the asked hash and the bytes are measured against it.
- **Several packages in one run** (`transaction`, `package.commit`): a noted package is checked like a single command and changes nothing. The transaction belongs to the connection, person and actor of the first note, read from the sender (`Context::link` of the contract; a sender tied to no connection gets `no-connection`), ends with that connection, holds a package once, and is bounded by the `Bounds` the backend was given. The commit checks every item again, switches (in one run where the format has `Together`), and puts back what it switched when not all arrive; if it cannot, the answer is `failed` with `name=where` per package.
- **The way back** (`package.restore`): a system that already is as asked (that version, or nothing and none asked) stays as it is. Only a way back that would change something needs the fact, what the last switch replaced; anything else is `not-restored`. Either way the fact is used up.
- **What is there** (`package.state`, no argument, changes nothing): `absent`, `present <version>` or `unknown` of the contract. Installed without one nameable version, and every error of the system, is `unknown`. The version is the strict one the format read (`0.1.0~rc.6` answers `0.1.0-rc.6`).
- **System packages** (`Native` over `SystemFormat` and `Prepared`): the file must hold the named package and version before it is installed (`not-the-named-package`), the system must be at that version after a run that said it went well (`not-as-asked`), only an installed name is removed, it must be gone after a removal that said it went well (`not-as-asked`, the fact stays), and no downgrade is ever made.
- **Feature `fake`:** `fake::conformance` is the run every format makes against its own `Packages` object, `fake::transaction_conformance` the one for transactions; `fake::Shelf` is a stage that vouches for any bytes. Test equipment only.

Not here: formats, program starts, files, whether an object fits a host, catalog or signature decisions, the package lock.

Known limit: only the upstream version is compared, not an rpm release or a deb revision.

Not released and not published.

Pattern: Command and Template Method. Licence: MIT OR Apache-2.0. Claude (Anthropic) helped write this code.
