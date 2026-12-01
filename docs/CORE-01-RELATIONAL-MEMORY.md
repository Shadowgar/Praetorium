# CORE-01 relational memory readiness

## Decision requested
Approve the v2 schema, in-place transactional migration, and lossless rollback requirements below. This design covers the current objective store only. Local memory remains available through the verified commander scope regardless of model configuration or external consent. Retrieval expansion and new memory types require separate approval.

## Storage contract

Keep the profile-local `objectives.sqlite3` and its existing SQLite application ID. Use `user_version = 2` for the relational format. Keep it independent of the galaxy database, with a single writer on the existing objective worker and the existing profile instance lock. Reuse bundled SQLite and rusqlite. Retain a bounded busy timeout, rollback journaling, `synchronous=EXTRA`, and `secure_delete=ON`. Enable and verify foreign keys on each connection before opening a transaction.

The durable scope is the exact pair `(verified Frontier ID, absolute journal-source string)`. Preserve v1 strings byte-for-byte. Names, path aliases, and transient generation counters have no role in durable identity. The service keeps the current source and commander generation checks on queued work, writes, and returned snapshots. A scope change must retire pending work and suppress stale results. Revisions still reject stale edits.

## Minimal schema and mapping

Use four `STRICT` tables. Below, `u64` means a fixed-width, eight-byte big-endian `BLOB` with a length check. This preserves the complete Rust unsigned range without casting to SQLite's signed integer. All timestamps use the existing signed epoch-second representation, with local display conversion at presentation time. A nullable timestamp preserves absence independently of a stored zero. Fields are required where the mapped v1 type requires a value.

| Table and key | Authoritative fields and v1 mapping |
| --- | --- |
| `memory_scope`, PK `scope_id INTEGER`, unique `(fid TEXT, source TEXT)` | The v1 row's FID, source, and positive signed `revision INTEGER`. `last_id u64` preserves the allocator high-water value even after deletions or reset. Nullable `active_id u64` maps `Memory.active` and references a running objective in this scope. A missing scope row retains the validated empty snapshot with revision zero. |
| `memory_record`, PK `(scope_id, id u64)`, unique `(scope_id, kind, position INTEGER)` | One row per objective, note, or proposal decision. `kind TEXT` is a checked discriminator. Zero-based position preserves each v1 vector's order, including the order used to evict old proposal decisions. Shared scoped IDs remain unique across all three kinds. |
| `draft_step`, PK `(scope_id, record_id, position INTEGER)` | Ordered `text TEXT`, `milestone INTEGER`, and `done INTEGER` from each draft's steps. Owner is an objective or proposal record in the same scope. |
| `objective_history`, PK `(scope_id, objective_id, position INTEGER)` | Ordered entries with signed `at INTEGER` and `change_kind TEXT` for Created, Edited, Selected, Status, or Progress. Status events carry their recorded enum value. Progress events carry the complete progress tuple below. Preserve append order when timestamps tie or arrive out of order. |

The `memory_record` discriminator controls these fields:

| Record kind | Fields |
| --- | --- |
| Objective | Draft fields, `author TEXT` (Commander or Model), `status TEXT` (Running, Paused, Completed), and optional progress tuple. |
| Note | `note_kind TEXT` (Preference or Decision), `note_text TEXT`, and `share_with_ask INTEGER`. Text with sharing disabled stays private. |
| Proposal decision | Full draft snapshot, signed decision `at INTEGER`, and nullable `accepted_objective_id u64`. NULL preserves a rejection. A populated ID references a model-authored objective in the same scope. Pending proposals are transient and have no persisted row. |

A draft maps title, description, constraints, and the checked criterion tag. The target is either `target_number u64` for CreditBalance, ScannedSystems, ExobiologyEarnings, and Manual, or `target_system TEXT` for Destination. Its steps belong to the record's own draft. An accepted proposal's draft and the resulting objective's draft remain distinct snapshots.

A progress tuple is `confirmed u64`, nullable `estimate u64`, `source TEXT`, and nullable `observed_at INTEGER`. Source retains CommanderReport, BalanceSnapshot, FullSystemScan, VistaGenomicsSale, or JournalArrival. An absent tuple has all four columns NULL. A present tuple requires both confirmed and source. Known zero remains an encoded zero. History `at` remains distinct from the observation timestamp. Current-session arrival validity still comes from the scoped game observation at read time. Migrated history alone cannot establish current arrival.

Use composite foreign keys for all record links. The active and accepted-objective links are deferred to handle cyclic imports and commands within one transaction. Check enum, boolean, position, width and kind-specific presence constraints in SQL. Validate invariants that depend on record kind or state, contiguous vector order, the high-water value, and existing text, count and canonical v1 payload limits using the existing Rust validation before commit. Keep command semantics, including clearing an active pointer on pause or delete, deleting decisions linked to a deleted objective, and retaining the allocator high-water value on reset. There is no search index or derived store in v2. Any later search index must be rebuildable from scoped authoritative rows.

## Privacy and authorization

