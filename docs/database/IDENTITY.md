# Identity · 13 tables

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

See [Database schema guide](README.md) for inherited keys, engines, nullability and scope. Business owner · [Access matrix](../PERMISSIONS.md).

## workspaces

Authority root. One writer generation controls all sensitive work.

- Fields · name text · locale text · zone text · currency currency · mode text · writer_epoch count · dispatch_held boolean

- Unique (id)

- Operation touchpoints · setupWorkspace [API 00 · Portable workspace](../api/OP00.md)

## principals

Workspace-scoped representation of a person or service.

- Fields · subject_key text · display_name text · status text

- Unique (workspace_id, subject_key)

- Operation touchpoints · setupWorkspace [API 00 · Portable workspace](../api/OP00.md)

## brands

Recheck outbound identity on change.

- Fields · name text · sender_label text

- Unique (workspace_id, name)

- Operation touchpoints · setupWorkspace [API 00 · Portable workspace](../api/OP00.md)

## locations

Explicit branch boundary.

- Fields · brand_id id → brands · name text · zone text

- Unique (workspace_id, brand_id, name)

- Operation touchpoints · setupWorkspace [API 00 · Portable workspace](../api/OP00.md)

## memberships

Deny expired and suspended assignments.

- Fields · principal_id id → principals · role text · valid_from instant · revoked_at instant?

- Index (workspace_id, principal_id, revoked_at)

- Operation touchpoints · setupWorkspace [API 00 · Portable workspace](../api/OP00.md), revokeMembership [API 04 · People and delivery](../api/OP04.md)

## sessions

No raw token or provider credential.

- Fields · principal_id id → principals · expires_at instant · revoked_at instant? · assurance text

- Index (workspace_id, principal_id, expires_at)

- Operation touchpoints · revokeMembership [API 04 · People and delivery](../api/OP04.md)

## invitations

One accepted session per invitation.

- Fields · party_id id → parties · role text · expires_at instant · redeemed_at instant? · issued_by id → principals

- Index (workspace_id, party_id, expires_at)

- Operation touchpoints · createInvite [API 04 · People and delivery](../api/OP04.md)

## access_grants

Exactly one grantee. Missing scope never implies global permission.

- Fields · membership_id id? → memberships · invitation_id id? → invitations · project_id id? → projects · location_id id? → locations · permission text · expires_at instant?

- Index (workspace_id, membership_id, project_id)

- Operation touchpoints · createInvite [API 04 · People and delivery](../api/OP04.md), revokeMembership [API 04 · People and delivery](../api/OP04.md)

## parties

Do not infer identity from contact data.

- Fields · display_name text · kind text · status text

- Index (workspace_id, display_name)

- Operation touchpoints · createParty [API 01 · Offline engagement](../api/OP01.md), getTimeline [API 01 · Offline engagement](../api/OP01.md), linkAlias [API 01 · Offline engagement](../api/OP01.md), convertLead [API 03 · Client acquisition](../api/OP03.md)

## contacts

Nonunique normalized matching within one tenant.

- Fields · channel text · protected_value protected reference · match_ref text

- Index (workspace_id, channel, match_ref)

- Operation touchpoints · createParty [API 01 · Offline engagement](../api/OP01.md), registerContact [API 01 · Offline engagement](../api/OP01.md)

## party_contacts

A person can represent different organizations.

- Fields · party_id id → parties · contact_id id → contacts · role text · valid_until instant?

- Unique (workspace_id, party_id, contact_id, role)

- Operation touchpoints · createParty [API 01 · Offline engagement](../api/OP01.md)

## consents

Recheck source and withdrawal before every action.

- Fields · party_id id → parties · contact_id id? → contacts · purpose text · channel text · notice_version text · granted_at instant · expires_at instant · evidence_id id → sources · withdrawn_at instant?

- Index (workspace_id, party_id, purpose, channel)

- Operation touchpoints · recordConsent [API 00 · Portable workspace](../api/OP00.md), withdrawConsent [API 00 · Portable workspace](../api/OP00.md), previewSegment [API 03 · Client acquisition](../api/OP03.md)

## privacy_requests

Verified identity before response.

- Fields · party_id id → parties · kind text · state text · received_at instant · due_at instant · hold_reason text?

- Index (workspace_id, state, due_at)

- Operation touchpoints · exportManifest [API 01 · Offline engagement](../api/OP01.md)

## Referenced from
[API 00 · Portable workspace](../api/OP00.md) · [API 01 · Offline engagement](../api/OP01.md) · [API 03 · Client acquisition](../api/OP03.md) · [API 04 · People and delivery](../api/OP04.md) · [Database schema guide](README.md)
