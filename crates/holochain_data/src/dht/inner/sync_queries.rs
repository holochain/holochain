//! K2 op-store reads that span the
//! `Action`/`Entry`/`ChainOp`/`Warrant`/`WarrantOp` tables.
//!
//! These are the cross-table queries Kitsune2's `OpStore` trait expects.
//! Each `async fn` is generic over `sqlx::Executor` so it can run against a
//! pool (`DbRead`/`DbWrite`) or a transaction (`TxRead`/`TxWrite`).
//!
//! Reads that *serve* ops to peers (time-slice, ids-since, ops-for-wire,
//! earliest-timestamp) filter `ChainOp.locally_validated = 1` so network-
//! cached ops are never gossiped. Warrants need no such filter: they always
//! route through `LimboWarrantOp` validation before being promoted to
//! `WarrantOp`, so every warrant joined against `WarrantOp` is locally
//! validated by construction.
//!
//! The op-discovery reads (`op_hashes_in_time_slice`, `op_ids_since_time_batch`),
//! the by-hash content read (`get_chain_ops_for_wire`), and the earliest-data
//! boundary (`earliest_authored_timestamp_in_arc`) additionally exclude
//! `CreateEntry` ops (`op_type = 2`) whose action carries a private entry
//! (`Action.private_entry = 1`), matching [`super::chain_op_publish::get_ops_to_publish`].
//! A private `CreateEntry` op is produced and stored locally so its author can
//! validate their own entry, but it must never be advertised or served to
//! peers: `check_entry_visibility` in `holochain`'s sys-validation rejects any
//! `CreateEntry` op whose action declares a private entry as
//! `PrivateEntryLeaked`, so a peer that received one anyway could never
//! converge on it — leaving it permanently unreconciled between the author's
//! slice hash and every peer's.
//!
//! `check_op_hashes_present` is the exception: it answers "do we already
//! hold this op in a form that doesn't need re-delivery?" so the fetch logic
//! never re-requests ops that are already in the validation pipeline. It
//! matches `LimboChainOp` (awaiting validation) and `ChainOp` with
//! `locally_validated = 1` (integrated), but *not* cache-mirrored ops
//! (`locally_validated = 0`), which still rely on gossip to re-deliver them
//! into validation.
//!
//! `count_integrated_ops` counts every integrated op (`ChainOp` +
//! `WarrantOp`) to report the total observed DHT size.
//!
//! The two time-partition reads (op-hash and earliest-timestamp) express the
//! arc as up to two inclusive location ranges — a wrapping arc (`start > end`)
//! is `[start, u32::MAX]` plus `[0, end]` — and read them through
//! `ChainOp_storage_center_loc`. For a non-wrapping arc the second range is
//! empty, so one statement serves every arc shape and the plan is indexed
//! regardless of the bound values.

use crate::models::dht::{
    DumpChainOpRow, DumpOpCursorRow, DumpOpPage, DumpOpRow, DumpOpState, DumpOpWireRow,
    K2ChainOpForWireRow, K2OpHashRow, K2OpIdSinceRow, K2OpPresentRow, K2WarrantForWireRow,
    OpTimingRow, OpTimingsPage,
};
#[cfg(any(test, feature = "inspection"))]
use holo_hash::AnyLinkableHash;
use holo_hash::{AgentPubKey, DhtOpHash};
use sqlx::{Executor, QueryBuilder, Sqlite, SqliteConnection};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// The most times a by-hash read binds each hash in one statement.
///
/// [`check_op_hashes_present`] binds each hash once for each of the 3 tables
/// it reads. The other by-hash reads bind each hash once.
const BINDS_PER_HASH: usize = 3;

/// The bound-parameter cap to assume when the SQLite build does not report
/// one: the default of SQLite builds older than 3.32.
const FALLBACK_BOUND_PARAMETER_CAP: usize = 999;

/// The most parameters one statement binds, as compiled into this SQLite
/// build (`SQLITE_MAX_VARIABLE_NUMBER`), or `None` if the build does not
/// report it.
///
/// The bundled build defaults to 32,766, and a build can set another value.
async fn read_bound_parameter_cap(conn: &mut SqliteConnection) -> sqlx::Result<Option<usize>> {
    let options: Vec<String> = sqlx::query_scalar("PRAGMA compile_options")
        .fetch_all(conn)
        .await?;
    Ok(options
        .iter()
        .find_map(|option| option.strip_prefix("MAX_VARIABLE_NUMBER="))
        .and_then(|cap| cap.parse().ok()))
}

/// The most op hashes a by-hash read binds into one statement.
///
/// A peer chooses how many op ids it offers or requests in one message, so
/// the by-hash reads run one statement per chunk of this many hashes. The
/// chunk is sized from the SQLite build's own bound-parameter cap, which is
/// the same for every connection and is therefore read once per process.
async fn hashes_per_statement(conn: &mut SqliteConnection) -> sqlx::Result<usize> {
    static BOUND_PARAMETER_CAP: OnceLock<usize> = OnceLock::new();
    let cap = match BOUND_PARAMETER_CAP.get() {
        Some(cap) => *cap,
        None => {
            let cap = read_bound_parameter_cap(conn)
                .await?
                .unwrap_or(FALLBACK_BOUND_PARAMETER_CAP);
            *BOUND_PARAMETER_CAP.get_or_init(|| cap)
        }
    };
    hashes_per_statement_for_cap(cap)
}

/// The number of hashes that fit in one statement under a bound-parameter cap
/// of `cap`.
///
/// Returns an error if the cap leaves no room for a single hash, because no
/// by-hash read can run on such a build.
fn hashes_per_statement_for_cap(cap: usize) -> sqlx::Result<usize> {
    match cap / BINDS_PER_HASH {
        0 => Err(sqlx::Error::Protocol(format!(
            "SQLite binds at most {cap} parameters per statement, but a by-hash read needs at least {BINDS_PER_HASH}"
        ))),
        hashes => Ok(hashes),
    }
}

/// De-duplicate `hashes`, keeping first-seen order.
///
/// An `IN (...)` list ignores repeats, but a repeat that lands in a second
/// chunk would return its row a second time.
fn unique_hashes(hashes: &[Vec<u8>]) -> Vec<&Vec<u8>> {
    let mut seen = HashSet::with_capacity(hashes.len());
    hashes.iter().filter(|h| seen.insert(*h)).collect()
}

/// Inclusive `[storage_start_loc, storage_end_loc]` arc bounds.
#[derive(Debug, Clone, Copy)]
pub struct ArcBounds {
    /// Inclusive lower bound on `storage_center_loc`.
    pub start: u32,
    /// Inclusive upper bound on `storage_center_loc`.
    pub end: u32,
}

impl ArcBounds {
    fn start_i64(self) -> i64 {
        self.start as i64
    }
    fn end_i64(self) -> i64 {
        self.end as i64
    }
    /// The arc as up to two inclusive location ranges, for binding into a
    /// `(loc >= ? AND loc <= ?) OR (loc >= ? AND loc <= ?)` predicate.
    ///
    /// A non-wrapping arc is its own range followed by an empty one
    /// (`1..=0`, which cannot match a location); a wrapping arc is
    /// `[start, u32::MAX]` plus `[0, end]`. Binding both shapes the same way
    /// keeps one statement valid for every arc.
    fn ranges(self) -> [(i64, i64); 2] {
        if self.start <= self.end {
            [(self.start_i64(), self.end_i64()), (1, 0)]
        } else {
            [(self.start_i64(), u32::MAX as i64), (0, self.end_i64())]
        }
    }
}

/// Time-slice read over an arc, expressed as two inclusive location ranges
/// (the second is empty for a non-wrapping arc, see [`ArcBounds::ranges`]).
/// The chain-op branch reads through `ChainOp_storage_center_loc`; the warrant
/// branch scans `WarrantOp`, which is small enough to make an index not worth
/// maintaining.
const OP_HASHES_IN_TIME_SLICE_SQL: &str = "
    SELECT op_hash AS hash, basis_hash, serialized_size, sort_ts FROM (
        SELECT
            ChainOp.hash AS op_hash,
            ChainOp.basis_hash AS basis_hash,
            ChainOp.serialized_size AS serialized_size,
            Action.timestamp AS sort_ts
        FROM ChainOp
        JOIN Action ON ChainOp.action_hash = Action.hash
        WHERE
            (
                (ChainOp.storage_center_loc >= ?
                        AND ChainOp.storage_center_loc <= ?)
                OR
                (ChainOp.storage_center_loc >= ?
                        AND ChainOp.storage_center_loc <= ?)
            )
            AND Action.timestamp >= ?
            AND Action.timestamp <  ?
            AND ChainOp.locally_validated = 1
            AND (ChainOp.op_type != 2 OR Action.private_entry = 0)
        UNION ALL
        SELECT
            Warrant.hash AS op_hash,
            Warrant.warrantee AS basis_hash,
            WarrantOp.serialized_size AS serialized_size,
            Warrant.timestamp AS sort_ts
        FROM Warrant
        JOIN WarrantOp ON WarrantOp.hash = Warrant.hash
        WHERE
            (
                (WarrantOp.storage_center_loc >= ?
                        AND WarrantOp.storage_center_loc <= ?)
                OR
                (WarrantOp.storage_center_loc >= ?
                        AND WarrantOp.storage_center_loc <= ?)
            )
            AND Warrant.timestamp >= ?
            AND Warrant.timestamp <  ?
    )
    ORDER BY sort_ts ASC
";

/// Return `(hash, basis, size)` for every integrated, locally-validated op
/// whose authored timestamp falls in `[t_start_micros, t_end_micros)`.
///
/// "Authored timestamp" comes from `Action.timestamp` for chain ops and
/// `Warrant.timestamp` for warrants. Results are ordered by authored
/// timestamp ascending.
pub(crate) async fn op_hashes_in_time_slice<'e, E>(
    executor: E,
    arc: ArcBounds,
    t_start_micros: i64,
    t_end_micros: i64,
) -> sqlx::Result<Vec<K2OpHashRow>>
where
    E: Executor<'e, Database = Sqlite>,
{
    let [(s0, e0), (s1, e1)] = arc.ranges();
    sqlx::query_as::<_, K2OpHashRow>(OP_HASHES_IN_TIME_SLICE_SQL)
        // chain-op branch
        .bind(s0)
        .bind(e0)
        .bind(s1)
        .bind(e1)
        .bind(t_start_micros)
        .bind(t_end_micros)
        // warrant branch
        .bind(s0)
        .bind(e0)
        .bind(s1)
        .bind(e1)
        .bind(t_start_micros)
        .bind(t_end_micros)
        .fetch_all(executor)
        .await
}