Keep external grants and opt-outs in Settings as exact `(fid, source, normalized provider destination)` entries. A grant is required and an opt-out wins. Existing destination, credential and text-only rules stay in Settings and the provider configuration. No consent or credentials are copied into SQLite. Settings stay unchanged during migration and database rollback. Local access depends on verified scope and available local records. External access still requires the authorized Ask path, with private notes filtered before provider use and objective-private exchanges excluded from replay. Proposal acceptance and rejection remain local actions. The migration and reverse export run offline and keep notes, descriptions, constraints and journal identifiers out of logs.

## Migration and recovery

1. **Preflight under exclusive profile ownership.** Run only after explicit owner approval. Stop the objective worker and exclude other profile writers. Check application ID, schema version and integrity. Start with a recovered, closed v1 database in its normal rollback-journal mode. Refuse unknown formats, outstanding sidecars that cannot be safely recovered, unreadable rows or insufficient disk. Never reset a damaged row during import. An absent database is initialized as empty v2 only by the approved implementation.
2. **Preserve the v1 checkpoint.** Create a private same-volume backup of the closed database without replacing any existing backup. Flush it and verify its hash against the recovered source, then independently verify its SQLite identity and integrity. Retain the previous executable and settings as they are. An interrupted backup leaves v1 authoritative and must be verified or recreated before any schema write.
3. **Convert in one immediate transaction.** Recheck application ID and version inside the transaction. Create the four tables, decode each bounded v1 payload with the current reader and validation, and insert its exact scope, revision and records using stable keys. A duplicate or constraint error aborts the entire transaction. Compare the relational projection back into v1 memory for every scope, including exact keys, revisions, high-water values, ordered records, optional values, references and provenance. Compare canonical typed content and counts, and run foreign-key and integrity checks. Drop the v1 table and set `user_version=2` in the same transaction only after equivalence succeeds. Commit once.
4. **Reopen and verify.** Check format and integrity again before releasing the worker, and verify the v2 projection against the retained backup before accepting new writes. A valid v2 file is never imported twice. The format marker commits with the rows and v1 table retirement, so a retry either migrates intact v1 or opens verified v2. If a post-commit verification or I/O check fails, keep both copies, block writes, and report the failure. Leave the profile in a recoverable state with no automatic destructive repair.

### Rollback

Before any v2 domain writes, restore the verified v1 checkpoint with both binaries stopped. Preserve the v2 file separately and place a verified v1 copy at the original objective database path. After v2 writes, require a lossless reverse export before rolling back. Export the full locked v2 snapshot into a fresh v1 file through the existing serializer and v1 validation, preserving the latest revisions, high-water values, active pointers and all edits. Verify round-trip equivalence, integrity, application ID and version before replacing the active file. Retain the original backup and the current v2 source.

For either swap, stage and verify the replacement on the same volume and keep the application stopped until the canonical path points to the verified rollback database. If interrupted, finish or reverse the swap using the retained files before launching either binary. The old binary already refuses v2. It must only be launched against the verified v1 file. If reverse export cannot be verified, stop and keep v2 authoritative. Restoring the earlier checkpoint would discard later edits and requires separate explicit owner approval. Neither rollback path reverts current sharing settings.

## Disk and implementation gates

The current v1 limits are 128 scopes and 1 MiB serialized memory per scope, at most 128 MiB of logical payload plus SQLite file overhead. The physical file, backup, rollback journal and sidecars can differ from that payload. Before implementing a preflight estimate, measure peak usage on the largest supported synthetic database, including sparse or previously expanded files. Budget on the actual profile and staging volumes for the existing source, a full verified backup, new relational pages and indexes, worst-case rollback journal plus transient SQLite files, optional reverse-export staging, and a conservative free-space reserve. Use the measured upper bounds plus margin, account for any separate temporary volume, and refuse writes when the reserve is unavailable. Include the executable rollback copy if one still needs to be made. Keep both database formats recoverable without cleanup or relocation during the acceptance window.

After owner approval, implement in this order:

1. Implement the schema and read/write mapping behind the existing objective worker. Verify complete synthetic round trips, current command and revision behavior, private-note filtering, source and commander isolation, and local availability with external sharing off.
2. Implement migration and reverse export using disposable profiles. Test an empty store, every tagged variant, reused scope-local IDs across two commanders and two sources, zero versus absent progress, a missing observation timestamp, tied history timestamps, an accepted and a rejected proposal, both note sharing values, and maximum supported IDs and counts. For example, two synthetic scopes can each own objective ID 1 while only one has an active objective with a recorded zero.
3. Inject corruption, unknown versions, stale revisions, duplicate keys, insufficient space, and interruption before commit and after commit before activation. Require exact typed equality for every scoped record, no duplicate re-import, no changes to consent or the galaxy database, and no published partial snapshot. Verify both rollback paths using an old binary against synthetic profiles, including a post-migration edit preserved by reverse export. Record measured disk peaks and recovery results.
4. Seek owner acceptance of the verified migration and rollback before any real-profile activation. A failed equivalence, privacy, interruption, reverse-export or capacity check blocks activation.

Design basis: [memory types and validation](../crates/nexus-app/src/objectives.rs), [v1 SQLite store](../crates/nexus-app/src/objectives/store.rs), [scope and worker](../crates/nexus-app/src/objectives/service.rs), [Ask retrieval](../crates/nexus-app/src/objectives/ask.rs), [sharing settings](../crates/nexus-app/src/settings.rs), and [existing SQLite schema handling](../crates/nexus-galaxy/src/schema.rs).
