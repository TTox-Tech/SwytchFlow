# Files and object storage

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Local ownership
Use an app-controlled directory per workspace. Keep originals immutable, derived proxies identifiable and export manifests versioned. Validate file type independently of extension. Restrict paths, symlinks, decoder resources, temporary space and network reach. Never give a renderer unrestricted access to the project tree.

## Transfers
Resolve endpoint and scoped credentials through [Provider capability register](CONNECTORS.md). Stream listings and bytes. Persist progress at verified chunk boundaries. For conflicting names preserve distinct versions. Never overwrite user originals or issue a remote deletion. When metadata is insufficient for byte verification, display the weaker evidence explicitly.

## Recovery
Write an interrupted local output to a unique staging location, verify length and digest when available and only then promote it. Reconcile storage success followed by a missing database record before retry. A backup must include the manifest, source ownership references and any app-owned originals required for restore. [Creative production and rights](MEDIA.md) defines creative use.

## Referenced from
[SwytchDrive reference coverage](COVERAGE.md) · [01 · Offline engagement](phases/P01.md) · [05 · Creative production](phases/P05.md) · [Creative production and rights](MEDIA.md) · [Threat model and safety case](THREAT-MODEL.md) · [Case to API and research index](TRACEABILITY.md)