/// Return up to `limit` ops with `when_integrated >= t_min_micros` in
/// integration-time order. Used by the K2 gossip "since" cursor.
pub(crate) async fn op_ids_since_time_batch<'e, E>(
    executor: E,
    arc: ArcBounds,
    t_min_micros: i64,
    limit: u32,
) -> sqlx::Result<Vec<K2OpIdSinceRow>>
where
    E: Executor<'e, Database = Sqlite>,
{
    let sql = "
        SELECT op_hash AS hash, basis_hash, when_integrated, serialized_size FROM (
            SELECT
                ChainOp.hash AS op_hash,
                ChainOp.basis_hash AS basis_hash,
                ChainOp.when_integrated AS when_integrated,
                ChainOp.serialized_size AS serialized_size
            FROM ChainOp
            JOIN Action ON ChainOp.action_hash = Action.hash
            WHERE
                (
                    (? <= ? AND ChainOp.storage_center_loc >= ?
                            AND ChainOp.storage_center_loc <= ?)
                    OR
                    (? >  ? AND (ChainOp.storage_center_loc <= ?
                              OR ChainOp.storage_center_loc >= ?))
                )
                AND ChainOp.when_integrated >= ?
                AND ChainOp.locally_validated = 1
                AND (ChainOp.op_type != 2 OR Action.private_entry = 0)
            UNION ALL
            SELECT
                Warrant.hash AS op_hash,
                Warrant.warrantee AS basis_hash,
                WarrantOp.when_integrated AS when_integrated,
                WarrantOp.serialized_size AS serialized_size
            FROM Warrant
            JOIN WarrantOp ON WarrantOp.hash = Warrant.hash
            WHERE
                (
                    (? <= ? AND WarrantOp.storage_center_loc >= ?
                            AND WarrantOp.storage_center_loc <= ?)
                    OR
                    (? >  ? AND (WarrantOp.storage_center_loc <= ?
                              OR WarrantOp.storage_center_loc >= ?))
                )
                AND WarrantOp.when_integrated >= ?
        )
        ORDER BY when_integrated ASC
        LIMIT ?
    ";

    let s = arc.start_i64();
    let e = arc.end_i64();
    sqlx::query_as::<_, K2OpIdSinceRow>(sql)
        // chain-op branch
        .bind(s)
        .bind(e)
        .bind(s)
        .bind(e)
        .bind(s)
        .bind(e)
        .bind(e)
        .bind(s)
        .bind(t_min_micros)
        // warrant branch
        .bind(s)
        .bind(e)
        .bind(s)
        .bind(e)
        .bind(s)
        .bind(e)
        .bind(e)
        .bind(s)
        .bind(t_min_micros)
        .bind(limit as i64)
        .fetch_all(executor)
        .await
}

/// Return the subset of `hashes` we already hold in a way that does not need
/// re-delivery, with their basis hashes — used to decide which ops still
/// need fetching from peers.
///
/// "Hold" means a chain op that is either awaiting validation in
/// `LimboChainOp` or already integrated by us (`ChainOp` with
/// `locally_validated = 1`), or a warrant whose content row exists in
/// `Warrant` (which by invariant implies a `LimboWarrantOp` or `WarrantOp`
/// row, both of which route through validation).
///
/// Cache-mirrored ops (`ChainOp` with `locally_validated = 0`) are
/// deliberately *excluded*: their content is held only to serve reads, they
/// never entered the validation pipeline, and the only way they reach it is
/// to be re-delivered by gossip. Reporting them as present would suppress
/// that re-delivery and they would never integrate.
///
/// `hashes` may be any length: the check runs one statement per
/// [`hashes_per_statement`] hashes. Each statement sees its own snapshot, and
/// each hash is checked in exactly one of them.
pub(crate) async fn check_op_hashes_present(
    executor: &mut SqliteConnection,
    hashes: &[Vec<u8>],
) -> sqlx::Result<Vec<K2OpPresentRow>> {
    let mut present = Vec::new();
    let chunk_len = hashes_per_statement(executor).await?;
    for chunk in unique_hashes(hashes).chunks(chunk_len) {
        // sqlx doesn't expand `IN (...)` for blob slices directly, so build the
        // UNION across the limbo + locally-validated chain-op tables and the
        // shared warrant content table, binding each hash list in turn.
        let mut qb: QueryBuilder<Sqlite> =
            QueryBuilder::new("SELECT hash, basis_hash FROM LimboChainOp WHERE hash IN (");
        {
            let mut sep = qb.separated(", ");
            for h in chunk {
                sep.push_bind(h);
            }
        }
        qb.push(
            ") UNION
             SELECT hash, basis_hash FROM ChainOp WHERE locally_validated = 1 AND hash IN (",
        );
        {
            let mut sep = qb.separated(", ");
            for h in chunk {
                sep.push_bind(h);
            }
        }
        qb.push(
            ") UNION
             SELECT hash, warrantee AS basis_hash FROM Warrant WHERE hash IN (",
        );
        {
            let mut sep = qb.separated(", ");
            for h in chunk {
                sep.push_bind(h);
            }
        }
        qb.push(")");

        present.extend(
            qb.build_query_as::<K2OpPresentRow>()
                .fetch_all(&mut *executor)
                .await?,
        );
    }
    Ok(present)
}

/// Fetch full chain-op rows (joined with `Action` and optional `Entry`) for
/// the given op hashes, filtered to `locally_validated = 1`. A `CreateEntry`
/// op carrying a private entry is excluded even if directly requested by
/// hash — see the module-level doc for why it must never be served.
///
/// `op_hashes` may be any length: the read runs one statement per
/// [`hashes_per_statement`] hashes.
pub(crate) async fn get_chain_ops_for_wire(
    executor: &mut SqliteConnection,
    op_hashes: &[Vec<u8>],
) -> sqlx::Result<Vec<K2ChainOpForWireRow>> {
    let mut rows = Vec::new();
    let chunk_len = hashes_per_statement(executor).await?;
    for chunk in unique_hashes(op_hashes).chunks(chunk_len) {
        let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
            "SELECT
                ChainOp.hash AS op_hash,
                ChainOp.basis_hash AS basis_hash,
                ChainOp.op_type AS op_type,
                Action.hash AS action_hash,
                Action.author AS author,
                Action.timestamp AS timestamp,
                Action.seq AS seq,
                Action.prev_hash AS prev_hash,
                Action.action_data AS action_data,
                Action.signature AS signature,
                Entry.blob AS entry_blob
             FROM ChainOp
             JOIN Action ON ChainOp.action_hash = Action.hash
             LEFT JOIN Entry ON Action.entry_hash = Entry.hash
             WHERE ChainOp.locally_validated = 1
               AND (ChainOp.op_type != 2 OR Action.private_entry = 0)
               AND ChainOp.hash IN (",
        );
        {
            let mut sep = qb.separated(", ");
            for h in chunk {
                sep.push_bind(h);
            }
        }
        qb.push(")");

        rows.extend(
            qb.build_query_as::<K2ChainOpForWireRow>()
                .fetch_all(&mut *executor)
                .await?,
        );
    }
    Ok(rows)
}

/// Fetch integrated warrant content for transport, including rejected warrants.
///
/// Discovery advertises both validation outcomes. Receivers must validate the
/// signed content independently; the sender's validation status is not sent.
///
/// `op_hashes` may be any length: the read runs one statement per
/// [`hashes_per_statement`] hashes.
pub(crate) async fn get_warrants_for_wire(
    executor: &mut SqliteConnection,
    op_hashes: &[Vec<u8>],
) -> sqlx::Result<Vec<K2WarrantForWireRow>> {
    let mut rows = Vec::new();
    let chunk_len = hashes_per_statement(executor).await?;
    for chunk in unique_hashes(op_hashes).chunks(chunk_len) {
        let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
            "SELECT Warrant.hash, Warrant.author, Warrant.timestamp,
                    Warrant.warrantee, Warrant.proof, Warrant.signature
             FROM Warrant
             JOIN WarrantOp ON WarrantOp.hash = Warrant.hash
             WHERE Warrant.hash IN (",
        );
        {
            let mut sep = qb.separated(", ");
            for h in chunk {
                sep.push_bind(h);
            }
        }
        qb.push(")");

        rows.extend(
            qb.build_query_as::<K2WarrantForWireRow>()
                .fetch_all(&mut *executor)
                .await?,
        );
    }
    Ok(rows)
}

/// Integrated chain-op rows for the integration dump, joined with `Action` and
/// optional `Entry` for full wire reconstruction. Ordered by
/// `(when_integrated, hash)` and, when `after` is given, starting strictly after
/// that cursor — so repeated dumps page forward through newly integrated ops.
/// Passing `after = None` returns every integrated op (the dump's first page,
/// and how the consistency harness reads the full set). Reconstruct each row
/// with `build_chain_dht_op`.
pub(crate) async fn integrated_chain_ops_for_dump<'e, E>(
    executor: E,
    after: Option<(i64, &[u8])>,
    limit: Option<u32>,
) -> sqlx::Result<Vec<DumpChainOpRow>>
where
    E: Executor<'e, Database = Sqlite>,
{
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT
            ChainOp.hash AS op_hash,
            ChainOp.basis_hash AS basis_hash,
            ChainOp.op_type AS op_type,
            ChainOp.when_integrated AS when_integrated,
            Action.hash AS action_hash,
            Action.author AS author,
            Action.timestamp AS timestamp,
            Action.seq AS seq,
            Action.prev_hash AS prev_hash,
            Action.action_data AS action_data,
            Action.signature AS signature,
            Entry.blob AS entry_blob
         FROM ChainOp
         JOIN Action ON ChainOp.action_hash = Action.hash
         LEFT JOIN Entry ON Action.entry_hash = Entry.hash
         WHERE ChainOp.locally_validated = 1",
    );
    if let Some((when_integrated, hash)) = after {
        qb.push(" AND (ChainOp.when_integrated > ");
        qb.push_bind(when_integrated);
        qb.push(" OR (ChainOp.when_integrated = ");
        qb.push_bind(when_integrated);
        qb.push(" AND ChainOp.hash > ");
        qb.push_bind(hash);
        qb.push("))");
    }
    qb.push(" ORDER BY ChainOp.when_integrated ASC, ChainOp.hash ASC");
    if let Some(limit) = limit {
        qb.push(" LIMIT ");
        qb.push_bind(i64::from(limit));
    }
    qb.build_query_as::<DumpChainOpRow>()
        .fetch_all(executor)
        .await
}

