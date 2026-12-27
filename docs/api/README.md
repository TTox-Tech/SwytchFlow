# API conventions and transport bindings

**SP01 implementation** · [Runtime and tables](../architecture/RUNTIME.md) · [Local operations](../DESKTOP.md) · [Evidence](../STATE.md)

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

## Revision 0.4.0
[Four critical traces and contract corrections](../sprints/CONTRACT-REVIEW.md) owns the current revisions for U013, U018, U023 and U062. The hosted API is still pre-release. No live transport is enabled.

## Contract boundary
The proposed OpenAPI 3.1 document describes the optional hosted HTTP interface. The same logical operation names bind to explicit Tauri IPC commands and CLI subcommands, with the same request and response schemas. The desktop does not require a loopback HTTP server. The reserved .invalid host is intentional. These are internal application contracts. No path claims a Swytchcode method exists.

See [Operation directory](OPERATIONS.md) for the full operation directory, [Push events, jobs and callback delivery](EVENTS.md) for callbacks, [API exchanges and negative tests](EXCHANGES.md) for examples and [Contract readiness and unresolved surfaces](GAPS.md) for unresolved interfaces. References · [OpenAPI 3.1.1](https://spec.openapis.org/oas/v3.1.1.html) and [problem details](https://www.rfc-editor.org/rfc/rfc9457.html).

## Authentication and scope
Hosted requests carry a short-lived workspace session. A valid principal can bootstrap only their own workspace. For existing workspaces check active membership, assignment, resource audience and current policy. A role name in the catalogue is an action class. It is not a grant. Owner has operational rights subject to separation of duties. Member means a currently assigned human with that specific capability. Reviewer means a scoped reviewer. Proposer permits only an approved proposal adapter or authorized human. The runtime cannot mint an owner session.

Desktop obtains actor identity from the trusted session. CLI uses the same authority checks and secure credential facilities. Never accept role claims from a request body. A route identifier is a scoped reference, never a credential. Return a non-disclosing 404 outside object scope. Use 403 for an unavailable action within an otherwise visible scope.

## Request and retry
Use application/json and explicit typed fields. Reject unknown input fields. Time values include UTC offset. A reference may resolve only inside the active workspace. Request body size is capped at 256 KiB for metadata. Files use separate staged handles. No endpoint accepts arbitrary filesystem paths, executable commands or provider URLs.

Every POST carries a fresh 16–128 character Idempotency-Key. Scope by workspace and actor. Fingerprint operation, normalized route, body and expected validator. Check current authorization before returning a cached response. Identical successful replay returns the original status and record. A changed fingerprint returns 409. An in-flight request with the same key returns 409 with a wait indicator. Unknown effects remain blocked independently of request-key retention.

For writes below an existing aggregate, read its current strong ETag using readVersion. Use that validator in If-Match. Missing gives 428. A mismatched current version gives 412 for a new intent. Check an identical replay before performing that comparison. A nested creation acts on its path parent. Top-level creates re-read all referenced resources inside the write transaction. Validator identity and content digest have different purposes.

## Results and errors
200 reads a representation. 201 persists a local record. 202 returns a durable job reference only. A completed local queue request cannot imply a confirmed external effect. Problem responses use application/problem+json. The Problem schema supplies type, title, status, code, correlationId and retry. Suggested retry values are never, refresh, reconcile and backoff. A rate-limited response may include Retry-After. Only repeat safe operations. Match stable codes to [Recovery and error catalogue](../ERRORS.md).

List reads accept an opaque cursor and limit from 1 to 100, default 25. Cursors bind account scope, filter and snapshot revision. A changed permission or expired snapshot requires a fresh authorized read. Never leak total counts from an inaccessible scope.

## Compatibility
Unknown schema versions, monetary scales, authorization states and action kinds fail closed. Additive response changes require compatibility fixtures for strict consumers. Breaking changes require a new major route and an explicit overlapping support window. [Contract readiness and unresolved surfaces](GAPS.md) owns the unresolved support duration.

## Taking the documentation into review
Consult the companion JSON and CSV files in docs/api. The operation catalogue is generated from the same operation inventory. Every example is a synthetic shape check. No credentials are bundled and no example is a live request.

## Companion files
[OpenAPI 3.1 contract](openapi.json) · [Operation register](operations.csv) · [Valid shape fixtures](examples.json) · [Negative fixtures](invalid.json)

## Referenced from
[Four critical traces and contract corrections](../sprints/CONTRACT-REVIEW.md) · [Interface contracts](../API.md) · [Technical design entry point](../architecture/INDEX.md) · [Operation directory](OPERATIONS.md) · [API 00 · Portable workspace](OP00.md) · [API 01 · Offline engagement](OP01.md) · [API 02 · Assisted intake](OP02.md) · [API 03 · Client acquisition](OP03.md) · [API 04 · People and delivery](OP04.md) · [API 05 · Creative production](OP05.md) · [API 06 · Distribution](OP06.md) · [API 07 · Financial operations](OP07.md) · [API 08 · Calls and reception](OP08.md) · [API 09 · Additional professions](OP09.md) · [API 10 · Operations and exit](OP10.md)
