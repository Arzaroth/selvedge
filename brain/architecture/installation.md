# Installation and caller identity

A caller supplies a static Project. The first binary names the release archive.
Aliases still work after an upgrade. Legacy names are removed. A frontend
declares its payload, version source and restart policy. The project version
comes from the application so comparing it with an upstream release is meaningful.

The library also provides process lookup and start times without the network
feature. Keep these available to clients that only read cached state.

## Sources

[Project and targets](../../src/lib.rs), [payload handling](../../src/frontend.rs),
[process lookup](../../src/proc.rs), [caller fixtures](../../tests/callers.rs).