/// Fetch the chain-op rows that `author` has authored and shares with the
/// DHT, joined for full wire reconstruction. Same columns as
/// [`all_integrated_chain_ops_for_wire`] but scoped to a single author and
/// with the private-entry filter applied: `CreateEntry` ops (`op_type = 2`)
/// carrying a private entry are excluded so private entries never leak into
/// the published set. Ordered by `ChainOp.hash` for a stable result.
pub(crate) async fn ops_to_publish_for_wire<'e, E>(
    executor: E,
    author: &AgentPubKey,
) -> sqlx::Result<Vec<K2ChainOpForWireRow>>
where
    E: Executor<'e, Database = Sqlite>,
{
    sqlx::query_as::<_, K2ChainOpForWireRow>(
        "SELECT
            ChainOp.hash AS op_hash,
            ChainOp.basis_hash AS basis_hash,
            ChainOp.op_type AS op_type,
            Action.hash AS action_hash,
            Action.author AS author,
            Action.timestamp AS timestamp,
            Action.seq AS seq,
            Action.prev_hash AS prev_hash,
            Action.action_data AS action_data,
            Action.signature AS signature,
            Entry.blob AS entry_blob
         FROM ChainOp
         JOIN Action ON ChainOp.action_hash = Action.hash
         LEFT JOIN Entry ON Action.entry_hash = Entry.hash
         WHERE ChainOp.locally_validated = 1
           AND Action.author = ?
           AND (ChainOp.op_type != 2 OR Action.private_entry = 0)
         ORDER BY ChainOp.hash ASC",
    )
    .bind(author.get_raw_36())
    .fetch_all(executor)
    .await
}

/// Fetch limbo chain-op rows for full wire reconstruction, joined with
/// `Action` and optional `Entry`. Same columns as [`get_chain_ops_for_wire`]
/// but sourced from `LimboChainOp`. When `ready` is true only rows matching
/// [`LIMBO_CHAIN_OP_READY_PRED`] are returned (integration-limbo); when false
/// only the complement is returned (validation-limbo). Ordered by
/// `LimboChainOp.hash` for a stable result (`LimboChainOp` is `WITHOUT
/// ROWID`).
pub(crate) async fn limbo_chain_ops_for_dump<'e, E>(
    executor: E,
    ready: bool,
) -> sqlx::Result<Vec<K2ChainOpForWireRow>>
where
    E: Executor<'e, Database = Sqlite>,
{
    let predicate = if ready {
        LIMBO_CHAIN_OP_READY_PRED.to_string()
    } else {
        limbo_chain_op_not_ready_pred()
    };
    let sql = format!(
        "SELECT
            LimboChainOp.hash AS op_hash,
            LimboChainOp.basis_hash AS basis_hash,
            LimboChainOp.op_type AS op_type,
            Action.hash AS action_hash,
            Action.author AS author,
            Action.timestamp AS timestamp,
            Action.seq AS seq,
            Action.prev_hash AS prev_hash,
            Action.action_data AS action_data,
            Action.signature AS signature,
            Entry.blob AS entry_blob
         FROM LimboChainOp
         JOIN Action ON LimboChainOp.action_hash = Action.hash
         LEFT JOIN Entry ON Action.entry_hash = Entry.hash
         WHERE {predicate}
         ORDER BY LimboChainOp.hash ASC"
    );
    // SQL is assembled from a compile-time-constant predicate (no user
    // input), so asserting it is safe.
    sqlx::query_as::<_, K2ChainOpForWireRow>(sqlx::AssertSqlSafe(sql))
        .fetch_all(executor)
        .await
}

/// Fetch every integrated warrant row for full wire reconstruction. Same
/// columns as [`get_warrants_for_wire`] but with no hash filter. Ordered by
/// `WarrantOp.hash` for a stable result (`WarrantOp` is `WITHOUT ROWID`).
pub(crate) async fn integrated_warrants_for_dump<'e, E>(
    executor: E,
) -> sqlx::Result<Vec<K2WarrantForWireRow>>
where
    E: Executor<'e, Database = Sqlite>,
{
    sqlx::query_as::<_, K2WarrantForWireRow>(
        "SELECT Warrant.hash, Warrant.author, Warrant.timestamp,
                Warrant.warrantee, Warrant.proof, Warrant.signature
         FROM Warrant
         JOIN WarrantOp ON WarrantOp.hash = Warrant.hash
         ORDER BY WarrantOp.hash ASC",
    )
    .fetch_all(executor)
    .await
}

#[derive(Debug, sqlx::FromRow)]
struct DumpOpKeyRow {
    hash: Vec<u8>,
    when_received: i64,
    state: i64,
    kind: i64,
}

#[derive(Debug, Clone, Copy)]
enum DumpChainTable {
    Integrated,
    Limbo,
}

/// Select and hydrate one globally ordered DHT-op dump page.
///
/// The caller must pass a connection inside a [`TxRead`](crate::TxRead), so
/// selecting lightweight keys and hydrating their wire rows observes one
/// immutable snapshot while workflow transactions promote ops between tables.
pub(crate) async fn dht_ops_page_for_dump(
    conn: &mut sqlx::SqliteConnection,
    after: Option<(i64, &DhtOpHash)>,
    limit: Option<u32>,
) -> sqlx::Result<DumpOpPage> {
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT hash, when_received, state, kind FROM (
            SELECT hash, when_received, 2 AS state, 0 AS kind
            FROM ChainOp WHERE locally_validated = 1
            UNION ALL
            SELECT hash, when_received, 2 AS state, 1 AS kind FROM WarrantOp
            UNION ALL
            SELECT hash, when_received,
                CASE WHEN ",
    );
    qb.push(LIMBO_CHAIN_OP_READY_PRED);
    qb.push(
        " THEN 1 ELSE 0 END AS state,
            0 AS kind
         FROM LimboChainOp
         UNION ALL
         SELECT hash, when_received,
            CASE WHEN sys_validation_status IN (1, 2) THEN 1 ELSE 0 END AS state,
            1 AS kind
         FROM LimboWarrantOp
         ) WHERE 1 = 1",
    );
    if let Some((when_received, hash)) = after {
        qb.push(" AND (when_received > ");
        qb.push_bind(when_received);
        qb.push(" OR (when_received = ");
        qb.push_bind(when_received);
        qb.push(" AND hash > ");
        qb.push_bind(hash.get_raw_36());
        qb.push("))");
    }
    qb.push(" ORDER BY when_received ASC, hash ASC");
    if let Some(limit) = limit {
        qb.push(" LIMIT ");
        qb.push_bind(i64::from(limit));
    }
    let keys = qb
        .build_query_as::<DumpOpKeyRow>()
        .fetch_all(&mut *conn)
        .await?;

    let cursor = keys.last().map(|key| DumpOpCursorRow {
        when_received: key.when_received,
        hash: DhtOpHash::from_raw_36(key.hash.clone()),
    });
    let integrated_chain_hashes = dump_hashes(&keys, Some(2), 0);
    let limbo_chain_hashes = dump_hashes(&keys, None, 0);
    let warrant_hashes = dump_hashes(&keys, None, 1);

    let mut integrated_chain = chain_ops_for_dump_by_hashes(
        &mut *conn,
        DumpChainTable::Integrated,
        &integrated_chain_hashes,
    )
    .await?
    .into_iter()
    .map(|row| (row.op_hash.clone(), row))
    .collect::<HashMap<_, _>>();
    let mut limbo_chain =
        chain_ops_for_dump_by_hashes(&mut *conn, DumpChainTable::Limbo, &limbo_chain_hashes)
            .await?
            .into_iter()
            .map(|row| (row.op_hash.clone(), row))
            .collect::<HashMap<_, _>>();
    let mut warrants = warrants_for_dump_by_hashes(&mut *conn, &warrant_hashes)
        .await?
        .into_iter()
        .map(|row| (row.hash.clone(), row))
        .collect::<HashMap<_, _>>();

    let rows = keys
        .into_iter()
        .filter_map(|key| {
            let state = match key.state {
                0 => DumpOpState::ValidationLimbo,
                1 => DumpOpState::IntegrationLimbo,
                2 => DumpOpState::Integrated,
                _ => return None,
            };
            let wire = match (key.kind, state) {
                (0, DumpOpState::Integrated) => {
                    integrated_chain.remove(&key.hash).map(DumpOpWireRow::Chain)
                }
                (0, _) => limbo_chain.remove(&key.hash).map(DumpOpWireRow::Chain),
                (1, _) => warrants.remove(&key.hash).map(DumpOpWireRow::Warrant),
                _ => None,
            }?;
            Some(DumpOpRow { state, wire })
        })
        .collect();

    Ok(DumpOpPage { rows, cursor })
}

