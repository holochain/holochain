//! A Cell is an "instance" of Holochain DNA.
//!
//! It combines an AgentPubKey with a Dna to create a SourceChain, upon which
//! Records can be added. A constructed Cell is guaranteed to have a valid
//! SourceChain which has already undergone Genesis.

use super::api::CellConductorHandle;
use super::conductor::zome_call_signature_verification::is_valid_signature;
use super::space::Space;
use super::ConductorHandle;
use crate::conductor::api::error::ConductorApiError;
use crate::conductor::api::CellConductorApi;
use crate::conductor::cell::error::CellResult;
use crate::core::queue_consumer::spawn_queue_consumer_tasks;
use crate::core::queue_consumer::InitialQueueTriggers;
use crate::core::queue_consumer::QueueTriggers;
#[cfg(feature = "unstable-countersigning")]
use crate::core::queue_consumer::TriggerSender;
use crate::core::ribosome::guest_callback::init::InitResult;
use crate::core::ribosome::{Ribosome, ZomeCallInvocation};
use crate::core::workflow::call_zome_workflow;
use crate::core::workflow::genesis_workflow::genesis_workflow;
use crate::core::workflow::initialize_zomes_workflow;
use crate::core::workflow::CallZomeWorkflowArgs;
use crate::core::workflow::GenesisWorkflowArgs;
use crate::core::workflow::GenesisWorkspace;
use crate::core::workflow::InitializeZomesWorkflowArgs;
use crate::core::workflow::ZomeCallResult;
use error::CellError;
use futures::future::FutureExt;
use holo_hash::*;
use holochain_cascade::authority;
use holochain_keystore::SignedValidationReceiptExt;
use holochain_nonce::fresh_nonce;
use holochain_p2p::event::CountersigningSessionNegotiationMessage;
use holochain_p2p::{HolochainP2pDna, HolochainP2pError, HolochainP2pResult};
use holochain_serialized_bytes::SerializedBytes;
use holochain_state::host_fn_workspace::SourceChainWorkspace;
use holochain_state::prelude::*;
use holochain_types::cell_config_overrides::CellConfigOverrides;
use kitsune2_api::BoxFut;
use std::hash::Hash;
use std::hash::Hasher;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::*;
use tracing_futures::Instrument;
#[cfg(feature = "unstable-countersigning")]
use {
    crate::core::workflow::countersigning_workflow::countersigning_success,
    crate::core::workflow::witnessing_workflow::receive_incoming_countersigning_ops,
};

pub const INIT_MUTEX_TIMEOUT_SECS: u64 = 30;

pub mod error;

#[cfg(test)]
mod gossip_test;

#[cfg(test)]
mod test;

impl Hash for Cell {
    fn hash<H>(&self, state: &mut H)
    where
        H: Hasher,
    {
        self.id.hash(state);
    }
}

