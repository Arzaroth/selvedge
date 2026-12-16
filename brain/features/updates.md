# Updates

A cached release check and permission to replace a binary are separate decisions.
Check ownership first. A package-managed installation needs its package manager.
An MSI installation delegates replacement to the installer and the caller must
exit promptly when the installer launches. A direct installation takes an
exclusive lock and updates the binaries and their installed frontend payloads
from the same archive.

The default self-update feature supplies a TLS provider. Applications that
choose their own use updater and install the provider before fetching releases.

## Sources

[Update policy and tests](../../src/update.rs), [cached state](../../src/state.rs),
[feature definitions](../../Cargo.toml), [caller fixtures](../../tests/callers.rs).