/// Select one globally ordered page of DHT-op lifecycle timings.
///
/// Unions the two limbo tables with the two integrated tables so in-flight and
/// integrated ops share one `(when_received, hash)` ordering and one limit.
/// Unlike [`dht_ops_page_for_dump`] this does not filter out cache-inserted
/// chain ops: `locally_validated = 0` is what explains an op whose integration
/// time equals its received time.
///
/// One op hash can be present in an integrated table and in its limbo
/// counterpart at the same time, so each pair carries a `NOT EXISTS` clause
/// that suppresses the shadowed row and keeps the page at one row per op:
///
/// - `ChainOp` / `LimboChainOp`: the cascade mirrors ops into `ChainOp` with
///   `locally_validated = 0` without deleting anything from limbo, and
///   `op_exists` deliberately ignores those mirrored rows so the op is still
///   delivered into the validation path. The limbo row is the truthful one
///   there — the op is not integrated, its mirrored `when_integrated` is just
///   the cache-write time — so the mirror is dropped. In the reverse case
///   (`locally_validated = 1` alongside a limbo row, which promotion should
///   have deleted) the integrated row is the truthful one and the limbo row is
///   dropped instead.
/// - `WarrantOp` / `LimboWarrantOp`: the cascade re-stages warrants that come
///   back with a get response into limbo unconditionally, so an already
///   integrated warrant can regain a limbo row. A `WarrantOp` row is only ever
///   written by promotion, so it always wins and the limbo row is dropped.
pub(crate) async fn op_timings_page<'e, E>(
    executor: E,
    after: Option<(i64, &DhtOpHash)>,
    limit: Option<u32>,
) -> sqlx::Result<OpTimingsPage>
where
    E: Executor<'e, Database = Sqlite>,
{
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT hash, when_received, when_integrated, abandoned_at,
                validation_status, locally_validated FROM (
            SELECT hash, when_received, when_integrated,
                   NULL AS abandoned_at, validation_status, locally_validated
            FROM ChainOp
            WHERE locally_validated = 1
               OR NOT EXISTS (
                   SELECT 1 FROM LimboChainOp
                   WHERE LimboChainOp.hash = ChainOp.hash
               )
            UNION ALL
            SELECT hash, when_received, when_integrated,
                   NULL AS abandoned_at, validation_status,
                   NULL AS locally_validated
            FROM WarrantOp
            UNION ALL
            SELECT hash, when_received, NULL AS when_integrated, abandoned_at,
                   NULL AS validation_status, NULL AS locally_validated
            FROM LimboChainOp
            WHERE NOT EXISTS (
                SELECT 1 FROM ChainOp
                WHERE ChainOp.hash = LimboChainOp.hash
                  AND ChainOp.locally_validated = 1
            )
            UNION ALL
            SELECT hash, when_received, NULL AS when_integrated, abandoned_at,
                   NULL AS validation_status, NULL AS locally_validated
            FROM LimboWarrantOp
            WHERE NOT EXISTS (
                SELECT 1 FROM WarrantOp
                WHERE WarrantOp.hash = LimboWarrantOp.hash
            )
         ) WHERE 1 = 1",
    );
    if let Some((when_received, hash)) = after {
        qb.push(" AND (when_received > ");
        qb.push_bind(when_received);
        qb.push(" OR (when_received = ");
        qb.push_bind(when_received);
        qb.push(" AND hash > ");
        qb.push_bind(hash.get_raw_36());
        qb.push("))");
    }
    qb.push(" ORDER BY when_received ASC, hash ASC");
    if let Some(limit) = limit {
        qb.push(" LIMIT ");
        qb.push_bind(i64::from(limit));
    }

    let rows = qb
        .build_query_as::<OpTimingRow>()
        .fetch_all(executor)
        .await?;
    let cursor = rows.last().map(|row| DumpOpCursorRow {
        when_received: row.when_received,
        hash: DhtOpHash::from_raw_36(row.hash.clone()),
    });

    Ok(OpTimingsPage { rows, cursor })
}

fn dump_hashes(keys: &[DumpOpKeyRow], state: Option<i64>, kind: i64) -> Vec<Vec<u8>> {
    keys.iter()
        .filter(|key| key.kind == kind && state.is_none_or(|state| key.state == state))
        .map(|key| key.hash.clone())
        .collect()
}

async fn chain_ops_for_dump_by_hashes(
    conn: &mut sqlx::SqliteConnection,
    table: DumpChainTable,
    hashes: &[Vec<u8>],
) -> sqlx::Result<Vec<K2ChainOpForWireRow>> {
    if hashes.is_empty() {
        return Ok(Vec::new());
    }
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT
            op.hash AS op_hash,
            op.basis_hash AS basis_hash,
            op.op_type AS op_type,
            Action.hash AS action_hash,
            Action.author AS author,
            Action.timestamp AS timestamp,
            Action.seq AS seq,
            Action.prev_hash AS prev_hash,
            Action.action_data AS action_data,
            Action.signature AS signature,
            Entry.blob AS entry_blob
         FROM ",
    );
    qb.push(match table {
        DumpChainTable::Integrated => "ChainOp",
        DumpChainTable::Limbo => "LimboChainOp",
    });
    qb.push(
        " AS op
         JOIN Action ON op.action_hash = Action.hash
         LEFT JOIN Entry ON Action.entry_hash = Entry.hash
         WHERE op.hash IN (",
    );
    {
        let mut separated = qb.separated(", ");
        for hash in hashes {
            separated.push_bind(hash);
        }
    }
    qb.push(")");
    qb.build_query_as::<K2ChainOpForWireRow>()
        .fetch_all(conn)
        .await
}

async fn warrants_for_dump_by_hashes(
    conn: &mut sqlx::SqliteConnection,
    hashes: &[Vec<u8>],
) -> sqlx::Result<Vec<K2WarrantForWireRow>> {
    if hashes.is_empty() {
        return Ok(Vec::new());
    }
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT hash, author, timestamp, warrantee, proof, signature
         FROM Warrant WHERE hash IN (",
    );
    {
        let mut separated = qb.separated(", ");
        for hash in hashes {
            separated.push_bind(hash);
        }
    }
    qb.push(")");
    qb.build_query_as::<K2WarrantForWireRow>()
        .fetch_all(conn)
        .await
}

/// Earliest-timestamp read over an arc, expressed as two inclusive location
/// ranges like [`OP_HASHES_IN_TIME_SLICE_SQL`]. The chain-op branch reads
/// through `ChainOp_storage_center_loc`; the warrant branch scans `WarrantOp`.
const EARLIEST_TIMESTAMP_IN_ARC_SQL: &str = "
    SELECT MIN(ts) FROM (
        SELECT Action.timestamp AS ts
        FROM ChainOp
        JOIN Action ON ChainOp.action_hash = Action.hash
        WHERE
            (
                (ChainOp.storage_center_loc >= ?
                        AND ChainOp.storage_center_loc <= ?)
                OR
                (ChainOp.storage_center_loc >= ?
                        AND ChainOp.storage_center_loc <= ?)
            )
            AND ChainOp.locally_validated = 1
            AND (ChainOp.op_type != 2 OR Action.private_entry = 0)
        UNION ALL
        SELECT Warrant.timestamp AS ts
        FROM Warrant
        JOIN WarrantOp ON WarrantOp.hash = Warrant.hash
        WHERE
            (
                (WarrantOp.storage_center_loc >= ?
                        AND WarrantOp.storage_center_loc <= ?)
                OR
                (WarrantOp.storage_center_loc >= ?
                        AND WarrantOp.storage_center_loc <= ?)
            )
    )
";

/// Minimum authored timestamp across both `ChainOp` (joined with `Action`)
/// and integrated warrants (`Warrant` joined with `WarrantOp`), filtered
/// to `arc` and (for chain ops) `locally_validated = 1` with private
/// `CreateEntry` ops excluded so a withheld private op never sets the
/// advertised earliest-data boundary. `None` when no rows match.
pub(crate) async fn earliest_authored_timestamp_in_arc<'e, E>(
    executor: E,
    arc: ArcBounds,
) -> sqlx::Result<Option<i64>>
where
    E: Executor<'e, Database = Sqlite>,
{
    let [(s0, e0), (s1, e1)] = arc.ranges();
    let row: Option<(Option<i64>,)> = sqlx::query_as(EARLIEST_TIMESTAMP_IN_ARC_SQL)
        // chain-op branch
        .bind(s0)
        .bind(e0)
        .bind(s1)
        .bind(e1)
        // warrant branch
        .bind(s0)
        .bind(e0)
        .bind(s1)
        .bind(e1)
        .fetch_optional(executor)
        .await?;
    Ok(row.and_then(|(v,)| v))
}

/// Total count of every integrated op + warrant in this DHT store, with no
/// `locally_validated` filter — the total observed DHT size.
pub(crate) async fn count_integrated_ops<'e, E>(executor: E) -> sqlx::Result<i64>
where
    E: Executor<'e, Database = Sqlite>,
{
    let (n,): (i64,) = sqlx::query_as(
        "SELECT
            (SELECT COUNT(*) FROM ChainOp)
            +
            (SELECT COUNT(*) FROM WarrantOp)",
    )
    .fetch_one(executor)
    .await?;
    Ok(n)
}

/// Predicate matching `LimboChainOp` rows ready for integration. Kept in
/// sync with `limbo_chain_ops_ready_for_integration` (in
/// `inner/limbo_chain_op.rs`): a row is ready once sys-validation rejected it
/// outright, or sys-validation accepted it and app-validation reached a
/// terminal state.
const LIMBO_CHAIN_OP_READY_PRED: &str =
    "sys_validation_status = 2 OR (sys_validation_status = 1 AND app_validation_status IN (1, 2))";

/// Negation of [`LIMBO_CHAIN_OP_READY_PRED`]. The ready predicate evaluates
/// to `NULL` (not `false`) for rows with `sys_validation_status IS NULL`, so
/// a bare `NOT (...)` would silently drop pending ops under SQL's
/// three-valued logic. Wrapping in `COALESCE(..., 0)` forces those rows to
/// count as not-ready, which is what "still in validation" means.
fn limbo_chain_op_not_ready_pred() -> String {
    format!("NOT COALESCE(({LIMBO_CHAIN_OP_READY_PRED}), 0)")
}

/// `(validation_limbo, integration_limbo, integrated)` counts across the
/// limbo + integrated tables.
///
/// - `integrated` = locally-validated `ChainOp` rows (GET-cached ops with
///   `locally_validated = 0` are excluded) plus all `WarrantOp` rows.
/// - `integration_limbo` = limbo ops ready for integration: `LimboChainOp`
///   rows matching [`LIMBO_CHAIN_OP_READY_PRED`] plus `LimboWarrantOp` rows
///   with a terminal `sys_validation_status` (1 or 2).
/// - `validation_limbo` = limbo ops not yet ready: the complement of the
///   above within each limbo table.
pub(crate) async fn limbo_state_counts<'e, E>(executor: E) -> sqlx::Result<(i64, i64, i64)>
where
    E: Executor<'e, Database = Sqlite>,
{
    let sql = format!(
        "SELECT
            (
                (SELECT COUNT(*) FROM LimboChainOp WHERE {not_ready})
                +
                (SELECT COUNT(*) FROM LimboWarrantOp WHERE sys_validation_status IS NULL)
            ) AS validation_limbo,
            (
                (SELECT COUNT(*) FROM LimboChainOp WHERE {ready})
                +
                (SELECT COUNT(*) FROM LimboWarrantOp WHERE sys_validation_status IN (1, 2))
            ) AS integration_limbo,
            (
                (SELECT COUNT(*) FROM ChainOp WHERE locally_validated = 1)
                +
                (SELECT COUNT(*) FROM WarrantOp)
            ) AS integrated",
        ready = LIMBO_CHAIN_OP_READY_PRED,
        not_ready = limbo_chain_op_not_ready_pred(),
    );
    // SQL is assembled from a compile-time-constant predicate (no user
    // input), so asserting it is safe.
    let counts: (i64, i64, i64) = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_one(executor)
        .await?;
    Ok(counts)
}