impl PartialEq for Cell {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

/// A Cell is a grouping of the resources necessary to run workflows
/// on behalf of an agent. It does not have a lifetime of its own aside
/// from the lifetimes of the resources which it holds references to.
/// Any work it does is through running a workflow, passing references to
/// the resources needed to complete that workflow.
///
/// A Cell is guaranteed to contain a Source Chain which has undergone
/// Genesis.
///
/// The [`Conductor`](super::Conductor) manages a collection of Cells, and will call functions
/// on the Cell when a Conductor API method is called (either a
/// [`CellConductorApi`](super::api::CellConductorApi) or an [`AppInterfaceApi`](super::api::AppInterfaceApi))
pub struct Cell {
    id: CellId,
    conductor_api: CellConductorHandle,
    // NOTE: this got snuck in here, the original purpose was that the Cell would have limited access to
    // the full Conductor via `CellConductorHandle`. As it stands, it's redundant to have both, but it
    // may make it easier to a cleanup of the Conductor monolith later if we don't completely remove
    // the encapsulation of CellConductorHandle, even though the encapsulation is not complete.
    conductor_handle: ConductorHandle,
    space: Space,
    holochain_p2p_cell: HolochainP2pDna,
    queue_triggers: QueueTriggers,
    signal_tx: broadcast::Sender<Signal>,
    init_mutex: tokio::sync::Mutex<()>,
    /// Set once zome init is known to have completed for this cell, so later
    /// zome calls skip the source chain query that checks for it.
    zomes_initialized: std::sync::atomic::AtomicBool,
    /// We store the P2P config overrides used to create this cell here
    /// so we can later check for conflicts if we try to install a cell with the same dna
    overrides: CellConfigOverrides,
}

impl Cell {
    /// Constructor for a Cell that has gone through genesis; fails otherwise.
    pub async fn create(
        id: CellId,
        conductor_handle: ConductorHandle,
        space: Space,
        holochain_p2p_cell: HolochainP2pDna,
        signal_tx: broadcast::Sender<Signal>,
        overrides: CellConfigOverrides,
    ) -> CellResult<(Self, InitialQueueTriggers)> {
        let conductor_api = Arc::new(CellConductorApi::new(conductor_handle.clone(), id.clone()));

        // check if genesis has been run
        let has_genesis = {
            // check if genesis ran.
            GenesisWorkspace::new(space.dht_store.clone())
                .has_genesis(id.agent_pubkey().clone())
                .await?
        };

        if has_genesis {
            let (queue_triggers, initial_queue_triggers) = spawn_queue_consumer_tasks(
                id.clone(),
                Arc::new(holochain_p2p_cell.clone()),
                &space,
                conductor_handle.clone(),
            )
            .await
            .map_err(Box::new)?;

            Ok((
                Self {
                    id,
                    conductor_api,
                    conductor_handle,
                    space,
                    holochain_p2p_cell,
                    queue_triggers,
                    signal_tx,
                    overrides,
                    init_mutex: Default::default(),
                    zomes_initialized: Default::default(),
                },
                initial_queue_triggers,
            ))
        } else {
            Err(CellError::CellWithoutGenesis(id))
        }
    }

    /// Performs the Genesis workflow for the Cell, ensuring that its initial
    /// records are committed. This is a prerequisite for any other interaction
    /// with the SourceChain
    pub async fn genesis(
        cell_id: CellId,
        conductor_handle: ConductorHandle,
        dht_store: DhtStore,
        ribosome: Ribosome,
        membrane_proof: Option<MembraneProof>,
    ) -> CellResult<()> {
        let conductor_api = CellConductorApi::new(conductor_handle.clone(), cell_id.clone());

        // run genesis
        let workspace = GenesisWorkspace::new(dht_store);

        // exit early if genesis has already run
        if workspace
            .has_genesis(cell_id.agent_pubkey().clone())
            .await?
        {
            return Ok(());
        }

        let args = GenesisWorkflowArgs::new(cell_id.clone(), membrane_proof, ribosome);

        genesis_workflow(workspace, conductor_api, args)
            .await
            .map_err(ConductorApiError::from)
            .map_err(Box::new)?;

        if let Some(trigger) = conductor_handle
            .get_queue_consumer_workflows()
            .integration_trigger(Arc::new(cell_id.dna_hash().clone()))
        {
            trigger.trigger(&"genesis");
        }
        Ok(())
    }

    fn dna_hash(&self) -> &DnaHash {
        self.id.dna_hash()
    }

    #[allow(unused)]
    fn agent_pubkey(&self) -> &AgentPubKey {
        self.id.agent_pubkey()
    }

    /// Accessor
    pub fn id(&self) -> &CellId {
        &self.id
    }

    /// Accessor for [`CellConfigOverrides`]
    pub fn overrides(&self) -> &CellConfigOverrides {
        &self.overrides
    }

    /// Access a network sender that is partially applied to this cell's DnaHash/AgentPubKey
    pub fn holochain_p2p_dna(&self) -> &holochain_p2p::HolochainP2pDna {
        &self.holochain_p2p_cell
    }