/// Count of integrated, locally-validated `ChainOp` rows that passed validation
/// (`validation_status = 1`). GET-cached copies (`locally_validated = 0`) and
/// rejected ops are excluded.
#[cfg(any(test, feature = "inspection"))]
pub(crate) async fn count_valid_integrated_ops<'e, E>(executor: E) -> sqlx::Result<i64>
where
    E: Executor<'e, Database = Sqlite>,
{
    let (n,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM ChainOp WHERE locally_validated = 1 AND validation_status = 1",
    )
    .fetch_one(executor)
    .await?;
    Ok(n)
}

/// Count of `LimboChainOp` rows that have passed both sys- and app-validation
/// (`sys_validation_status = 1 AND app_validation_status = 1`) but are not yet
/// integrated.
#[cfg(any(test, feature = "inspection"))]
pub(crate) async fn count_valid_not_integrated_ops<'e, E>(executor: E) -> sqlx::Result<i64>
where
    E: Executor<'e, Database = Sqlite>,
{
    let (n,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM LimboChainOp \
         WHERE sys_validation_status = 1 AND app_validation_status = 1",
    )
    .fetch_one(executor)
    .await?;
    Ok(n)
}

/// Count of not-yet-integrated `LimboChainOp` rows authored by `author`.
#[cfg(any(test, feature = "inspection"))]
pub(crate) async fn count_pending_ops_for_author<'e, E>(
    executor: E,
    author: &AgentPubKey,
) -> sqlx::Result<i64>
where
    E: Executor<'e, Database = Sqlite>,
{
    let (n,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM LimboChainOp \
         JOIN Action ON Action.hash = LimboChainOp.action_hash \
         WHERE Action.author = ?",
    )
    .bind(author.get_raw_36())
    .fetch_one(executor)
    .await?;
    Ok(n)
}

/// Hashes of integrated, locally-validated chain ops that were rejected.
/// GET-cached copies (`locally_validated = 0`) are excluded. Ordered by hash
/// for a stable result.
#[cfg(any(test, feature = "inspection"))]
pub(crate) async fn rejected_integrated_op_hashes<'e, E>(executor: E) -> sqlx::Result<Vec<Vec<u8>>>
where
    E: Executor<'e, Database = Sqlite>,
{
    let rows: Vec<(Vec<u8>,)> = sqlx::query_as(
        "SELECT hash FROM ChainOp \
         WHERE locally_validated = 1 AND validation_status = 2 \
         ORDER BY hash",
    )
    .fetch_all(executor)
    .await?;
    Ok(rows.into_iter().map(|(h,)| h).collect())
}

/// Total count of every op held in this DHT store: integrated `ChainOp` and
/// `WarrantOp` plus their limbo counterparts.
#[cfg(any(test, feature = "inspection"))]
pub(crate) async fn count_all_ops<'e, E>(executor: E) -> sqlx::Result<i64>
where
    E: Executor<'e, Database = Sqlite>,
{
    let (n,): (i64,) = sqlx::query_as(
        "SELECT
            (SELECT COUNT(*) FROM ChainOp)
            + (SELECT COUNT(*) FROM LimboChainOp)
            + (SELECT COUNT(*) FROM WarrantOp)
            + (SELECT COUNT(*) FROM LimboWarrantOp)",
    )
    .fetch_one(executor)
    .await?;
    Ok(n)
}

/// Whether the integrated chain op `op_hash` is flagged as requiring a
/// validation receipt. Returns `false` when the op is not an integrated
/// chain op.
#[cfg(any(test, feature = "inspection"))]
pub(crate) async fn op_requires_receipt<'e, E>(
    executor: E,
    op_hash: &DhtOpHash,
) -> sqlx::Result<bool>
where
    E: Executor<'e, Database = Sqlite>,
{
    let row: Option<(bool,)> = sqlx::query_as("SELECT require_receipt FROM ChainOp WHERE hash = ?")
        .bind(op_hash.get_raw_36())
        .fetch_optional(executor)
        .await?;
    Ok(row.map(|(b,)| b).unwrap_or(false))
}

/// Whether `op_hash` is present in the limbo (not-yet-integrated) chain ops.
#[cfg(any(test, feature = "inspection"))]
pub(crate) async fn limbo_op_exists<'e, E>(executor: E, op_hash: &DhtOpHash) -> sqlx::Result<bool>
where
    E: Executor<'e, Database = Sqlite>,
{
    let (b,): (bool,) = sqlx::query_as("SELECT EXISTS(SELECT 1 FROM LimboChainOp WHERE hash = ?)")
        .bind(op_hash.get_raw_36())
        .fetch_one(executor)
        .await?;
    Ok(b)
}

/// Hashes of limbo chain ops flagged as requiring a validation receipt.
/// Ordered by hash for a stable result.
#[cfg(any(test, feature = "inspection"))]
pub(crate) async fn limbo_op_hashes_requiring_receipt<'e, E>(
    executor: E,
) -> sqlx::Result<Vec<Vec<u8>>>
where
    E: Executor<'e, Database = Sqlite>,
{
    let rows: Vec<(Vec<u8>,)> =
        sqlx::query_as("SELECT hash FROM LimboChainOp WHERE require_receipt = 1 ORDER BY hash")
            .fetch_all(executor)
            .await?;
    Ok(rows.into_iter().map(|(h,)| h).collect())
}

/// Hashes of integrated chain ops with the given DHT `basis`. Ordered by hash
/// for a stable result.
#[cfg(any(test, feature = "inspection"))]
pub(crate) async fn get_ops_at_basis<'e, E>(
    executor: E,
    basis: &AnyLinkableHash,
) -> sqlx::Result<Vec<Vec<u8>>>
where
    E: Executor<'e, Database = Sqlite>,
{
    let rows: Vec<(Vec<u8>,)> = sqlx::query_as(
        "SELECT hash FROM ChainOp WHERE basis_hash = ? AND locally_validated = 1 ORDER BY hash",
    )
    .bind(basis.get_raw_36())
    .fetch_all(executor)
    .await?;
    Ok(rows.into_iter().map(|(h,)| h).collect())
}

/// Count of rows in the public `Entry` table (private entries live in
/// `PrivateEntry` and are not counted here).
#[cfg(any(test, feature = "inspection"))]
pub(crate) async fn count_entries<'e, E>(executor: E) -> sqlx::Result<i64>
where
    E: Executor<'e, Database = Sqlite>,
{
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM Entry")
        .fetch_one(executor)
        .await?;
    Ok(n)
}

/// Count of public `Entry` rows whose action carries a private entry. This is
/// always zero: private entries are stored only in `PrivateEntry`, never in the
/// shared `Entry` table.
#[cfg(any(test, feature = "inspection"))]
pub(crate) async fn count_private_entries_in_public_table<'e, E>(executor: E) -> sqlx::Result<i64>
where
    E: Executor<'e, Database = Sqlite>,
{
    let (n,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM Entry \
         JOIN Action ON Action.entry_hash = Entry.hash \
         WHERE Action.private_entry = 1",
    )
    .fetch_one(executor)
    .await?;
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handles::DbWrite;
    use crate::kind::Dht;
    use crate::models::dht::{DumpOpCursorRow, DumpOpRow, DumpOpState, DumpOpWireRow, OpTimingRow};
    use crate::test_open_db;
    use holo_hash::{AgentPubKey, DhtOpHash, DnaHash};
    use sqlx::{Pool, Sqlite};
    use std::sync::Arc;

    /// `ChainOpType::CreateEntry` discriminant.
    const STORE_ENTRY: i64 = 2;
    /// `ChainOpType::CreateRecord` discriminant.
    const STORE_RECORD: i64 = 1;
    /// Author shared by every seeded op so the publish read finds them all.
    const AUTHOR: u8 = 7;

    fn dht_id() -> Dht {
        Dht::new(Arc::new(DnaHash::from_raw_36(vec![0u8; 36])))
    }

    /// Insert one integrated, locally-validated chain op with its action at
    /// storage location 0 so it falls inside a full arc. `op_tag` makes the
    /// op/action/basis hashes unique; `private_entry` is the action's
    /// private-entry flag; `timestamp` is used for both the authored timestamp
    /// and the integration time. Returns the op hash.
    async fn seed_op(
        pool: &Pool<Sqlite>,
        op_tag: u8,
        op_type: i64,
        private_entry: i64,
        timestamp: i64,
    ) -> Vec<u8> {
        seed_op_at(pool, op_tag, op_type, private_entry, timestamp, 0).await
    }

    /// [`seed_op`] at an explicit storage location, for arc-boundary tests.
    async fn seed_op_at(
        pool: &Pool<Sqlite>,
        op_tag: u8,
        op_type: i64,
        private_entry: i64,
        timestamp: i64,
        storage_center_loc: u32,
    ) -> Vec<u8> {
        let op_hash = vec![op_tag; 36];
        let action_hash = vec![op_tag + 10; 36];
        let basis_hash = vec![op_tag + 20; 36];

        sqlx::query(
            "INSERT INTO Action
                (hash, author, seq, prev_hash, timestamp, action_type,
                 action_data, signature, entry_hash, private_entry, record_validity)
             VALUES (?, ?, 0, NULL, ?, 0, ?, ?, NULL, ?, NULL)",
        )
        .bind(&action_hash)
        .bind(vec![AUTHOR; 36])
        .bind(timestamp)
        .bind(vec![0u8]) // dummy ActionData blob; reads under test never decode it
        .bind(vec![0u8]) // dummy signature blob
        .bind(private_entry)
        .execute(pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO ChainOp
                (hash, op_type, action_hash, basis_hash, storage_center_loc,
                 validation_status, locally_validated, require_receipt,
                 when_received, when_integrated, serialized_size)
             VALUES (?, ?, ?, ?, ?, 1, 1, 0, ?, ?, 10)",
        )
        .bind(&op_hash)
        .bind(op_type)
        .bind(&action_hash)
        .bind(&basis_hash)
        .bind(i64::from(storage_center_loc))
        .bind(timestamp)
        .bind(timestamp)
        .execute(pool)
        .await
        .unwrap();

        op_hash
    }

    async fn seed_limbo_chain_op(
        pool: &Pool<Sqlite>,
        op_tag: u8,
        when_received: i64,
        ready: bool,
    ) -> Vec<u8> {
        let op_hash = vec![op_tag; 36];
        let action_hash = vec![op_tag + 100; 36];
        sqlx::query(
            "INSERT INTO Action
                (hash, author, seq, prev_hash, timestamp, action_type,
                 action_data, signature, entry_hash, private_entry, record_validity)
             VALUES (?, ?, 0, NULL, ?, 0, ?, ?, NULL, 0, NULL)",
        )
        .bind(&action_hash)
        .bind(vec![AUTHOR; 36])
        .bind(when_received)
        .bind(vec![0u8])
        .bind(vec![0u8])
        .execute(pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO LimboChainOp
                (hash, op_type, action_hash, basis_hash, storage_center_loc,
                 sys_validation_status, app_validation_status, require_receipt,
                 when_received, serialized_size)
             VALUES (?, ?, ?, ?, 0, ?, ?, 0, ?, 10)",
        )
        .bind(&op_hash)
        .bind(STORE_RECORD)
        .bind(&action_hash)
        .bind(vec![op_tag + 50; 36])
        .bind(ready.then_some(1_i64))
        .bind(ready.then_some(1_i64))
        .bind(when_received)
        .execute(pool)
        .await
        .unwrap();
        op_hash
    }

    async fn seed_warrant_op(
        pool: &Pool<Sqlite>,
        op_tag: u8,
        when_received: i64,
        state: DumpOpState,
    ) -> Vec<u8> {
        seed_warrant_op_at(pool, op_tag, when_received, state, 0).await
    }

    /// [`seed_warrant_op`] at an explicit storage location, for arc-boundary
    /// tests.
    async fn seed_warrant_op_at(
        pool: &Pool<Sqlite>,
        op_tag: u8,
        when_received: i64,
        state: DumpOpState,
        storage_center_loc: u32,
    ) -> Vec<u8> {
        let hash = vec![op_tag; 36];
        sqlx::query(
            "INSERT INTO Warrant
                (hash, author, timestamp, warrantee, proof, signature, reason)
             VALUES (?, ?, ?, ?, ?, ?, NULL)",
        )
        .bind(&hash)
        .bind(vec![AUTHOR; 36])
        .bind(when_received)
        .bind(vec![op_tag + 40; 36])
        .bind(vec![0u8])
        .bind(vec![0u8])
        .execute(pool)
        .await
        .unwrap();
        match state {
            DumpOpState::Integrated => {
                sqlx::query(
                    "INSERT INTO WarrantOp
                        (hash, storage_center_loc, when_received, when_integrated,
                         validation_status, serialized_size)
                     VALUES (?, ?, ?, ?, 1, 10)",
                )
                .bind(&hash)
                .bind(i64::from(storage_center_loc))
                .bind(when_received)
                .bind(when_received + 1_000)
                .execute(pool)
                .await
                .unwrap();
            }
            DumpOpState::ValidationLimbo | DumpOpState::IntegrationLimbo => {
                sqlx::query(
                    "INSERT INTO LimboWarrantOp
                        (hash, storage_center_loc, sys_validation_status,
                         when_received, serialized_size)
                     VALUES (?, ?, ?, ?, 10)",
                )
                .bind(&hash)
                .bind(i64::from(storage_center_loc))
                .bind((state == DumpOpState::IntegrationLimbo).then_some(1_i64))
                .bind(when_received)
                .execute(pool)
                .await
                .unwrap();
            }
        }
        hash
    }

    fn dump_row_hash(row: &DumpOpRow) -> &[u8] {
        match &row.wire {
            DumpOpWireRow::Chain(row) => &row.op_hash,
            DumpOpWireRow::Warrant(row) => &row.hash,
        }
    }

    async fn promote_seeded_limbo_chain_op(db: &DbWrite<Dht>, hash: &[u8]) {
        let mut tx = db.begin().await.unwrap();
        sqlx::query(
            "INSERT INTO ChainOp
                (hash, op_type, action_hash, basis_hash, storage_center_loc,
                 validation_status, locally_validated, require_receipt,
                 when_received, when_integrated, serialized_size)
             SELECT hash, op_type, action_hash, basis_hash, storage_center_loc,
                    1, 1, require_receipt, when_received, 999, serialized_size
             FROM LimboChainOp WHERE hash = ?",
        )
        .bind(hash)
        .execute(tx.conn_mut())
        .await
        .unwrap();
        sqlx::query("DELETE FROM LimboChainOp WHERE hash = ?")
            .bind(hash)
            .execute(tx.conn_mut())
            .await
            .unwrap();
        tx.commit().await.unwrap();
    }

    /// Seed three integrated ops that exercise the private-entry filter:
    /// a public `CreateEntry` (servable), a private `CreateEntry` (must be
    /// withheld — it is authored *earliest*, at timestamp 1000, to also probe
    /// the earliest-timestamp boundary), and a `CreateRecord` carrying a private
    /// entry (servable, since it withholds the entry body). Returns
    /// `(db, public_store_entry, private_store_entry, private_store_record)`.
    async fn seed_filter_fixture() -> (DbWrite<Dht>, Vec<u8>, Vec<u8>, Vec<u8>) {
        let db = test_open_db(dht_id()).await.unwrap();
        let public = seed_op(db.pool(), 1, STORE_ENTRY, 0, 2000).await;
        let private = seed_op(db.pool(), 2, STORE_ENTRY, 1, 1000).await;
        let record = seed_op(db.pool(), 3, STORE_RECORD, 1, 3000).await;
        (db, public, private, record)
    }

    /// Hashes that no table holds, each distinct from the seeded op hashes.
    fn absent_hashes(count: u32) -> Vec<Vec<u8>> {
        (0..count)
            .map(|i| {
                let mut h = vec![0xEEu8; 36];
                h[..4].copy_from_slice(&i.to_be_bytes());
                h
            })
            .collect()
    }

    /// One more hash than a single statement binds in this SQLite build,
    /// all absent from every table.
    async fn more_absent_hashes_than_one_statement_binds(db: &DbWrite<Dht>) -> Vec<Vec<u8>> {
        let mut conn = db.pool().acquire().await.unwrap();
        let cap = read_bound_parameter_cap(&mut conn)
            .await
            .unwrap()
            .expect("the SQLite build reports its bound-parameter cap");
        absent_hashes(u32::try_from(cap).unwrap() + 1)
    }

    #[tokio::test]
    async fn bound_parameter_cap_is_read_from_the_sqlite_build() {
        let db = test_open_db(dht_id()).await.unwrap();
        let mut conn = db.pool().acquire().await.unwrap();

        let cap = read_bound_parameter_cap(&mut conn).await.unwrap();

        // The chunk size must come from the build, not from the fallback.
        let cap = cap.expect("the SQLite build reports its bound-parameter cap");
        assert!(cap >= BINDS_PER_HASH, "cap {cap} leaves no room for a hash");
        assert_eq!(
            hashes_per_statement(&mut conn).await.unwrap(),
            cap / BINDS_PER_HASH
        );
    }

    #[test]
    fn bound_parameter_cap_too_small_for_one_hash_is_an_error() {
        for cap in 0..BINDS_PER_HASH {
            assert!(
                hashes_per_statement_for_cap(cap).is_err(),
                "cap {cap} leaves no room for a hash"
            );
        }
        assert_eq!(hashes_per_statement_for_cap(BINDS_PER_HASH).unwrap(), 1);
    }

    #[tokio::test]
    async fn presence_check_takes_more_hashes_than_one_statement_binds() {
        let db = test_open_db(dht_id()).await.unwrap();
        let integrated = seed_op(db.pool(), 1, STORE_RECORD, 0, 1000).await;
        let limbo = seed_limbo_chain_op(db.pool(), 2, 1000, false).await;
        let warrant = seed_warrant_op(db.pool(), 3, 1000, DumpOpState::Integrated).await;

        // Put one held op in the first chunk, one in a middle chunk and one in
        // the last, partly filled chunk.
        let mut asked = more_absent_hashes_than_one_statement_binds(&db).await;
        asked.insert(7, integrated.clone());
        asked.insert(asked.len() / 2, limbo.clone());
        asked.push(warrant.clone());
        // A repeat in a later chunk must not report its op twice.
        asked.push(integrated.clone());

        let mut held: Vec<Vec<u8>> = db
            .as_ref()
            .check_op_hashes_present(&asked)
            .await
            .expect("a list longer than one statement binds is checked in chunks")
            .into_iter()
            .map(|r| r.hash)
            .collect();
        held.sort();
        let mut expected = vec![integrated, limbo, warrant];
        expected.sort();
        assert_eq!(held, expected);
    }

    #[tokio::test]
    async fn for_wire_reads_take_more_hashes_than_one_statement_binds() {
        let db = test_open_db(dht_id()).await.unwrap();
        let public = seed_op(db.pool(), 1, STORE_ENTRY, 0, 2000).await;
        let private = seed_op(db.pool(), 2, STORE_ENTRY, 1, 1000).await;
        let warrant = seed_warrant_op(db.pool(), 3, 1000, DumpOpState::Integrated).await;

        let mut asked = more_absent_hashes_than_one_statement_binds(&db).await;
        asked.insert(7, public.clone());
        asked.insert(asked.len() / 2, private);
        asked.push(warrant.clone());
        // A repeat in a later chunk must not serve its op twice.
        asked.push(public.clone());

        let chain_ops: Vec<Vec<u8>> = db
            .as_ref()
            .get_chain_ops_for_wire(&asked)
            .await
            .expect("a list longer than one statement binds is read in chunks")
            .into_iter()
            .map(|r| r.op_hash)
            .collect();
        assert_eq!(
            chain_ops,
            vec![public],
            "the private CreateEntry op is withheld in every chunk"
        );

        let warrants: Vec<Vec<u8>> = db
            .as_ref()
            .get_warrants_for_wire(&asked)
            .await
            .expect("a list longer than one statement binds is read in chunks")
            .into_iter()
            .map(|r| r.hash)
            .collect();
        assert_eq!(warrants, vec![warrant]);
    }

    #[tokio::test]
    async fn time_slice_read_withholds_private_store_entry() {
        let (db, public, private, record) = seed_filter_fixture().await;

        let hashes: Vec<Vec<u8>> = db
            .as_ref()
            .op_hashes_in_time_slice(0, u32::MAX, 0, i64::MAX)
            .await
            .unwrap()
            .into_iter()
            .map(|r| r.hash)
            .collect();

        assert!(
            hashes.contains(&public),
            "public CreateEntry must be served"
        );
        assert!(
            hashes.contains(&record),
            "CreateRecord op with a private entry must be served (body withheld)"
        );
        assert!(
            !hashes.contains(&private),
            "private CreateEntry op must never be advertised in a time slice"
        );
    }

    #[tokio::test]
    async fn ids_since_read_withholds_private_store_entry() {
        let (db, public, private, record) = seed_filter_fixture().await;

        let hashes: Vec<Vec<u8>> = db
            .as_ref()
            .op_ids_since_time_batch(0, u32::MAX, 0, 100)
            .await
            .unwrap()
            .into_iter()
            .map(|r| r.hash)
            .collect();

        assert!(
            hashes.contains(&public),
            "public CreateEntry must be served"
        );
        assert!(hashes.contains(&record), "CreateRecord op must be served");
        assert!(
            !hashes.contains(&private),
            "private CreateEntry op must never be advertised in the since cursor"
        );
    }

    #[tokio::test]
    async fn for_wire_read_withholds_private_store_entry_even_when_requested() {
        let (db, public, private, record) = seed_filter_fixture().await;

        // Request all three by hash — the private CreateEntry must still be
        // withheld even though it was named explicitly.
        let requested = vec![public.clone(), private.clone(), record.clone()];
        let hashes: Vec<Vec<u8>> = db
            .as_ref()
            .get_chain_ops_for_wire(&requested)
            .await
            .unwrap()
            .into_iter()
            .map(|r| r.op_hash)
            .collect();

        assert!(
            hashes.contains(&public),
            "public CreateEntry must be served"
        );
        assert!(hashes.contains(&record), "CreateRecord op must be served");
        assert!(
            !hashes.contains(&private),
            "private CreateEntry op must never be served by hash"
        );
    }

    #[tokio::test]
    async fn earliest_timestamp_ignores_private_store_entry() {
        let (db, _public, _private, _record) = seed_filter_fixture().await;

        let earliest = db
            .as_ref()
            .earliest_authored_timestamp_in_arc(0, u32::MAX)
            .await
            .unwrap();

        // The private CreateEntry is authored at 1000 but is never servable, so
        // it must not set the advertised earliest-data boundary. The earliest
        // servable op is the public CreateEntry at 2000.
        assert_eq!(
            earliest,
            Some(2000),
            "earliest timestamp must reflect the earliest *servable* op, not a withheld private one"
        );
    }

    #[tokio::test]
    async fn ops_to_publish_read_withholds_private_store_entry() {
        let (db, public, private, record) = seed_filter_fixture().await;
        let author = AgentPubKey::from_raw_36(vec![AUTHOR; 36]);

        let hashes: Vec<Vec<u8>> = db
            .as_ref()
            .ops_to_publish_for_wire(&author)
            .await
            .unwrap()
            .into_iter()
            .map(|r| r.op_hash)
            .collect();

        assert!(
            hashes.contains(&public),
            "public CreateEntry must be published"
        );
        assert!(
            hashes.contains(&record),
            "CreateRecord op must be published"
        );
        assert!(
            !hashes.contains(&private),
            "private CreateEntry op must never be published"
        );
    }

    #[tokio::test]
    async fn integrated_dump_uses_exclusive_bounded_cursor_pages() {
        let (db, public, private, record) = seed_filter_fixture().await;
        let tied = seed_op(db.pool(), 4, STORE_RECORD, 0, 2000).await;

        let first_page = db
            .as_ref()
            .integrated_chain_ops_for_dump(None, Some(2))
            .await
            .unwrap();
        let first_hashes: Vec<_> = first_page
            .iter()
            .map(|row| row.wire.op_hash.clone())
            .collect();
        assert_eq!(first_hashes, vec![private, public]);

        let last = first_page.last().unwrap();
        let second_page = db
            .as_ref()
            .integrated_chain_ops_for_dump(
                Some((last.when_integrated, last.wire.op_hash.as_slice())),
                Some(10),
            )
            .await
            .unwrap();
        let second_hashes: Vec<_> = second_page
            .iter()
            .map(|row| row.wire.op_hash.clone())
            .collect();
        assert_eq!(second_hashes, vec![tied, record]);

        let empty_page = db
            .as_ref()
            .integrated_chain_ops_for_dump(
                Some((
                    second_page[1].when_integrated,
                    second_page[1].wire.op_hash.as_slice(),
                )),
                Some(10),
            )
            .await
            .unwrap();
        assert!(empty_page.is_empty());

        let unbounded = db
            .as_ref()
            .integrated_chain_ops_for_dump(None, None)
            .await
            .unwrap();
        assert_eq!(unbounded.len(), 4);
    }

    #[tokio::test]
    async fn dht_dump_pages_all_tables_in_received_order() {
        let db = test_open_db(dht_id()).await.unwrap();
        let integrated_chain = seed_op(db.pool(), 1, STORE_RECORD, 0, 100).await;
        let integrated_warrant = seed_warrant_op(db.pool(), 2, 100, DumpOpState::Integrated).await;
        let validation_chain = seed_limbo_chain_op(db.pool(), 3, 100, false).await;
        let integration_chain = seed_limbo_chain_op(db.pool(), 4, 100, true).await;
        let validation_warrant =
            seed_warrant_op(db.pool(), 5, 200, DumpOpState::ValidationLimbo).await;
        let integration_warrant =
            seed_warrant_op(db.pool(), 6, 200, DumpOpState::IntegrationLimbo).await;
        let cache_only = seed_op(db.pool(), 7, STORE_RECORD, 0, 50).await;
        sqlx::query("UPDATE ChainOp SET locally_validated = 0 WHERE hash = ?")
            .bind(&cache_only)
            .execute(db.pool())
            .await
            .unwrap();

        let expected = vec![
            (integrated_chain, DumpOpState::Integrated),
            (integrated_warrant, DumpOpState::Integrated),
            (validation_chain, DumpOpState::ValidationLimbo),
            (integration_chain.clone(), DumpOpState::Integrated),
            (validation_warrant, DumpOpState::ValidationLimbo),
            (integration_warrant, DumpOpState::IntegrationLimbo),
        ];
        let mut actual = Vec::new();
        let mut cursor = None;
        let mut promoted = false;
        loop {
            let page = db
                .as_ref()
                .dht_ops_page_for_dump(
                    cursor
                        .as_ref()
                        .map(|cursor: &DumpOpCursorRow| (cursor.when_received, &cursor.hash)),
                    Some(2),
                )
                .await
                .unwrap();
            assert!(page.rows.len() <= 2);
            actual.extend(
                page.rows
                    .iter()
                    .map(|row| (dump_row_hash(row).to_vec(), row.state)),
            );
            cursor = page.cursor;
            if cursor.is_none() {
                break;
            }
            if !promoted {
                promote_seeded_limbo_chain_op(&db, &integration_chain).await;
                promoted = true;
            }
        }
        assert_eq!(actual, expected);

        let unbounded = db.as_ref().dht_ops_page_for_dump(None, None).await.unwrap();
        assert_eq!(unbounded.rows.len(), expected.len());
        assert_eq!(
            unbounded.cursor.unwrap().hash,
            DhtOpHash::from_raw_36(expected.last().unwrap().0.clone())
        );
    }

    #[tokio::test]
    async fn op_timings_page_orders_and_pages_every_op_table() {
        let db = test_open_db(dht_id()).await.unwrap();
        // Two ops share when_received = 100 so the hash tie-break is exercised.
        let integrated_chain = seed_op(db.pool(), 1, STORE_RECORD, 0, 100).await;
        let integrated_warrant = seed_warrant_op(db.pool(), 2, 100, DumpOpState::Integrated).await;
        let limbo_chain = seed_limbo_chain_op(db.pool(), 3, 200, false).await;
        let limbo_warrant = seed_warrant_op(db.pool(), 4, 300, DumpOpState::ValidationLimbo).await;
        let cache_only = seed_op(db.pool(), 5, STORE_RECORD, 0, 400).await;
        sqlx::query("UPDATE ChainOp SET locally_validated = 0 WHERE hash = ?")
            .bind(&cache_only)
            .execute(db.pool())
            .await
            .unwrap();
        let abandoned = seed_limbo_chain_op(db.pool(), 6, 500, false).await;
        sqlx::query("UPDATE LimboChainOp SET abandoned_at = 550 WHERE hash = ?")
            .bind(&abandoned)
            .execute(db.pool())
            .await
            .unwrap();

        let expected = vec![
            integrated_chain,
            integrated_warrant,
            limbo_chain,
            limbo_warrant,
            cache_only.clone(),
            abandoned.clone(),
        ];

        // Page through two at a time.
        let mut actual: Vec<Vec<u8>> = Vec::new();
        let mut cursor: Option<DumpOpCursorRow> = None;
        loop {
            let page = db
                .as_ref()
                .op_timings_page(
                    cursor
                        .as_ref()
                        .map(|cursor| (cursor.when_received, &cursor.hash)),
                    Some(2),
                )
                .await
                .unwrap();
            assert!(page.rows.len() <= 2);
            actual.extend(page.rows.iter().map(|row| row.hash.clone()));
            cursor = page.cursor;
            if cursor.is_none() {
                break;
            }
        }
        assert_eq!(actual, expected);

        // Unbounded read reports the per-state fields.
        let unbounded = db.as_ref().op_timings_page(None, None).await.unwrap();
        let by_hash = |hash: &[u8]| -> OpTimingRow {
            unbounded
                .rows
                .iter()
                .find(|row| row.hash == hash)
                .expect("seeded op present")
                .clone()
        };

        let integrated = by_hash(&expected[0]);
        assert_eq!(integrated.when_received, 100);
        assert_eq!(integrated.when_integrated, Some(100));
        assert_eq!(integrated.abandoned_at, None);
        assert_eq!(integrated.validation_status, Some(1));
        assert_eq!(integrated.locally_validated, Some(1));

        let warrant = by_hash(&expected[1]);
        assert_eq!(warrant.when_integrated, Some(1_100));
        assert_eq!(warrant.validation_status, Some(1));
        assert_eq!(warrant.locally_validated, None);

        let limbo = by_hash(&expected[2]);
        assert_eq!(limbo.when_received, 200);
        assert_eq!(limbo.when_integrated, None);
        assert_eq!(limbo.abandoned_at, None);
        assert_eq!(limbo.validation_status, None);
        assert_eq!(limbo.locally_validated, None);

        let cached = by_hash(&cache_only);
        assert_eq!(cached.locally_validated, Some(0));
        // A cache insert stamps `when_integrated` with the received time, which
        // is exactly what `locally_validated = 0` explains.
        assert_eq!(cached.when_integrated, Some(400));

        let abandoned_row = by_hash(&abandoned);
        assert_eq!(abandoned_row.when_received, 500);
        assert_eq!(abandoned_row.when_integrated, None);
        assert_eq!(abandoned_row.abandoned_at, Some(550));
        assert_eq!(abandoned_row.validation_status, None);
    }

    /// One op hash can be present in an integrated table and its limbo
    /// counterpart at the same time: the cascade mirrors an op into `ChainOp`
    /// with `locally_validated = 0` while the same op sits in `LimboChainOp`,
    /// and it re-stages an already integrated warrant into `LimboWarrantOp`.
    /// Every such op must still be reported exactly once, by the row that
    /// reflects its real lifecycle position.
    #[tokio::test]
    async fn op_timings_page_reports_a_shadowed_op_once() {
        let db = test_open_db(dht_id()).await.unwrap();

        // Cache mirror of an op that is also awaiting validation in limbo.
        let cache_shadowed = seed_op(db.pool(), 1, STORE_RECORD, 0, 100).await;
        sqlx::query("UPDATE ChainOp SET locally_validated = 0 WHERE hash = ?")
            .bind(&cache_shadowed)
            .execute(db.pool())
            .await
            .unwrap();
        seed_limbo_chain_op(db.pool(), 1, 150, false).await;

        // Integrated chain op with a stale limbo row still present.
        let integrated_shadowed = seed_op(db.pool(), 2, STORE_RECORD, 0, 200).await;
        seed_limbo_chain_op(db.pool(), 2, 250, false).await;

        // Integrated warrant re-staged into limbo by a later cascade fetch.
        let warrant_shadowed = seed_warrant_op(db.pool(), 3, 300, DumpOpState::Integrated).await;
        sqlx::query(
            "INSERT INTO LimboWarrantOp
                (hash, storage_center_loc, sys_validation_status,
                 when_received, serialized_size)
             VALUES (?, 0, NULL, ?, 10)",
        )
        .bind(&warrant_shadowed)
        .bind(350_i64)
        .execute(db.pool())
        .await
        .unwrap();

        let page = db.as_ref().op_timings_page(None, None).await.unwrap();
        assert_eq!(page.rows.len(), 3, "each op hash must be reported once");
        let by_hash = |hash: &[u8]| -> OpTimingRow {
            page.rows
                .iter()
                .find(|row| row.hash == hash)
                .expect("seeded op present")
                .clone()
        };

        // The limbo row wins over a cache mirror: the op is not integrated yet.
        let cached = by_hash(&cache_shadowed);
        assert_eq!(cached.when_received, 150);
        assert_eq!(cached.when_integrated, None);
        assert_eq!(cached.locally_validated, None);

        // The integrated row wins over a stale limbo row.
        let integrated = by_hash(&integrated_shadowed);
        assert_eq!(integrated.when_received, 200);
        assert_eq!(integrated.when_integrated, Some(200));
        assert_eq!(integrated.locally_validated, Some(1));

        // The integrated warrant wins over its re-staged limbo row.
        let warrant = by_hash(&warrant_shadowed);
        assert_eq!(warrant.when_received, 300);
        assert_eq!(warrant.when_integrated, Some(1_300));
        assert_eq!(warrant.locally_validated, None);
    }

    #[test]
    fn arc_ranges_cover_the_arc() {
        let max = i64::from(u32::MAX);

        // A non-wrapping arc is its own range, then an empty one.
        assert_eq!(
            ArcBounds {
                start: 1_000,
                end: 2_000,
            }
            .ranges(),
            [(1_000, 2_000), (1, 0)]
        );
        assert_eq!(
            ArcBounds {
                start: 0,
                end: u32::MAX,
            }
            .ranges(),
            [(0, max), (1, 0)]
        );

        // A wrapping arc is [start, MAX] plus [0, end].
        assert_eq!(
            ArcBounds {
                start: 3_000,
                end: 10,
            }
            .ranges(),
            [(3_000, max), (0, 10)]
        );
    }

    #[tokio::test]
    async fn time_slice_reads_the_arc_bounds_only() {
        let db = test_open_db(dht_id()).await.unwrap();
        // Outside on both sides, plus both inclusive bounds.
        let before = seed_op_at(db.pool(), 1, STORE_RECORD, 0, 1_000, 999).await;
        let start = seed_op_at(db.pool(), 2, STORE_RECORD, 0, 1_100, 1_000).await;
        let end = seed_op_at(db.pool(), 3, STORE_RECORD, 0, 1_900, 2_000).await;
        let after = seed_op_at(db.pool(), 4, STORE_RECORD, 0, 2_000, 2_001).await;
        let arc = ArcBounds {
            start: 1_000,
            end: 2_000,
        };

        let rows = op_hashes_in_time_slice(db.pool(), arc, 0, i64::MAX)
            .await
            .unwrap();
        let hashes: Vec<Vec<u8>> = rows.into_iter().map(|row| row.hash).collect();
        assert_eq!(hashes, vec![start, end.clone()]);
        assert!(!hashes.contains(&before) && !hashes.contains(&after));

        // The time bound is half-open on the authored timestamp.
        let rows = op_hashes_in_time_slice(db.pool(), arc, 1_500, 1_950)
            .await
            .unwrap();
        let hashes: Vec<Vec<u8>> = rows.into_iter().map(|row| row.hash).collect();
        assert_eq!(hashes, vec![end]);

        assert_eq!(
            earliest_authored_timestamp_in_arc(db.pool(), arc)
                .await
                .unwrap(),
            Some(1_100)
        );
    }

    #[tokio::test]
    async fn time_slice_applies_the_serving_filters() {
        let (db, public, private, record) = seed_filter_fixture().await;
        let cached = seed_op_at(db.pool(), 9, STORE_RECORD, 0, 500, 0).await;
        sqlx::query("UPDATE ChainOp SET locally_validated = 0 WHERE hash = ?")
            .bind(&cached)
            .execute(db.pool())
            .await
            .unwrap();
        let arc = ArcBounds { start: 0, end: 0 };

        let hashes: Vec<Vec<u8>> = op_hashes_in_time_slice(db.pool(), arc, 0, i64::MAX)
            .await
            .unwrap()
            .into_iter()
            .map(|row| row.hash)
            .collect();
        assert!(hashes.contains(&public));
        assert!(hashes.contains(&record));
        assert!(!hashes.contains(&private));
        assert!(!hashes.contains(&cached));

        // The private op is authored earliest and the cached op is not
        // integrated; neither may set the advertised boundary.
        assert_eq!(
            earliest_authored_timestamp_in_arc(db.pool(), arc)
                .await
                .unwrap(),
            Some(2_000)
        );
    }

    #[tokio::test]
    async fn time_slice_includes_warrants_in_the_arc() {
        let db = test_open_db(dht_id()).await.unwrap();
        let inside_chain = seed_op_at(db.pool(), 1, STORE_RECORD, 0, 1_500, 1_000).await;
        let inside_warrant =
            seed_warrant_op_at(db.pool(), 2, 1_200, DumpOpState::Integrated, 1_200).await;
        let outside_warrant =
            seed_warrant_op_at(db.pool(), 3, 1_100, DumpOpState::Integrated, 3_000).await;
        let arc = ArcBounds {
            start: 1_000,
            end: 2_000,
        };

        let hashes: Vec<Vec<u8>> = op_hashes_in_time_slice(db.pool(), arc, 0, i64::MAX)
            .await
            .unwrap()
            .into_iter()
            .map(|row| row.hash)
            .collect();
        assert!(hashes.contains(&inside_chain));
        assert!(hashes.contains(&inside_warrant));
        assert!(!hashes.contains(&outside_warrant));

        assert_eq!(
            earliest_authored_timestamp_in_arc(db.pool(), arc)
                .await
                .unwrap(),
            Some(1_200),
            "the warrant inside the arc is the earliest matching op"
        );
    }

    #[tokio::test]
    async fn wrapping_arc_returns_rows_outside_the_gap() {
        let db = test_open_db(dht_id()).await.unwrap();
        let low = seed_op_at(db.pool(), 1, STORE_RECORD, 0, 100, 10).await;
        let gap = seed_op_at(db.pool(), 2, STORE_RECORD, 0, 200, 100).await;
        let high = seed_op_at(db.pool(), 3, STORE_RECORD, 0, 300, 3_000).await;

        let arc = ArcBounds {
            start: 3_000,
            end: 10,
        };

        let hashes: Vec<Vec<u8>> = db
            .as_ref()
            .op_hashes_in_time_slice(arc.start, arc.end, 0, i64::MAX)
            .await
            .unwrap()
            .into_iter()
            .map(|row| row.hash)
            .collect();
        assert!(hashes.contains(&low));
        assert!(hashes.contains(&high));
        assert!(!hashes.contains(&gap));
    }

    /// Run `EXPLAIN QUERY PLAN` for a statement, binding `binds` placeholders.
    async fn query_plan(pool: &Pool<Sqlite>, sql: &str, binds: usize) -> String {
        use sqlx::Row;
        let mut q = sqlx::query(sqlx::AssertSqlSafe(format!("EXPLAIN QUERY PLAN {sql}")));
        for _ in 0..binds {
            q = q.bind(0_i64);
        }
        q.fetch_all(pool)
            .await
            .unwrap()
            .into_iter()
            .map(|row| row.get::<String, _>("detail"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[tokio::test]
    async fn time_slice_queries_read_through_the_location_index() {
        let db = test_open_db(dht_id()).await.unwrap();

        let plan = query_plan(db.pool(), OP_HASHES_IN_TIME_SLICE_SQL, 12).await;
        assert!(plan.contains("ChainOp_storage_center_loc"), "plan: {plan}");
        assert!(!plan.contains("SCAN ChainOp"), "plan: {plan}");

        let plan = query_plan(db.pool(), EARLIEST_TIMESTAMP_IN_ARC_SQL, 8).await;
        assert!(plan.contains("ChainOp_storage_center_loc"), "plan: {plan}");
        assert!(!plan.contains("SCAN ChainOp"), "plan: {plan}");
    }
}