    pub(super) async fn dispatch_scheduled_fns(self: Arc<Self>, now: Timestamp) {
        // Most DNAs never schedule a function. Skip the database for them.
        // On an error the tick runs in full.
        match self.space.dht_store.may_have_scheduled_functions().await {
            Ok(false) => return,
            Ok(true) => {}
            Err(e) => error!("error checking for scheduled functions: {:?}", e),
        }
        let author = self.id.agent_pubkey().clone();
        self.space
            .dht_store
            .reschedule_expired_persisted(&author, now)
            .await;
        let live_fns = self
            .space
            .dht_store
            .take_live_scheduled_functions(&author, now)
            .await;

        match live_fns {
            // Cannot proceed if we don't know what to run.
            Err(e) => {
                error!("error taking live scheduled functions: {:?}", e);
            }
            Ok(live_fns) => {
                let mut tasks = vec![];
                let mut dispatched: Vec<(ScheduledFn, bool)> = Vec::with_capacity(live_fns.len());
                for (scheduled_fn, schedule, ephemeral) in &live_fns {
                    // Failing to encode a schedule should never happen.
                    // If it does log the error and bail.
                    let payload = match ExternIO::encode(schedule) {
                        Ok(payload) => payload,
                        Err(e) => {
                            error!(
                                "error encoding scheduled fn: {:?} error: {:?}",
                                scheduled_fn, e
                            );
                            continue;
                        }
                    };
                    let provenance = self.id.agent_pubkey().clone();
                    let (nonce, expires_at) = match fresh_nonce(now) {
                        Ok(v) => v,
                        Err(e) => {
                            error!(
                                "error creating nonce for fn: {:?} error: {:?}",
                                scheduled_fn, e
                            );
                            continue;
                        }
                    };
                    let zome_call_params = ZomeCallParams {
                        provenance,
                        cell_id: self.id.clone(),
                        zome_name: scheduled_fn.zome_name().clone(),
                        fn_name: scheduled_fn.fn_name().clone(),
                        cap_secret: None,
                        payload,
                        nonce,
                        expires_at,
                    };

                    tasks.push(self.call_zome(zome_call_params, None));
                    // keep track of fns that were dispatched.
                    dispatched.push((scheduled_fn.clone(), *ephemeral));
                }
                let results: Vec<CellResult<ZomeCallResult>> =
                    futures::future::join_all(tasks).await;

                // Decide what each dispatched function should do in the merged
                // store based on its zome-call result.
                // `None`         => skip (ephemeral fn, no persistent state to update)
                // `Some(None)`   => delete (unschedule the persisted fn)
                // `Some(Some(s))`=> insert/upsert with schedule `s`
                let new_db_decisions: Vec<(ScheduledFn, Option<Option<Schedule>>)> = dispatched
                    .iter()
                    .zip(results.iter())
                    .map(|((scheduled_fn, ephemeral), result)| {
                        let action = match result {
                            Ok(Ok(ZomeCallResponse::Ok(extern_io))) => {
                                match extern_io.decode::<Option<Schedule>>() {
                                    Ok(Some(s)) => Some(Some(s)),
                                    // Persisted fn returned None or failed to decode →
                                    // unschedule it.
                                    Ok(None) | Err(_) => {
                                        if *ephemeral {
                                            None
                                        } else {
                                            Some(None)
                                        }
                                    }
                                }
                            }
                            // Any error in the zome call → unschedule persisted fns.
                            _ => {
                                if *ephemeral {
                                    None
                                } else {
                                    Some(None)
                                }
                            }
                        };
                        (scheduled_fn.clone(), action)
                    })
                    .collect();

                // Apply the unschedule/reschedule decisions to the DhtStore.
                for (scheduled_fn, action) in new_db_decisions {
                    match action {
                        // Ephemeral fn: no persistent state to update.
                        None => {}
                        // Persisted fn with no next schedule or a failed zome call: remove it.
                        Some(None) => {
                            if let Err(e) = self
                                .space
                                .dht_store
                                .unschedule_persisted_function(&author, &scheduled_fn)
                                .await
                            {
                                error!("error unscheduling function {:?}: {:?}", scheduled_fn, e);
                            }
                        }
                        // A dispatched fn with a new schedule: update it, unless
                        // a newer `schedule()` request replaced the row.
                        Some(Some(next_schedule)) => {
                            let maybe_schedule = Some(next_schedule);
                            match self
                                .space
                                .dht_store
                                .upsert_persisted_scheduled_function(
                                    &author,
                                    &scheduled_fn,
                                    &maybe_schedule,
                                    now,
                                )
                                .await
                            {
                                Ok(0) => {
                                    // A `schedule()` request written while the
                                    // function was running replaced the row.
                                    // Leave it to run; it returns the next
                                    // schedule when it does.
                                    debug!(
                                        "leaving newer request for scheduled function {:?} in place",
                                        scheduled_fn
                                    );
                                }
                                Ok(_) => {}
                                Err(e) => {
                                    error!(
                                        "error upserting scheduled function {:?}: {:?}",
                                        scheduled_fn, e
                                    );
                                    // Upsert failed (e.g. invalid crontab string): remove the
                                    // stale row so it does not trigger an extra dispatch on the
                                    // next scheduler tick.
                                    if let Err(e2) = self
                                        .space
                                        .dht_store
                                        .unschedule_persisted_function(&author, &scheduled_fn)
                                        .await
                                    {
                                        error!(
                                            "error unscheduling function {:?} after failed upsert: {:?}",
                                            scheduled_fn, e2
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

impl holochain_p2p::event::HcP2pHandler for Cell {
    /// a remote agent is attempting a "call_remote" on this cell.
    #[cfg_attr(
        feature = "instrument",
        tracing::instrument(skip(self, from_agent, fn_name, cap_secret, payload))
    )]
    #[allow(clippy::too_many_arguments)]
    fn handle_call_remote(
        &self,
        _dna_hash: DnaHash,
        _to_agent: AgentPubKey,
        zome_call_params_serialized: ExternIO,
        signature: Signature,
    ) -> BoxFut<'_, HolochainP2pResult<SerializedBytes>> {
        let fut = async move {
            let zome_call_params = zome_call_params_serialized.decode::<ZomeCallParams>()?;
            if !is_valid_signature(
                &zome_call_params.provenance,
                zome_call_params_serialized.as_bytes(),
                &signature,
            )
            .await
            .map_err(|err| CellError::ConductorApiError(Box::new(err)))?
            {
                return Err(CellError::ZomeCallAuthenticationFailed(
                    signature,
                    zome_call_params.provenance,
                ));
            }

            // double ? because
            // - ConductorApiResult
            // - ZomeCallResult
            CellResult::Ok(self.call_zome(zome_call_params, None).await??.try_into()?)
        };

        Box::pin(async move { fut.await.map_err(HolochainP2pError::other) })
    }

    fn handle_remote_signal_direct(
        &self,
        dna_hash: DnaHash,
        to_agent: AgentPubKey,
        signal: Vec<u8>,
        from_agent: AgentPubKey,
        signature: Signature,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        Box::pin(async move {
            if signal.len() > DIRECT_SIGNAL_MAX_ENCODED_SIZE {
                warn!(
                    "Received direct signal of {len} bytes, limit is {limit}",
                    len = signal.len(),
                    limit = DIRECT_SIGNAL_MAX_ENCODED_SIZE
                );
                return Err(HolochainP2pError::other(
                    "Received direct signal that was too long",
                ));
            }

            // Verify against the hash of the exact bytes received, as for zome calls, before
            // spending any work on decoding.
            let valid_sig = is_valid_signature(&from_agent, &signal, &signature)
                .await
                .map_err(HolochainP2pError::other)?;
            if !valid_sig {
                warn!("Received direct signal with an invalid signature");
                return Err(HolochainP2pError::other(
                    "Received direct signal with an invalid signature",
                ));
            }

            let signal: DirectSignal = decode(&signal).map_err(HolochainP2pError::other)?;
            if signal.signal.len() > DIRECT_SIGNAL_MAX_SIZE {
                return Err(HolochainP2pError::other(
                    "Received direct signal that was too long",
                ));
            }

            // The secret arrives inside the signed bytes, so it is bound to the payload and to
            // `from_agent` by the signature checked above.
            let granted = self
                .space
                .dht_store
                .as_read()
                .valid_direct_signal_grant(&to_agent, &from_agent, signal.cap_secret.as_ref())
                .await
                .map_err(HolochainP2pError::other)?
                .is_some();
            if !granted {
                warn!(
                    ?from_agent,
                    "Received direct signal with no matching capability grant"
                );
                return Err(HolochainP2pError::other(
                    "Received direct signal with no matching capability grant",
                ));
            }

            if let Err(e) = self.signal_tx.send(Signal::AppDirect {
                cell_id: CellId::new(dna_hash, to_agent),
                from_agent,
                signal: signal.signal,
            }) {
                info!(?e, "Failed to relay direct signal to app")
            }

            Ok(())
        })
    }

    fn handle_publish(
        &self,
        _dna_hash: DnaHash,
        _ops: Vec<(DhtOp, bool)>,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        Box::pin(async { unimplemented!() })
    }

    /// a remote node is asking us for entry data
    #[cfg_attr(feature = "instrument", tracing::instrument(skip(self, options)))]
    fn handle_get(
        &self,
        _dna_hash: DnaHash,
        _to_agent: AgentPubKey,
        dht_hash: holo_hash::AnyDhtHash,
    ) -> BoxFut<'_, HolochainP2pResult<WireOps>> {
        Box::pin(async {
            // TODO: Later we will need more get types but for now
            // we can just have these defaults depending on whether or not
            // the hash is an entry or action.
            // In the future we should use GetOptions to choose which get to run.
            let mut r = match dht_hash.into_primitive() {
                AnyDhtHashPrimitive::Entry(hash) => {
                    self.handle_get_entry(hash).await.map(WireOps::Entry)
                }
                AnyDhtHashPrimitive::Action(hash) => {
                    self.handle_get_record(hash).await.map(WireOps::Record)
                }
            };
            if let Err(e) = &mut r {
                error!(msg = "Error handling a get", ?e, agent = ?self.id.agent_pubkey());
            }
            r.map_err(HolochainP2pError::other)
        })
    }

    /// a remote node is asking us for links
    // TODO: Right now we are returning all the full actions
    // We could probably send some smaller types instead of the full actions
    // if we are careful.
    #[cfg_attr(feature = "instrument", tracing::instrument(skip(self, options)))]
    fn handle_get_links(
        &self,
        _dna_hash: DnaHash,
        _to_agent: AgentPubKey,
        link_key: WireLinkKey,
        options: holochain_p2p::event::GetLinksOptions,
    ) -> BoxFut<'_, HolochainP2pResult<WireLinkOps>> {
        Box::pin(async {
            debug!(id = ?self.id());
            let store = self.space.dht_store.as_read();
            authority::handle_get_links(store, link_key, options)
                .await
                .map_err(HolochainP2pError::other)
        })
    }

    /// a remote node is asking us to count links
    #[cfg_attr(feature = "instrument", tracing::instrument(skip(self)))]
    fn handle_count_links(
        &self,
        _dna_hash: DnaHash,
        _to_agent: AgentPubKey,
        query: WireLinkQuery,
    ) -> BoxFut<'_, HolochainP2pResult<CountLinksResponse>> {
        Box::pin(async {
            let store = self.space.dht_store.as_read();
            Ok(CountLinksResponse::new(
                authority::handle_get_links_query(store, query)
                    .await
                    .map_err(HolochainP2pError::other)?
                    .into_iter()
                    .map(|l| l.create_link_hash)
                    .collect::<Vec<_>>(),
            ))
        })
    }

    #[cfg_attr(feature = "instrument", tracing::instrument(skip(self, options)))]
    fn handle_get_agent_activity(
        &self,
        _dna_hash: DnaHash,
        _to_agent: AgentPubKey,
        agent: AgentPubKey,
        query: ChainQueryFilter,
        options: holochain_p2p::event::GetActivityOptions,
    ) -> BoxFut<'_, HolochainP2pResult<AgentActivityResponse>> {
        Box::pin(async {
            let store = self.space.dht_store.as_read();
            authority::handle_get_agent_activity(store, agent, query, options)
                .await
                .map_err(HolochainP2pError::other)
        })
    }

    #[cfg_attr(feature = "instrument", tracing::instrument(skip(self)))]
    fn handle_must_get_agent_activity(
        &self,
        _dna_hash: DnaHash,
        _to_agent: AgentPubKey,
        author: AgentPubKey,
        filter: ChainFilter,
    ) -> BoxFut<'_, HolochainP2pResult<MustGetAgentActivityResponse>> {
        Box::pin(async {
            let store = self.space.dht_store.as_read();
            authority::handle_must_get_agent_activity(store, author, filter)
                .await
                .map_err(HolochainP2pError::other)
        })
    }

    /// A remote agent is sending us a validation receipt bundle.
    #[cfg_attr(feature = "instrument", tracing::instrument(skip(self, receipts)))]
    fn handle_validation_receipts_received(
        &self,
        _dna_hash: DnaHash,
        _to_agent: AgentPubKey,
        receipts: ValidationReceiptBundle,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        let fut = async move {
            for receipt in receipts.into_iter() {
                debug!(from = ?receipt.receipt.validators, to = ?self.id.agent_pubkey(), hash = ?receipt.receipt.dht_op_hash);
                if !receipt.verify().await {
                    warn!(
                        validators = ?receipt.receipt.validators,
                        hash = ?receipt.receipt.dht_op_hash,
                        "Dropping invalid validation receipt"
                    );
                    continue;
                }

                // Get the action for this op so we can check the entry type.
                let hash = receipt.receipt.dht_op_hash.clone();
                let action = self
                    .space
                    .dht_store
                    .as_read()
                    .action_for_op(&hash)
                    .await
                    .map_err(|e| CellError::from(HolochainP2pError::other(e)))?;

                // If the action has an app entry type get the entry def
                // from the conductor.
                let required_receipt_count =
                    match action.as_ref().and_then(|h| h.hashed.content.entry_type()) {
                        Some(EntryType::App(AppEntryDef {
                            zome_index,
                            entry_index,
                            ..
                        })) => {
                            let ribosome =
                                self.conductor_api.get_this_ribosome().map_err(Box::new)?;
                            let zome = ribosome.get_integrity_zome(zome_index);
                            match zome {
                                Some(zome) => self
                                    .conductor_api
                                    .get_entry_def(&EntryDefBufferKey::new(
                                        zome.into_inner().1,
                                        *entry_index,
                                    ))
                                    .map(|e| u8::from(e.required_validations)),
                                None => None,
                            }
                        }
                        _ => None,
                    };

                // If no required receipt count was found then fallback to the default.
                let required_validation_count = required_receipt_count.unwrap_or(
                    crate::core::workflow::publish_dht_ops_workflow::DEFAULT_RECEIPT_BUNDLE_SIZE,
                );

                // Record the receipt and read back the running count for this op.
                let receipt_count = self
                    .space
                    .dht_store
                    .record_validation_receipt(&receipt)
                    .await
                    .map_err(|e| CellError::from(HolochainP2pError::other(e)))?
                    as usize;

                // If we have enough receipts then mark the op's receipts
                // complete so the publish workflow stops republishing it.
                if receipt_count >= required_validation_count as usize {
                    self.space
                        .dht_store
                        .mark_chain_op_receipts_complete(&hash)
                        .await
                        .map_err(|e| CellError::from(HolochainP2pError::other(e)))?;
                }
            }

            CellResult::Ok(())
        };

        Box::pin(async move { fut.await.map_err(HolochainP2pError::other) })
    }

    fn handle_publish_countersign(
        &self,
        _dna_hash: DnaHash,
        _op: ChainOp,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        todo!()
    }

    /// Receive a response from a countersigning authority.
    #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
    fn handle_countersigning_session_negotiation(
        &self,
        _dna_hash: DnaHash,
        _to_agent: AgentPubKey,
        message: CountersigningSessionNegotiationMessage,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        Box::pin(async {
            #[cfg(not(feature = "unstable-countersigning"))]
            {
                drop(message);
                Ok(())
            }
            #[cfg(feature = "unstable-countersigning")]
            match message {
                CountersigningSessionNegotiationMessage::EnzymePush(chain_op) => {
                    let ops = vec![*chain_op]
                        .into_iter()
                        .map(|op| {
                            let hash = DhtOpHash::with_data_sync(&op);
                            (hash, op)
                        })
                        .collect();
                    receive_incoming_countersigning_ops(
                        ops,
                        &self.space.witnessing_workspace,
                        self.queue_triggers.witnessing.clone(),
                    )
                    .map_err(HolochainP2pError::other)?;
                    Ok(())
                }
                CountersigningSessionNegotiationMessage::AuthorityResponse(signed_actions) => {
                    countersigning_success(
                        self.space.clone(),
                        self.id.agent_pubkey().clone(),
                        signed_actions,
                        self.queue_triggers.countersigning.clone(),
                    )
                    .await;

                    Ok(())
                }
            }
        })
    }
}

impl Cell {
    #[cfg_attr(feature = "instrument", tracing::instrument(skip(self, options)))]
    async fn handle_get_entry(&self, hash: EntryHash) -> CellResult<WireEntryOps> {
        let store = self.space.dht_store.as_read();
        authority::handle_get_entry(store, hash)
            .await
            .map_err(Into::into)
    }

    #[cfg_attr(feature = "instrument", tracing::instrument(skip(self)))]
    async fn handle_get_record(&self, hash: ActionHash) -> CellResult<WireRecordOps> {
        let store = self.space.dht_store.as_read();
        authority::handle_get_record(store, hash)
            .await
            .map_err(Into::into)
    }

    /// Function called by the Conductor
    pub async fn call_zome(
        &self,
        params: ZomeCallParams,
        workspace_lock: Option<SourceChainWorkspace>,
    ) -> CellResult<ZomeCallResult> {
        // Only check if init has run if this call is not coming from
        // an already running init call.
        if workspace_lock
            .as_ref()
            .is_none_or(|w| !w.called_from_init())
        {
            // Check if init has run. If not, run it.
            self.check_or_run_zome_init().await?;
        }

        // The "init" function is a reserved function name that is only allowed to be called once
        // by the `check_or_run_zome_init` function.
        // It is acceptable to call it to get the conductor to call it once but after that we will
        // just return a success with the same output that the init function would have returned.
        if params.fn_name.as_ref() == "init" {
            return Ok(Ok(ZomeCallResponse::Ok(ExternIO::encode(
                InitCallbackResult::Pass,
            )?)));
        }

        let keystore = self.conductor_api.keystore().clone();

        let conductor_handle = self.conductor_handle.clone();
        let ribosome = self.get_ribosome()?;
        let invocation =
            ZomeCallInvocation::try_from_params(self.conductor_api.clone(), params).await?;

        // If there is no existing zome call then this is the root zome call
        let is_root_zome_call = workspace_lock.is_none();
        let workspace_lock = match workspace_lock {
            Some(l) => l,
            None => {
                SourceChainWorkspace::new(
                    self.space.dht_store.clone(),
                    keystore.clone(),
                    self.id.agent_pubkey().clone(),
                )
                .await?
            }
        };
        let args = CallZomeWorkflowArgs {
            cell_id: self.id.clone(),
            ribosome,
            invocation,
            signal_tx: self.signal_tx.clone(),
            conductor_handle,
            is_root_zome_call,
        };
        Ok(call_zome_workflow(
            workspace_lock,
            Arc::new(self.holochain_p2p_cell.clone()),
            keystore,
            args,
            self.queue_triggers.sys_validation.clone(),
            self.queue_triggers.integrate_dht_ops.clone(),
            self.queue_triggers.publish_dht_ops.clone(),
            self.queue_triggers.countersigning.clone(),
        )
        .await
        .map_err(Box::new)?)
    }

    /// Check if each Zome's init callback has been run, and if not, run it.
    #[cfg_attr(feature = "instrument", tracing::instrument(skip(self)))]
    pub(crate) async fn check_or_run_zome_init(&self) -> CellResult<()> {
        use std::sync::atomic::Ordering;

        // Fast path: init was already confirmed for this cell.
        if self.zomes_initialized.load(Ordering::Acquire) {
            return Ok(());
        }

        // Ensure that only one init check is run at a time
        let _guard = tokio::time::timeout(
            std::time::Duration::from_secs(INIT_MUTEX_TIMEOUT_SECS),
            self.init_mutex.lock(),
        )
        .await
        .map_err(|_| CellError::InitTimeout)?;

        // Another caller may have confirmed init while we waited for the lock.
        if self.zomes_initialized.load(Ordering::Acquire) {
            return Ok(());
        }

        let keystore = self.conductor_api.keystore().clone();
        let id = self.id.clone();
        let conductor_handle = self.conductor_handle.clone();

        // get the dna
        let ribosome = self.get_ribosome()?;

        // Create the workspace
        let workspace = SourceChainWorkspace::init_as_root(
            self.space.dht_store.clone(),
            keystore.clone(),
            id.agent_pubkey().clone(),
        )
        .await?;

        // Check if initialization has run
        if workspace.source_chain().zomes_initialized().await? {
            self.zomes_initialized.store(true, Ordering::Release);
            return Ok(());
        }
        trace!("running init");

        // Run the workflow
        let args = InitializeZomesWorkflowArgs {
            ribosome,
            conductor_handle,
            signal_tx: self.signal_tx.clone(),
            cell_id: self.id.clone(),
            integrate_dht_ops_trigger: self.queue_triggers.integrate_dht_ops.clone(),
            publish_dht_ops_trigger: self.queue_triggers.publish_dht_ops.clone(),
        };
        let init_result = initialize_zomes_workflow(
            workspace,
            Arc::new(self.holochain_p2p_cell.clone()),
            keystore,
            args,
        )
        .await
        .map_err(Box::new)?;
        trace!(?init_result);
        match init_result {
            InitResult::Pass => {}
            r => return Err(CellError::InitFailed(Box::new(r))),
        }
        self.zomes_initialized.store(true, Ordering::Release);
        Ok(())
    }

    /// Clean up long-running managed tasks.
    #[cfg_attr(feature = "instrument", tracing::instrument(skip_all, fields(cell_id = ?self.id())))]
    pub async fn cleanup(&self) -> CellResult<()> {
        use holochain_p2p::HolochainP2pDnaT;
        let shutdown = self
            .conductor_handle
            .task_manager()
            .stop_cell_tasks(self.id().clone())
            .map(|r| CellResult::Ok(r?))
            .in_current_span();
        let leave = self
            .holochain_p2p_dna()
            .leave(self.id.agent_pubkey().clone())
            .map(|r| CellResult::Ok(r?))
            .in_current_span();
        let (shutdown, leave) = futures::future::join(shutdown, leave).await;
        shutdown?;
        leave?;
        tracing::info!("Cell cleaned up and removed: {:?}", self.id());
        Ok(())
    }

    /// Instantiate a Ribosome for use by this Cell's workflows
    pub(crate) fn get_ribosome(&self) -> CellResult<Ribosome> {
        Ok(self
            .conductor_handle
            .get_ribosome(self.id())
            .map_err(|_| DnaError::DnaMissing(self.dna_hash().to_owned()))?)
    }

    pub(crate) fn notify_authored_ops_moved_to_limbo(&self) {
        self.queue_triggers
            .integrate_dht_ops
            .trigger(&"notify_authored_ops_moved_to_limbo");
    }

    #[cfg(feature = "unstable-countersigning")]
    pub(crate) fn countersigning_trigger(&self) -> TriggerSender {
        self.queue_triggers.countersigning.clone()
    }

    #[cfg(any(test, feature = "test_utils"))]
    pub(crate) fn triggers(&self) -> &QueueTriggers {
        &self.queue_triggers
    }
}

impl std::fmt::Debug for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cell").field("id", &self.id()).finish()
    }
}
