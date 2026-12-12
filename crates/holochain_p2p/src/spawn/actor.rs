#![allow(clippy::too_many_arguments)]

use crate::actor::{GetLinksRequestOptions, NetworkRequestOptions};
use crate::metrics::{
    p2p_handle_incoming_request_duration_metric, p2p_handle_incoming_request_ignored_metric,
    p2p_outgoing_request_duration_metric, p2p_recv_remote_signal_direct_metric,
    p2p_recv_remote_signal_metric,
};
use crate::peer_latency_store::{PeerLatencyService, PingFn};
use crate::*;
use holochain_types::cell_config_overrides::CellConfigOverrides;
use kitsune2_api::*;
use kitsune2_core::get_responsive_remote_agents_near_location;
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Mutex, Weak};
use std::time::Duration;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::task::AbortHandle;

macro_rules! timing_trace {
    ($netaudit:literal, $code:block $($rest:tt)*) => {{
        let __start = std::time::Instant::now();
        let __out = $code;
        Box::pin(async move {
            let __out = __out.await;
            let __elapsed_s = __start.elapsed().as_secs_f64();
            if __elapsed_s >= 5.0 {
                if $netaudit {
                    tracing::warn!( target: "NETAUDIT", m = "holochain_p2p", elapsed_s = %__elapsed_s $($rest)* );
                } else {
                    tracing::warn!( elapsed_s = %__elapsed_s $($rest)* );
                }
            } else {
                if $netaudit {
                    tracing::trace!( target: "NETAUDIT", m = "holochain_p2p", elapsed_s = %__elapsed_s $($rest)* );
                } else {
                    tracing::trace!( elapsed_s = %__elapsed_s $($rest)* );
                }
            }
            __out
        })
    }};
}

/// Evt wrapper to allow timing traces.
#[derive(Clone, Debug)]
pub struct WrapEvtSender(pub event::DynHcP2pHandler);

impl event::HcP2pHandler for WrapEvtSender {
    fn handle_call_remote(
        &self,
        dna_hash: DnaHash,
        to_agent: AgentPubKey,
        zome_call_params_serialized: ExternIO,
        signature: Signature,
    ) -> BoxFut<'_, HolochainP2pResult<SerializedBytes>> {
        let byte_count = zome_call_params_serialized.0.len();
        timing_trace!(
            true,
            {
                self.0.handle_call_remote(
                    dna_hash,
                    to_agent,
                    zome_call_params_serialized,
                    signature,
                )
            },
            byte_count,
            a = "recv_call_remote",
        )
    }

    fn handle_remote_signal_direct(
        &self,
        dna_hash: DnaHash,
        to_agent: AgentPubKey,
        signal: Vec<u8>,
        from_agent: AgentPubKey,
        signature: Signature,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        let byte_count = signal.len();
        timing_trace!(
            true,
            {
                self.0
                    .handle_remote_signal_direct(dna_hash, to_agent, signal, from_agent, signature)
            },
            byte_count,
            a = "recv_remote_signal_direct",
        )
    }

    fn handle_publish(
        &self,
        dna_hash: DnaHash,
        ops: Vec<(DhtOp, bool)>,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        let op_count = ops.len();
        timing_trace!(
            true,
            {
                self.0.handle_publish(dna_hash, ops)
            }, %op_count, a = "recv_publish")
    }

    fn handle_get(
        &self,
        dna_hash: DnaHash,
        to_agent: AgentPubKey,
        dht_hash: holo_hash::AnyDhtHash,
    ) -> BoxFut<'_, HolochainP2pResult<WireOps>> {
        timing_trace!(
            true,
            { self.0.handle_get(dna_hash, to_agent, dht_hash) },
            a = "recv_get",
        )
    }

    fn handle_get_links(
        &self,
        dna_hash: DnaHash,
        to_agent: AgentPubKey,
        link_key: WireLinkKey,
        options: event::GetLinksOptions,
    ) -> BoxFut<'_, HolochainP2pResult<WireLinkOps>> {
        timing_trace!(
            true,
            {
                self.0
                    .handle_get_links(dna_hash, to_agent, link_key, options)
            },
            a = "recv_get_links",
        )
    }

    fn handle_count_links(
        &self,
        dna_hash: DnaHash,
        to_agent: AgentPubKey,
        query: WireLinkQuery,
    ) -> BoxFut<'_, HolochainP2pResult<CountLinksResponse>> {
        timing_trace!(
            true,
            { self.0.handle_count_links(dna_hash, to_agent, query) },
            a = "recv_count_links"
        )
    }

    fn handle_get_agent_activity(
        &self,
        dna_hash: DnaHash,
        to_agent: AgentPubKey,
        agent: AgentPubKey,
        query: ChainQueryFilter,
        options: event::GetActivityOptions,
    ) -> BoxFut<'_, HolochainP2pResult<AgentActivityResponse>> {
        timing_trace!(
            true,
            {
                self.0
                    .handle_get_agent_activity(dna_hash, to_agent, agent, query, options)
            },
            a = "recv_get_agent_activity",
        )
    }

    fn handle_must_get_agent_activity(
        &self,
        dna_hash: DnaHash,
        to_agent: AgentPubKey,
        agent: AgentPubKey,
        filter: ChainFilter,
    ) -> BoxFut<'_, HolochainP2pResult<MustGetAgentActivityResponse>> {
        timing_trace!(
            true,
            {
                self.0
                    .handle_must_get_agent_activity(dna_hash, to_agent, agent, filter)
            },
            a = "recv_must_get_agent_activity",
        )
    }

    fn handle_validation_receipts_received(
        &self,
        dna_hash: DnaHash,
        to_agent: AgentPubKey,
        receipts: ValidationReceiptBundle,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        timing_trace!(
            false,
            {
                self.0
                    .handle_validation_receipts_received(dna_hash, to_agent, receipts)
            },
            a = "recv_validation_receipt_received",
        )
    }

    fn handle_publish_countersign(
        &self,
        dna_hash: DnaHash,
        op: ChainOp,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        timing_trace!(
            true,
            { self.0.handle_publish_countersign(dna_hash, op) },
            a = "recv_publish_countersign"
        )
    }

    fn handle_countersigning_session_negotiation(
        &self,
        dna_hash: DnaHash,
        to_agent: AgentPubKey,
        message: event::CountersigningSessionNegotiationMessage,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        timing_trace!(
            false,
            {
                self.0
                    .handle_countersigning_session_negotiation(dna_hash, to_agent, message)
            },
            a = "recv_countersigning_session_negotiation"
        )
    }
}

type Respond = tokio::sync::oneshot::Sender<crate::wire::WireMessage>;

struct Pending {
    this: Weak<Mutex<Self>>,
    map: HashMap<u64, Respond>,
    /// Maps `msg_id` to the expected responder URL for outbound pings.
    /// Used to drop `PingRes` responses whose `from_peer` does not match
    /// the pinged URL, preventing latency poisoning via `msg_id` race.
    ping_expected: HashMap<u64, Url>,
}

impl Pending {
    fn register(&mut self, msg_id: u64, resp: Respond, timeout: Duration) {
        if let Some(this) = self.this.upgrade() {
            self.map.insert(msg_id, resp);
            tokio::task::spawn(async move {
                tokio::time::sleep(timeout).await;
                let _ = this.lock().unwrap().respond(msg_id);
            });
        }
    }

    /// Registers an outbound ping, recording the URL we expect the
    /// `PingRes` to come from. See [`Self::respond_ping`].
    fn register_ping(&mut self, msg_id: u64, expected_url: Url, resp: Respond, timeout: Duration) {
        self.ping_expected.insert(msg_id, expected_url);
        self.register(msg_id, resp, timeout);
    }

    fn respond(&mut self, msg_id: u64) -> Option<Respond> {
        self.ping_expected.remove(&msg_id);
        self.map.remove(&msg_id)
    }

    /// Resolves a `PingRes` only if `from_peer` matches the URL that was
    /// pinged for this `msg_id`. Drops the response otherwise.
    fn respond_ping(&mut self, msg_id: u64, from_peer: &Url) -> Option<Respond> {
        match self.ping_expected.remove(&msg_id) {
            Some(expected) if &expected == from_peer => self.map.remove(&msg_id),
            Some(expected) => {
                tracing::warn!(
                    ?msg_id,
                    %expected,
                    %from_peer,
                    "PingRes from unexpected peer, dropping"
                );
                None
            }
            None => None,
        }
    }
}

pub(crate) struct HolochainP2pActor {
    this: Weak<Self>,
    target_arc_factor: u32,
    compat: NetworkCompatParams,
    preflight: Arc<Mutex<Preflight>>,
    evt_sender: Arc<std::sync::OnceLock<WrapEvtSender>>,
    lair_client: holochain_keystore::MetaLairClient,
    kitsune: DynKitsune,
    space_overridable_kitsune2_config: Config,
    get_conductor_store: GetConductorStore,
    pending: Arc<Mutex<Pending>>,
    latency_service: PeerLatencyService,
    pruning_task_abort_handle: AbortHandle,
    request_timeout: Duration,
    incoming_request_concurrency_limit_semaphore: Arc<Semaphore>,
}

impl std::fmt::Debug for HolochainP2pActor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HolochainP2pActor").finish()
    }
}

const EVT_REG_ERR: &str = "event handler not registered";
/// Timeout for each individual ping request.
const PING_TIMEOUT: Duration = Duration::from_secs(5);

impl SpaceHandler for HolochainP2pActor {
    fn recv_notify(&self, from_peer: Url, space: SpaceId, data: bytes::Bytes) -> K2Result<()> {
        for msg in WireMessage::decode_batch(&data).map_err(|err| {
            K2Error::other_src("decode incoming holochain_p2p wire message batch", err)
        })? {
            // Check if received message type should be concurrency limited
            let is_incoming_request_concurrency_limited = matches!(
                msg,
                WireMessage::GetReq { .. }
                    | WireMessage::GetLinksReq { .. }
                    | WireMessage::CountLinksReq { .. }
                    | WireMessage::GetAgentActivityReq { .. }
                    | WireMessage::MustGetAgentActivityReq { .. }
            );

            if is_incoming_request_concurrency_limited {
                let Ok(permit) = self
                    .incoming_request_concurrency_limit_semaphore
                    .clone()
                    .try_acquire_owned()
                else {
                    // We have already reached our limit of concurrently handled authority requests, drop the incoming message.
                    tracing::debug!(?from_peer, ?space, "An incoming authority request message was received but we have already reached the limit of concurrently handled authority requests. The message will be ignored.");

                    // Record opentelemetry metric that request was ignored.
                    let dna_hash = DnaHash::from_k2_space(&space);
                    let attributes = vec![
                        opentelemetry::KeyValue::new("message_type", msg.as_ref().to_string()),
                        opentelemetry::KeyValue::new("dna_hash", format!("{dna_hash:?}")),
                    ];
                    p2p_handle_incoming_request_ignored_metric().add(1, &attributes);

                    continue;
                };

                self.handle_space_wire_message_received(
                    msg,
                    space.clone(),
                    from_peer.clone(),
                    Some(permit),
                );
            } else {
                self.handle_space_wire_message_received(
                    msg,
                    space.clone(),
                    from_peer.clone(),
                    None,
                );
            }
        }

        Ok(())
    }
}

impl kitsune2_api::KitsuneHandler for HolochainP2pActor {
    fn create_space(
        &self,
        _space: kitsune2_api::SpaceId,
        _config: Option<&Config>,
    ) -> BoxFut<'_, kitsune2_api::K2Result<kitsune2_api::DynSpaceHandler>> {
        Box::pin(async move {
            let this: Weak<dyn kitsune2_api::SpaceHandler> = self.this.clone();
            if let Some(this) = this.upgrade() {
                Ok(this)
            } else {
                Err(kitsune2_api::K2Error::other(
                    "HolochainP2pActor instance has been dropped",
                ))
            }
        })
    }

    fn preflight_gather_outgoing(&self, _peer_url: Url) -> BoxFut<'_, K2Result<bytes::Bytes>> {
        Box::pin(async move {
            self.preflight
                .lock()
                .unwrap()
                .encode(&self.compat)
                .map_err(|err| K2Error::other_src("Failed to encode outgoing preflight", err))
        })
    }

    fn preflight_validate_incoming(
        &self,
        _peer_url: Url,
        data: bytes::Bytes,
    ) -> BoxFut<'_, K2Result<()>> {
        Box::pin(async move {
            // decode the preflight that the remote sent us
            let rem = crate::wire::WirePreflightMessage::decode(&data)
                .map_err(|err| K2Error::other_src("Invalid remote preflight", err))?;

            // if the compats don't match, reject the connection
            if rem.compat != self.compat {
                return Err(K2Error::other(format!(
                    "Invalid remote preflight, wanted {:?}, got: {:?}",
                    self.compat, rem.compat
                )));
            }

            let mut agents = Vec::with_capacity(rem.agents.len());

            // decode the agents inline, so we can reject the connection
            // if they sent us bad agent data
            for agent in rem.agents {
                agents.push(AgentInfoSigned::decode(
                    &kitsune2_core::Ed25519Verifier,
                    agent.as_bytes(),
                )?);
            }

            // if they sent us agents, insert them into the store
            if !agents.is_empty() {
                let kitsune = self.kitsune.clone();
                for agent in agents {
                    let space = match kitsune.space_if_exists(agent.space.clone()).await {
                        None => continue,
                        Some(space) => space,
                    };
                    space.peer_store().insert(vec![agent.clone()]).await?;
                    if let Some(url) = agent.url.clone() {
                        self.latency_service.touch(url, space.clone());
                    }
                }
            }

            Ok(())
        })
    }
}

/// Local agent infos across all spaces and their lazily encoded outgoing preflight.
#[derive(Debug, Default)]
struct Preflight {
    agents: Vec<Arc<AgentInfoSigned>>,
    encoded: Option<bytes::Bytes>,
}

impl Preflight {
    fn update(&mut self, info: &Arc<AgentInfoSigned>) {
        let now = kitsune2_api::Timestamp::now();
        self.agents.retain(|cached| {
            cached.expires_at >= now && (cached.agent != info.agent || cached.space != info.space)
        });
        self.agents.push(info.clone());
        self.encoded = None;
    }

    fn encode(&mut self, compat: &NetworkCompatParams) -> HolochainP2pResult<bytes::Bytes> {
        if let Some(encoded) = &self.encoded {
            return Ok(encoded.clone());
        }

        let mut agents = Vec::with_capacity(self.agents.len());
        for info in &self.agents {
            agents.push(info.encode().inspect_err(|err| {
                tracing::warn!(
                    ?err,
                    agent = ?info.agent,
                    space = ?info.space,
                    "Failed to encode agent info for outgoing preflight"
                );
            })?);
        }
        let encoded = crate::wire::WirePreflightMessage {
            compat: compat.clone(),
            agents,
        }
        .encode()
        .inspect_err(|err| {
            tracing::warn!(?err, "Failed to encode outgoing preflight");
        })?;

        self.encoded = Some(encoded.clone());
        Ok(encoded)
    }
}

/// A wrapper for the default Bootstrap K2 module, so we can capture
/// the generated agent infos for publishing in the preflight.
#[derive(Debug)]
struct BootWrap {
    preflight: Arc<std::sync::Mutex<Preflight>>,
    orig: kitsune2_api::DynBootstrap,
}

impl kitsune2_api::Bootstrap for BootWrap {
    fn put(&self, info: Arc<AgentInfoSigned>) {
        self.preflight.lock().unwrap().update(&info);
        self.orig.put(info);
    }
}

/// This factory wraps the original bootstrap factory, generating
/// original bootstrap instances, and wrapping them with our wrapper.
#[derive(Debug)]
struct BootWrapFact {
    preflight: Arc<std::sync::Mutex<Preflight>>,
    orig: kitsune2_api::DynBootstrapFactory,
}

impl kitsune2_api::BootstrapFactory for BootWrapFact {
    fn default_config(&self, config: &mut Config) -> K2Result<()> {
        self.orig.default_config(config)
    }

    fn validate_config(&self, config: &Config) -> K2Result<()> {
        self.orig.validate_config(config)
    }

    fn create(
        &self,
        builder: Arc<Builder>,
        peer_store: DynPeerStore,
        space: SpaceId,
    ) -> BoxFut<'static, K2Result<DynBootstrap>> {
        let preflight = self.preflight.clone();
        let orig_fut = self.orig.create(builder, peer_store, space);
        Box::pin(async move {
            let orig = orig_fut.await?;
            let out: DynBootstrap = Arc::new(BootWrap { preflight, orig });
            Ok(out)
        })
    }
}

impl Drop for HolochainP2pActor {
    fn drop(&mut self) {
        self.pruning_task_abort_handle.abort();
    }
}

impl HolochainP2pActor {
    /// constructor
    pub async fn create(
        config: HolochainP2pConfig,
        lair_client: holochain_keystore::MetaLairClient,
    ) -> HolochainP2pResult<actor::DynHcP2p> {
        check_k2_init();

        let mut builder = kitsune2::default_builder();

        // The following are flags only used in tests
        #[cfg(feature = "test_utils")]
        {
            if config.disable_bootstrap {
                tracing::info!("Running with bootstrap disabled");
                builder.bootstrap = Arc::new(test::NoopBootstrapFactory);
            }
            if config.disable_gossip {
                tracing::info!("Running with gossip disabled");
                builder.gossip = Arc::new(test::NoopGossipFactory);
            }
            if config.disable_publish {
                tracing::info!("Running with publish disabled");
                builder.publish = Arc::new(test::NoopPublishFactory);
            }
        }

        builder.auth_material_bootstrap = config.auth_material_bootstrap;
        builder.auth_material_relay = config.auth_material_relay;

        let evt_sender = Arc::new(std::sync::OnceLock::new());

        if let ReportConfig::JsonLines(_) = &config.report {
            builder.report = HcReportFactory::create(lair_client.clone());
        }
        builder.blocks = Arc::new(HolochainBlocksFactory {
            getter: config.get_conductor_store.clone(),
        });
        builder.peer_meta_store = Arc::new(HolochainPeerMetaStoreFactory {
            getter: config.get_db_peer_meta.clone(),
        });
        builder.op_store = Arc::new(HolochainOpStoreFactory {
            getter: config.get_dht_store.clone(),
            handler: evt_sender.clone(),
        });
        let preflight = Arc::new(Mutex::new(Preflight::default()));

        // build with whatever bootstrap module is configured,
        // but wrap it in our bootstrap wrapper.
        builder.bootstrap = Arc::new(BootWrapFact {
            preflight: preflight.clone(),
            orig: builder.bootstrap,
        });

        // Load default configuration provided by the module factories.
        let builder = builder.with_default_config()?;

        #[cfg(feature = "test_utils")]
        {
            builder
                .config
                .set_module_config(&kitsune2_transport_iroh::IrohTransportModConfig {
                    iroh_transport: kitsune2_transport_iroh::IrohTransportConfig {
                        relay_allow_plain_text: true,
                        ..Default::default()
                    },
                })?;
            builder.config.set_module_config(
                &kitsune2_core::factories::CoreBootstrapModConfig {
                    core_bootstrap: kitsune2_core::factories::CoreBootstrapConfig {
                        backoff_min_ms: 1_000,
                        ..Default::default()
                    },
                },
            )?;
        }

        if let ReportConfig::JsonLines(hc_report) = config.report {
            builder
                .config
                .set_module_config(&hc_report::HcReportModConfig { hc_report })?;
        }

        // Then override any configuration values provided by the user and set kitsune2_config if `network_config` is `Some`.
        let mut space_overridable_kitsune2_config = Config::default();
        if let Some(network_config) = config.network_config {
            builder.config.set_module_config(&network_config)?;
            Self::kitsune2_overridable_params_from_value(
                &mut space_overridable_kitsune2_config,
                network_config,
            )?;
        }

        let pending = Arc::new_cyclic(|this| {
            Mutex::new(Pending {
                this: this.clone(),
                map: HashMap::new(),
                ping_expected: HashMap::new(),
            })
        });

        let kitsune = builder.build().await?;

        let kitsune2 = kitsune.clone();
        let db_getter = config.get_db_peer_meta.clone();
        let pruning_task_abort_handle = HolochainP2pActor::spawn_pruning_task(
            config.peer_meta_pruning_interval_ms,
            kitsune2,
            db_getter,
        );
        let ping_pending = pending.clone();
        let ping_fn: PingFn = Arc::new(move |space: DynSpace, url: Url| {
            let pending = Arc::clone(&ping_pending);
            Box::pin(async move { Self::send_ping(&space, &pending, url).await })
        });
        let latency_service = PeerLatencyService::new(ping_fn);

        Ok(Arc::new_cyclic(|this| Self {
            this: this.clone(),
            target_arc_factor: config.target_arc_factor,
            compat: config.compat,
            preflight,
            evt_sender,
            lair_client,
            kitsune,
            get_conductor_store: config.get_conductor_store.clone(),
            pending,
            latency_service,
            space_overridable_kitsune2_config,
            pruning_task_abort_handle,
            request_timeout: config.request_timeout,
            incoming_request_concurrency_limit_semaphore: Arc::new(Semaphore::new(
                config.incoming_request_concurrency_limit as usize,
            )),
        }))
    }

    /// Extract Kitsune2 [`Config`] from a [`serde_json::Value`].
    fn kitsune2_overridable_params_from_value(
        config: &mut Config,
        value: serde_json::Value,
    ) -> HolochainP2pResult<()> {
        // get `core_bootstrap` from config
        if let Ok(core_bootstrap_config) = serde_json::from_value::<
            kitsune2_core::factories::CoreBootstrapModConfig,
        >(value.clone())
        {
            config.set_module_config(&core_bootstrap_config)?;
        }

        // Capture Iroh's transport configuration.
        if let Ok(tx_config) =
            serde_json::from_value::<kitsune2_transport_iroh::IrohTransportModConfig>(value.clone())
        {
            config.set_module_config(&tx_config)?;
        }

        Ok(())
    }

    // Prunes expired URLs at an interval and checks the peer store for agent infos of unresponsive
    // URLs. If there is an updated agent info since the URL was marked unresponsive, the URL will
    // be pruned.
    fn spawn_pruning_task(
        interval_ms: u64,
        kitsune2: DynKitsune,
        db_getter: GetDbPeerMeta,
    ) -> AbortHandle {
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(interval_ms)).await;

                let spaces = kitsune2.list_spaces();
                let pruning_futs = spaces.into_iter().map(|space_id| {
                    let db_getter = db_getter.clone();
                    let kitsune2 = kitsune2.clone();
                    async move {
                        let Some(space) = kitsune2.clone().space_if_exists(space_id.clone()).await
                        else {
                            tracing::warn!("Cannot prune expired URLs from peer meta store for k2 space that does not exist with space id {space_id}");
                            return Ok::<_, HolochainP2pError>(());
                        };

                        let peer_store = space.peer_store().clone();
                        let db = db_getter(DnaHash::from_k2_space(&space_id)).await?;

                        // Prune any expired entries.
                        let prune_count = db.prune().await.map_err(HolochainP2pError::other)?;
                        tracing::debug!(
                            "Pruned {prune_count} expired rows from peer meta store"
                        );

                        // Get agent infos from peer store and compare if there are any up-to-date
                        // ones with any of the unresponsive URLs. That would indicate that the URL
                        // was unresponsive temporarily and has since become responsive again.
                        let agents = peer_store.get_all().await?;
                        let unresponsive_key =
                            format!("{KEY_PREFIX_ROOT}:{META_KEY_UNRESPONSIVE}");
                        let unresponsive_entries = db
                            .as_read()
                            .get_all_by_key(&unresponsive_key)
                            .await
                            .map_err(HolochainP2pError::other)?;

                        for (peer_url_str, meta_value) in unresponsive_entries {
                            let peer_url = Url::from_str(peer_url_str)
                                .map_err(HolochainP2pError::other)?;
                            let timestamp: kitsune2_api::Timestamp =
                                serde_json::from_slice(&meta_value)
                                    .map_err(HolochainP2pError::other)?;
                            if agents.iter().any(|agent| {
                                agent.url == Some(peer_url.clone())
                                    && agent.created_at > timestamp
                            }) {
                                db.delete(peer_url.as_str(), &unresponsive_key)
                                    .await
                                    .map_err(HolochainP2pError::other)?;
                                tracing::debug!(
                                    "Pruned {KEY_PREFIX_ROOT}:{META_KEY_UNRESPONSIVE} row for {peer_url} from peer meta store because we have newer agent info"
                                );
                            }
                        }

                        Ok::<_, HolochainP2pError>(())
                    }
                });
                let results = futures::future::join_all(pruning_futs).await;
                for err in results.into_iter().filter_map(Result::err) {
                    tracing::warn!("Pruning peer meta store failed: {err}");
                }
            }
        })
        .abort_handle()
    }

    async fn get_peers_for_location(
        &self,
        space: &DynSpace,
        loc: u32,
    ) -> HolochainP2pResult<Vec<(AgentPubKey, Url)>> {
        let agent_list = get_responsive_remote_agents_near_location(
            space.peer_store().clone(),
            space.local_agent_store().clone(),
            space.peer_meta_store().clone(),
            loc,
            1024,
        )
        .await?;

        Ok(agent_list
            .into_iter()
            .filter_map(|a| {
                // much less clear code-wise that way, clippy...
                #[allow(clippy::question_mark)]
                if a.url.is_none() {
                    return None;
                }
                if !a.storage_arc.contains(loc) {
                    return None;
                }
                Some((
                    AgentPubKey::from_k2_agent(&a.agent),
                    a.url.as_ref().unwrap().clone(),
                ))
            })
            .collect::<Vec<_>>())
    }

    /// Selects agents whose storage arcs contain the given location, using
    /// latency-weighted random selection to prefer lower-latency peers.
    ///
    /// Returns an error if failed to get peers or no peers are found.
    async fn get_peers_for_location_weighted(
        &self,
        tag: &'static str,
        space: &DynSpace,
        loc: u32,
        options: &NetworkRequestOptions,
    ) -> HolochainP2pResult<Vec<(AgentPubKey, Url)>> {
        let agents = self.get_peers_for_location(space, loc).await?;
        if agents.is_empty() {
            return Err(HolochainP2pError::NoPeersForLocation(
                String::from(tag),
                loc,
            ));
        }

        // Touch all peer URLs so the latency service tracks them.
        for (_, url) in &agents {
            self.latency_service.touch(url.clone(), space.clone());
        }

        // Deduplicate by URL, run weighted selection, then map back to
        // (AgentPubKey, Url) pairs.
        let url_to_agent: HashMap<Url, AgentPubKey> =
            agents
                .iter()
                .fold(HashMap::new(), |mut by_url, (agent, url)| {
                    by_url.entry(url.clone()).or_insert_with(|| agent.clone());
                    by_url
                });
        let unique_urls: Vec<Url> = url_to_agent.keys().cloned().collect();

        let selected_urls = {
            let store = self.latency_service.store();
            let data = store.lock().expect("latency data lock poisoned");
            crate::weighted_selection::select_weighted_urls(
                &data,
                &unique_urls,
                options.remote_agent_count as usize,
            )
        };

        // `select_weighted_urls` filters out URLs with failed pings; if every
        // candidate has failed pings we treat this as no peers available.
        if selected_urls.is_empty() {
            return Err(HolochainP2pError::NoPeersForLocation(
                String::from(tag),
                loc,
            ));
        }

        let selected = selected_urls
            .into_iter()
            .filter_map(|url| url_to_agent.get(&url).map(|agent| (agent.clone(), url)))
            .collect();

        Ok(selected)
    }

    /// Check whether a message should be bridged locally to some other agent on this node.
    ///
    /// Checks whether this message is destined for our own URL.
    fn should_bridge(&self, space: &DynSpace, to_url: Url) -> bool {
        space.current_url() == Some(to_url)
    }

    async fn send_notify(
        &self,
        space: &DynSpace,
        to_url: Url,
        req: WireMessage,
    ) -> HolochainP2pResult<()> {
        let req = WireMessage::encode_batch(&[&req])?;
        space.send_notify(to_url, req).await?;
        Ok(())
    }

    async fn send_notify_response(
        &self,
        space_id: SpaceId,
        to_url: Url,
        msg_id: u64,
        res: WireMessage,
    ) -> HolochainP2pResult<()> {
        let space = self
            .kitsune
            .space_if_exists(space_id)
            .await
            .ok_or_else(|| HolochainP2pError::other("no such space"))?;

        if self.should_bridge(&space, to_url.clone()) {
            let r = self.pending.lock().unwrap().map.remove(&msg_id);
            if let Some(r) = r {
                if let Err(err) = r.send(res) {
                    tracing::warn!(?err, "Failed to send bridged response");
                }
            } else {
                tracing::warn!("Attempt to bridge response for unknown msg_id: {msg_id}");
            }
        } else {
            self.send_notify(&space, to_url, res).await?;
        }

        Ok(())
    }

    async fn send_request<O, C>(
        &self,
        tag: &'static str,
        space: &DynSpace,
        to_url: Url,
        msg_id: u64,
        req: WireMessage,
        dna_hash: DnaHash,
        options: NetworkRequestOptions,
        zome_call_origin: Option<(ZomeName, FunctionName)>,
        cb: C,
    ) -> HolochainP2pResult<O>
    where
        C: FnOnce(WireMessage) -> HolochainP2pResult<O>,
    {
        let req = WireMessage::encode_batch(&[&req])?;

        let timeout = match options.timeout_ms {
            Some(ms) => Duration::from_millis(ms),
            None => self.request_timeout,
        };

        let (s, r) = tokio::sync::oneshot::channel();
        self.pending.lock().unwrap().register(msg_id, s, timeout);

        let start = std::time::Instant::now();

        if self.should_bridge(space, to_url.clone()) {
            // Note that while bridging is placed here to be supported in the general case, it is only
            // used for the `CallRemote` case. It doesn't make sense to bridge network requests for
            // data, or countersigning messages.
            // For this to work, the request handler must call `send_notify_response`, which will
            // handle relaying the response back to the original sender.

            self.recv_notify(to_url.clone(), dna_hash.to_k2_space(), req)?;
        } else {
            space.send_notify(to_url.clone(), req).await?;
        }

        let record_metric = |error: bool, zome_call_origin: Option<(ZomeName, FunctionName)>| {
            let mut attributes = vec![
                opentelemetry::KeyValue::new("dna_hash", format!("{dna_hash:?}")),
                opentelemetry::KeyValue::new("tag", tag),
                opentelemetry::KeyValue::new("error", error),
            ];
            if let Some((zome, function)) = zome_call_origin {
                attributes.push(opentelemetry::KeyValue::new("zome", zome.to_string()));
                attributes.push(opentelemetry::KeyValue::new("fn", function.to_string()));
            }
            p2p_outgoing_request_duration_metric()
                .record(start.elapsed().as_secs_f64(), &attributes);
        };

        match r.await {
            Err(_) => {
                record_metric(true, zome_call_origin);

                Err(HolochainP2pError::other(format!(
                    "{tag} response channel dropped: likely response timeout"
                )))
            }
            Ok(resp) => {
                let is_err = matches!(resp, WireMessage::ErrorRes { .. });
                record_metric(is_err, zome_call_origin);

                cb(resp)
            }
        }
    }

    /// Sends a single [`PingReq`](WireMessage::PingReq) to a peer and
    /// returns the measured round-trip time, or `None` on failure/timeout.
    async fn send_ping(
        space: &DynSpace,
        pending: &Arc<Mutex<Pending>>,
        to_url: Url,
    ) -> Option<Duration> {
        let (msg_id, req) = WireMessage::ping_req();
        let req = WireMessage::encode_batch(&[&req]).ok()?;

        let (sender, receiver) = tokio::sync::oneshot::channel();
        pending
            .lock()
            .expect("pending lock poisoned")
            .register_ping(msg_id, to_url.clone(), sender, PING_TIMEOUT);

        let start = std::time::Instant::now();
        if space.send_notify(to_url, req).await.is_err() {
            return None;
        }

        match receiver.await {
            Ok(WireMessage::PingRes { .. }) => Some(start.elapsed()),
            _ => None,
        }
    }

    async fn inform_ops_stored(
        &self,
        space_id: SpaceId,
        ops: Vec<StoredOp>,
    ) -> HolochainP2pResult<()> {
        self.kitsune
            .space_if_exists(space_id.clone())
            .await
            .ok_or(HolochainP2pError::K2SpaceNotFound(space_id))?
            .inform_ops_stored(ops)
            .await
            .map_err(HolochainP2pError::K2Error)
    }

    /// Apply [`CellConfigOverrides`] to the current Kitsune2 [`Config`], returning
    /// a new [`Config`] with the overrides applied, if any overrides were needed.
    fn space_config_override(
        &self,
        space_overrides: CellConfigOverrides,
    ) -> HolochainP2pResult<Option<Config>> {
        let mut override_needed = false;
        let config = self.space_overridable_kitsune2_config.clone();
        if let Some(bootstrap_url) = space_overrides.bootstrap_url.as_ref() {
            // get current bootstrap config and override server_url
            let mut core_bootstrap_config: kitsune2_core::factories::CoreBootstrapModConfig =
                config.get_module_config().unwrap_or_default();
            core_bootstrap_config.core_bootstrap.server_url = Some(bootstrap_url.clone());
            config.set_module_config(&core_bootstrap_config)?;
            override_needed = true;
        }
        if let Some(auth_material) = space_overrides.base64_auth_material.as_ref() {
            // get current bootstrap config and override auth_material_base64
            let mut core_bootstrap_config: kitsune2_core::factories::CoreBootstrapModConfig =
                config.get_module_config().unwrap_or_default();
            core_bootstrap_config.core_bootstrap.auth_material_base64 = Some(auth_material.clone());
            config.set_module_config(&core_bootstrap_config)?;
            override_needed = true;
        }

        if let Some(relay_url) = space_overrides.relay_url.as_ref() {
            // get current iroh transport config and override relay_url
            let mut iroh_transport_config: kitsune2_transport_iroh::IrohTransportModConfig =
                config.get_module_config().unwrap_or_default();
            iroh_transport_config.iroh_transport.relay_url = Some(relay_url.clone());
            // Kitsune reads auth_material_relay_base64 only from a per-space
            // override. The conductor binds that credential to the relay URL
            // it was configured next to; do not invent one from bootstrap
            // auth here. A merged relay URL may name a different relay, and
            // the bootstrap secret must not be sent there.
            if let Some(relay_auth) = space_overrides.base64_relay_auth_material.clone() {
                iroh_transport_config
                    .iroh_transport
                    .auth_material_relay_base64 = Some(relay_auth);
            }
            // The override is a whole module config. Its default
            // relay_allow_plain_text=false would clear the flag the test
            // transport set, and Kitsune would reject a local http relay.
            #[cfg(feature = "test_utils")]
            {
                iroh_transport_config.iroh_transport.relay_allow_plain_text = true;
            }
            config.set_module_config(&iroh_transport_config)?;
            override_needed = true;
        }

        if override_needed {
            Ok(Some(config))
        } else {
            Ok(None)
        }
    }

    /// Handling incoming wire message for space
    fn handle_space_wire_message_received(
        &self,
        msg: WireMessage,
        space_id: SpaceId,
        from_peer: Url,
        permit: Option<OwnedSemaphorePermit>,
    ) {
        // NOTE: spawning a task here could lead to memory issues
        //       in the case of DoS messaging, consider some kind
        //       of queue or semaphore.

        let evt_sender = self.evt_sender.clone();
        let kitsune = self.kitsune.clone();
        let pending = self.pending.clone();
        let this = self.this.clone();
        tokio::task::spawn(async move {
            use crate::event::HcP2pHandler;
            use crate::wire::WireMessage::*;

            // Ensure permit is dropped when this thread is dropped.
            let _permit = permit;

            let start = std::time::Instant::now();
            let dna_hash = DnaHash::from_k2_space(&space_id);
            let dna_hash_cloned = dna_hash.clone();
            let message_type = msg.as_ref().to_string();
            let record_incoming_request_duration =
                |additional_attributes: &[opentelemetry::KeyValue]| {
                    let mut attributes = Vec::with_capacity(additional_attributes.len() + 2);
                    attributes.push(opentelemetry::KeyValue::new("message_type", message_type));
                    attributes.push(opentelemetry::KeyValue::new(
                        "dna_hash",
                        format!("{dna_hash_cloned:?}"),
                    ));
                    attributes.extend_from_slice(additional_attributes);
                    p2p_handle_incoming_request_duration_metric()
                        .record(start.elapsed().as_secs_f64(), &attributes);
                };
            match msg {
                ErrorRes { msg_id, .. }
                | CallRemoteRes { msg_id, .. }
                | GetRes { msg_id, .. }
                | GetLinksRes { msg_id, .. }
                | CountLinksRes { msg_id, .. }
                | GetAgentActivityRes { msg_id, .. }
                | MustGetAgentActivityRes { msg_id, .. }
                | SendValidationReceiptsRes { msg_id } => {
                    if let Some(resp) = pending.lock().unwrap().respond(msg_id) {
                        let _ = resp.send(msg);
                    }
                    record_incoming_request_duration(&[]);
                }
                PingRes { msg_id } => {
                    // Only resolve PingRes if the responder URL matches the
                    // peer we pinged — otherwise a racing peer could poison
                    // the RTT recorded for the target URL.
                    if let Some(resp) = pending.lock().unwrap().respond_ping(msg_id, &from_peer) {
                        let _ = resp.send(msg);
                    }
                    record_incoming_request_duration(&[]);
                }
                CallRemoteReq {
                    msg_id,
                    to_agent,
                    zome_call_params_serialized,
                    signature,
                } => {
                    let resp = match evt_sender
                        .get()
                        .ok_or_else(|| HolochainP2pError::other(EVT_REG_ERR))?
                        .handle_call_remote(
                            dna_hash,
                            to_agent.clone(),
                            zome_call_params_serialized,
                            signature,
                        )
                        .await
                    {
                        Ok(response) => CallRemoteRes { msg_id, response },
                        Err(err) => ErrorRes {
                            msg_id,
                            error: format!("{err:?}"),
                        },
                    };

                    if let Some(this) = this.upgrade() {
                        if let Err(err) = this
                            .send_notify_response(space_id, from_peer, msg_id, resp)
                            .await
                        {
                            tracing::debug!(?err, "Error sending call remote response");
                        }
                    } else {
                        tracing::debug!("HolochainP2pActor has been dropped");
                    }
                    record_incoming_request_duration(&[opentelemetry::KeyValue::new(
                        "to_agent",
                        format!("{to_agent:?}"),
                    )]);
                }
                GetReq {
                    msg_id,
                    to_agent,
                    dht_hash,
                } => {
                    let resp = match evt_sender
                        .get()
                        .ok_or_else(|| HolochainP2pError::other(EVT_REG_ERR))?
                        .handle_get(dna_hash, to_agent.clone(), dht_hash)
                        .await
                    {
                        Ok(response) => GetRes { msg_id, response },
                        Err(err) => ErrorRes {
                            msg_id,
                            error: format!("{err:?}"),
                        },
                    };
                    let resp = crate::wire::WireMessage::encode_batch(&[&resp])?;
                    if let Err(err) = kitsune
                        .space_if_exists(space_id)
                        .await
                        .ok_or_else(|| HolochainP2pError::other("no such space"))?
                        .send_notify(from_peer, resp)
                        .await
                    {
                        tracing::debug!(?err, "Error sending get response");
                    }
                    record_incoming_request_duration(&[opentelemetry::KeyValue::new(
                        "to_agent",
                        format!("{to_agent:?}"),
                    )]);
                }
                GetLinksReq {
                    msg_id,
                    to_agent,
                    link_key,
                    options,
                } => {
                    let resp = match evt_sender
                        .get()
                        .ok_or_else(|| HolochainP2pError::other(EVT_REG_ERR))?
                        .handle_get_links(dna_hash, to_agent.clone(), link_key, options)
                        .await
                    {
                        Ok(response) => GetLinksRes { msg_id, response },
                        Err(err) => ErrorRes {
                            msg_id,
                            error: format!("{err:?}"),
                        },
                    };
                    let resp = crate::wire::WireMessage::encode_batch(&[&resp])?;
                    if let Err(err) = kitsune
                        .space_if_exists(space_id)
                        .await
                        .ok_or_else(|| HolochainP2pError::other("no such space"))?
                        .send_notify(from_peer, resp)
                        .await
                    {
                        tracing::debug!(?err, "Error sending get_links response");
                    }
                    record_incoming_request_duration(&[opentelemetry::KeyValue::new(
                        "to_agent",
                        format!("{to_agent:?}"),
                    )]);
                }
                CountLinksReq {
                    msg_id,
                    to_agent,
                    query,
                } => {
                    let resp = match evt_sender
                        .get()
                        .ok_or_else(|| HolochainP2pError::other(EVT_REG_ERR))?
                        .handle_count_links(dna_hash, to_agent.clone(), query)
                        .await
                    {
                        Ok(response) => CountLinksRes { msg_id, response },
                        Err(err) => ErrorRes {
                            msg_id,
                            error: format!("{err:?}"),
                        },
                    };
                    let resp = crate::wire::WireMessage::encode_batch(&[&resp])?;
                    if let Err(err) = kitsune
                        .space_if_exists(space_id)
                        .await
                        .ok_or_else(|| HolochainP2pError::other("no such space"))?
                        .send_notify(from_peer, resp)
                        .await
                    {
                        tracing::debug!(?err, "Error sending count_links response");
                    }
                    record_incoming_request_duration(&[opentelemetry::KeyValue::new(
                        "to_agent",
                        format!("{to_agent:?}"),
                    )]);
                }
                GetAgentActivityReq {
                    msg_id,
                    to_agent,
                    agent,
                    query,
                    options,
                } => {
                    let resp = match evt_sender
                        .get()
                        .ok_or_else(|| HolochainP2pError::other(EVT_REG_ERR))?
                        .handle_get_agent_activity(
                            dna_hash,
                            to_agent.clone(),
                            agent.clone(),
                            query,
                            options,
                        )
                        .await
                    {
                        Ok(response) => GetAgentActivityRes { msg_id, response },
                        Err(err) => ErrorRes {
                            msg_id,
                            error: format!("{err:?}"),
                        },
                    };
                    let resp = crate::wire::WireMessage::encode_batch(&[&resp])?;
                    if let Err(err) = kitsune
                        .space_if_exists(space_id)
                        .await
                        .ok_or_else(|| HolochainP2pError::other("no such space"))?
                        .send_notify(from_peer, resp)
                        .await
                    {
                        tracing::debug!(?err, "Error sending get_agent_activity response");
                    }
                    record_incoming_request_duration(&[
                        opentelemetry::KeyValue::new("to_agent", format!("{to_agent:?}")),
                        opentelemetry::KeyValue::new("agent", format!("{agent:?}")),
                    ]);
                }
                MustGetAgentActivityReq {
                    msg_id,
                    to_agent,
                    agent,
                    filter,
                } => {
                    let resp = match evt_sender
                        .get()
                        .ok_or_else(|| HolochainP2pError::other(EVT_REG_ERR))?
                        .handle_must_get_agent_activity(
                            dna_hash,
                            to_agent.clone(),
                            agent.clone(),
                            filter,
                        )
                        .await
                    {
                        Ok(response) => MustGetAgentActivityRes { msg_id, response },
                        Err(err) => ErrorRes {
                            msg_id,
                            error: format!("{err:?}"),
                        },
                    };
                    let resp = crate::wire::WireMessage::encode_batch(&[&resp])?;
                    if let Err(err) = kitsune
                        .space_if_exists(space_id)
                        .await
                        .ok_or_else(|| HolochainP2pError::other("no such space"))?
                        .send_notify(from_peer, resp)
                        .await
                    {
                        tracing::debug!(?err, "Error sending must_get_agent_activity response");
                    }
                    record_incoming_request_duration(&[
                        opentelemetry::KeyValue::new("to_agent", format!("{to_agent:?}")),
                        opentelemetry::KeyValue::new("agent", format!("{agent:?}")),
                    ]);
                }
                SendValidationReceiptsReq {
                    msg_id,
                    to_agent,
                    receipts,
                } => {
                    let resp = match evt_sender
                        .get()
                        .ok_or_else(|| HolochainP2pError::other(EVT_REG_ERR))?
                        .handle_validation_receipts_received(dna_hash, to_agent.clone(), receipts)
                        .await
                    {
                        Ok(_) => SendValidationReceiptsRes { msg_id },
                        Err(err) => ErrorRes {
                            msg_id,
                            error: format!("{err:?}"),
                        },
                    };
                    let resp = crate::wire::WireMessage::encode_batch(&[&resp])?;
                    if let Err(err) = kitsune
                        .space_if_exists(space_id)
                        .await
                        .ok_or_else(|| HolochainP2pError::other("no such space"))?
                        .send_notify(from_peer, resp)
                        .await
                    {
                        tracing::debug!(?err, "Error sending send_validation_receipts response");
                    }
                    record_incoming_request_duration(&[opentelemetry::KeyValue::new(
                        "to_agent",
                        format!("{to_agent:?}"),
                    )]);
                }
                PingReq { msg_id } => {
                    let resp = crate::wire::WireMessage::ping_res(msg_id);
                    let resp = crate::wire::WireMessage::encode_batch(&[&resp])?;
                    if let Err(err) = kitsune
                        .space_if_exists(space_id)
                        .await
                        .ok_or_else(|| HolochainP2pError::other("no such space"))?
                        .send_notify(from_peer, resp)
                        .await
                    {
                        tracing::debug!(?err, "Error sending ping response");
                    }
                    record_incoming_request_duration(&[]);
                }
                RemoteSignalEvt {
                    to_agent,
                    zome_call_params_serialized,
                    signature,
                } => {
                    // remote signals are fire-and-forget
                    // so it's safe to ignore the response
                    let _response = evt_sender
                        .get()
                        .ok_or_else(|| HolochainP2pError::other(EVT_REG_ERR))?
                        .handle_call_remote(
                            dna_hash.clone(),
                            to_agent.clone(),
                            zome_call_params_serialized,
                            signature,
                        )
                        .await;
                    record_incoming_request_duration(&[opentelemetry::KeyValue::new(
                        "to_agent",
                        format!("{to_agent:?}"),
                    )]);
                    p2p_recv_remote_signal_metric().add(
                        1,
                        &[opentelemetry::KeyValue::new(
                            "dna_hash",
                            dna_hash.to_string(),
                        )],
                    );
                }
                RemoteSignalDirectEvt {
                    to_agent,
                    signal,
                    from_agent,
                    signature,
                } => {
                    let _response = evt_sender
                        .get()
                        .ok_or_else(|| HolochainP2pError::other(EVT_REG_ERR))?
                        .handle_remote_signal_direct(
                            dna_hash.clone(),
                            to_agent.clone(),
                            signal,
                            from_agent,
                            signature,
                        )
                        .await;
                    record_incoming_request_duration(&[opentelemetry::KeyValue::new(
                        "to_agent",
                        format!("{to_agent:?}"),
                    )]);
                    p2p_recv_remote_signal_direct_metric().add(
                        1,
                        &[opentelemetry::KeyValue::new(
                            "dna_hash",
                            dna_hash.to_string(),
                        )],
                    );
                }
                PublishCountersignEvt { op } => {
                    evt_sender
                        .get()
                        .ok_or_else(|| HolochainP2pError::other(EVT_REG_ERR))?
                        .handle_publish_countersign(dna_hash, op)
                        .await?;
                    record_incoming_request_duration(&[]);
                }
                CountersigningSessionNegotiationEvt { to_agent, message } => {
                    evt_sender
                        .get()
                        .ok_or_else(|| HolochainP2pError::other(EVT_REG_ERR))?
                        .handle_countersigning_session_negotiation(
                            dna_hash,
                            to_agent.clone(),
                            message,
                        )
                        .await?;
                    record_incoming_request_duration(&[opentelemetry::KeyValue::new(
                        "to_agent",
                        format!("{to_agent:?}"),
                    )]);
                }
            }

            HolochainP2pResult::Ok(())
        });
    }
}

macro_rules! timing_trace_out {
    ($res:ident, $start:ident, $($rest:tt)*) => {
        match &$res {
            Ok(_) => {
                tracing::trace!(
                    target: "NETAUDIT",
                    m = "holochain_p2p",
                    r = "ok",
                    elapsed_s = $start.elapsed().as_secs_f64(),
                    $($rest)*
                );
            }
            Err(err) => {
                tracing::trace!(
                    target: "NETAUDIT",
                    m = "holochain_p2p",
                    ?err,
                    elapsed_s = $start.elapsed().as_secs_f64(),
                    $($rest)*
                );
            }
        }
    };
}

/// Select the first successful response that has non-empty data.
///
/// Await all of the futures at once and return one of (in order of priority):
/// 1. The first valid, non-empty response, as deemed by the `is_empty` function.
/// 2. The last valid but empty response, once all futures have completed.
/// 3. The last error if none of the futures produce a valid response.
///
/// Note: If one or more futures do not produce a response, thus time out, and one or more produce
/// a valid but empty response, an empty response will not be returned until all the futures
/// complete, including the ones that timeout.
async fn select_ok_non_empty<I, O>(futures: I, is_empty: fn(&O) -> bool) -> HolochainP2pResult<O>
where
    I: IntoIterator,
    I::Item: Future<Output = HolochainP2pResult<O>> + Unpin,
{
    let mut futures: Vec<_> = futures.into_iter().collect();
    let mut best_response = None;
    loop {
        let (out, _, remaining): (HolochainP2pResult<O>, _, _) =
            futures::future::select_all(futures).await;

        if let Ok(ops) = out.as_ref() {
            if is_empty(ops) {
                if remaining.is_empty() {
                    // Valid but empty response. And there are no more so just return it.
                    return out;
                }

                // Valid but empty response. Save it in case we don't get a better one.
                best_response = Some(out);
            } else {
                // First valid, non-empty response so just return it.
                return out;
            }
        } else if remaining.is_empty() {
            // No valid, non-empty response received so return the last non-empty response, if we
            // have one, otherwise return the last error.
            return best_response.unwrap_or(out);
        }

        futures = remaining;
    }
}

/// Collects non-empty responses from `futures` until `required_responses`
/// have arrived, returning as soon as that threshold is met so one slow
/// peer cannot stall an operation whose threshold is already reached.
///
/// Failed futures are logged and skipped. Responses for which `is_empty`
/// returns true are discarded and do not count towards the threshold: an
/// "I hold nothing" answer contributes no data to the caller. This
/// mirrors [`select_ok_non_empty`], except that all `required_responses`
/// winners are returned instead of just the first.
///
/// Fails with [`HolochainP2pError::InsufficientResponses`] when the
/// threshold cannot be met, either because every future completed
/// without enough non-empty responses or because `timeout` elapsed
/// first. Fewer `futures` than `required_responses` fail immediately,
/// without waiting for the timeout. Note that the error's `received`
/// count only covers non-empty responses: empty and failed responses
/// are excluded, and futures still pending when the threshold becomes
/// unreachable are abandoned without being counted.
async fn gather_required_responses<I, O>(
    tag: &'static str,
    futures: I,
    required_responses: usize,
    timeout: Duration,
    is_empty: fn(&O) -> bool,
) -> HolochainP2pResult<Vec<O>>
where
    I: IntoIterator,
    I::Item: Future<Output = HolochainP2pResult<O>> + Unpin,
{
    let mut futures = futures
        .into_iter()
        .collect::<futures::stream::FuturesUnordered<_>>();
    let mut responses = Vec::with_capacity(required_responses);
    let mut empty_count = 0_usize;
    let mut failed_count = 0_usize;

    // A single overall deadline for the gather; per-peer requests carry
    // their own timeout inside each future.
    let gather = async {
        while responses.len() < required_responses {
            if futures.len() < required_responses - responses.len() {
                // Not enough pending futures left to ever meet the threshold.
                break;
            }

            match futures::StreamExt::next(&mut futures).await {
                // A peer responded with data.
                Some(Ok(response)) if !is_empty(&response) => responses.push(response),
                // A peer responded without holding anything; it contributes
                // nothing towards the threshold.
                Some(Ok(_)) => empty_count += 1,
                // A peer failed or timed out individually; wait for the rest.
                Some(Err(err)) => {
                    failed_count += 1;
                    tracing::debug!(?err, tag, "peer request failed during multi gather");
                }
                // All futures have completed.
                None => break,
            }
        }
    };
    // The timeout result is deliberately unused: hitting the deadline is
    // just another way for the gather to stop short of the threshold,
    // which the check below reports.
    let _ = tokio::time::timeout(timeout, gather).await;

    if responses.len() < required_responses {
        tracing::debug!(
            tag,
            non_empty = responses.len(),
            empty = empty_count,
            failed = failed_count,
            pending = futures.len(),
            required = required_responses,
            "insufficient non-empty responses during multi gather"
        );
        return Err(HolochainP2pError::InsufficientResponses {
            operation: tag.to_string(),
            received: responses.len(),
            required: required_responses,
        });
    }

    Ok(responses)
}

impl actor::HcP2p for HolochainP2pActor {
    #[cfg(feature = "test_utils")]
    fn test_kitsune(&self) -> &DynKitsune {
        &self.kitsune
    }

    fn close(&self) -> BoxFut<'_, ()> {
        Box::pin(async move {
            // Background tasks go first so nothing keeps a space alive
            // once kitsune releases them.
            self.pruning_task_abort_handle.abort();
            self.latency_service.close();
            self.kitsune.close().await;
        })
    }

    fn peer_store(&self, dna_hash: DnaHash) -> BoxFut<'_, HolochainP2pResult<DynPeerStore>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            Ok(self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id))?
                .peer_store()
                .clone())
        })
    }

    fn register_handler(
        &self,
        handler: event::DynHcP2pHandler,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        Box::pin(async move {
            if let Some(this) = self.this.upgrade() {
                self.evt_sender
                    .set(WrapEvtSender(handler))
                    .map_err(|_| HolochainP2pError::other("handler already set"))?;

                self.kitsune.register_handler(this).await?;

                Ok(())
            } else {
                Err(HolochainP2pError::other(
                    "arc wrapping hc_p2p no longer valid",
                ))
            }
        })
    }

    fn join(
        &self,
        dna_hash: DnaHash,
        agent_pub_key: AgentPubKey,
        _maybe_agent_info: Option<AgentInfoSigned>,
        config_override: Option<CellConfigOverrides>,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        Box::pin(async move {
            let config_override = match config_override {
                Some(overrides) => self.space_config_override(overrides)?,
                None => None,
            };

            // Create k2 space with config override.
            //
            // This is the only time the space is created,
            // all other calls to get a space should use `space_if_exists`.
            let space = self
                .kitsune
                .space(dna_hash.to_k2_space(), config_override)
                .await?;

            let local_agent: DynLocalAgent = Arc::new(HolochainP2pLocalAgent::new(
                agent_pub_key,
                kitsune2_api::DhtArc::FULL,
                self.target_arc_factor,
                self.lair_client.clone(),
            ));

            space.local_agent_join(local_agent).await?;
            Ok(())
        })
    }

    fn leave(
        &self,
        dna_hash: DnaHash,
        agent_pub_key: AgentPubKey,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            if let Some(space) = self.kitsune.space_if_exists(space_id.clone()).await {
                space.local_agent_leave(agent_pub_key.to_k2_agent()).await;

                // If there are no more local agents in this space, then the space can be removed.
                if space
                    .local_agent_store()
                    .get_all()
                    .await
                    .is_ok_and(|agents| agents.is_empty())
                {
                    drop(space);
                    if let Err(err) = self.kitsune.remove_space(space_id).await {
                        tracing::warn!(?err, "Failed to remove space after last agent left");
                    }
                }
            } else {
                tracing::warn!("Cannot leave space that does not exist with space id {space_id}.");
            }

            Ok(())
        })
    }

    fn new_integrated_data(
        &self,
        space_id: SpaceId,
        ops: Vec<StoredOp>,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        Box::pin(async move { self.inform_ops_stored(space_id, ops).await })
    }

    fn call_remote(
        &self,
        dna_hash: DnaHash,
        to_agent: AgentPubKey,
        zome_call_params_serialized: ExternIO,
        signature: Signature,
        zome_call_origin: Option<(ZomeName, FunctionName)>,
    ) -> BoxFut<'_, HolochainP2pResult<SerializedBytes>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id))?;

            let byte_count = zome_call_params_serialized.0.len();

            let to_url = space
                .peer_store()
                .get(to_agent.to_k2_agent())
                .await?
                .and_then(|i| i.url.clone())
                .ok_or_else(|| HolochainP2pError::other("call_remote: no url for peer"))?;

            let (msg_id, req) =
                WireMessage::call_remote_req(to_agent, zome_call_params_serialized, signature);

            let start = std::time::Instant::now();

            let out = self
                .send_request(
                    "call_remote",
                    &space,
                    to_url,
                    msg_id,
                    req,
                    dna_hash,
                    NetworkRequestOptions::default(),
                    zome_call_origin,
                    |res| match res {
                        crate::wire::WireMessage::CallRemoteRes { response, .. } => Ok(response),
                        _ => Err(HolochainP2pError::other(format!(
                            "invalid response to call_remote: {res:?}"
                        ))),
                    },
                )
                .await;

            timing_trace_out!(out, start, byte_count, a = "send_call_remote");

            out
        })
    }

    fn send_remote_signal(
        &self,
        dna_hash: DnaHash,
        target_payload_list: Vec<(AgentPubKey, ExternIO, Signature)>,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id.clone()))?;

            let byte_count: usize = target_payload_list.iter().map(|(_, p, _)| p.0.len()).sum();

            let mut all = Vec::with_capacity(target_payload_list.len());

            for (to_agent, payload, signature) in target_payload_list {
                let to_agent_id = to_agent.to_k2_agent();
                let to_url = match space
                    .peer_store()
                    .get(to_agent_id)
                    .await?
                    .and_then(|i| i.url.clone())
                {
                    Some(to_url) => to_url,
                    None => continue,
                };

                let req = WireMessage::remote_signal_evt(to_agent.clone(), payload, signature);

                let wire_msg = WireMessage::encode_batch(&[&req]).inspect_err(|err| {
                    tracing::error!(?err, "Failed to encode remote signal as a batch message")
                })?;

                if self.should_bridge(&space, to_url.clone()) {
                    if let Err(err) = self.recv_notify(to_url, space_id.clone(), wire_msg) {
                        tracing::debug!(?err, "send_remote_signal failed to bridge call");
                    }
                } else {
                    all.push(async {
                        if let Err(err) = self.send_notify(&space, to_url, req).await {
                            tracing::debug!(?err, "send_remote_signal failed");
                        }
                    });
                }
            }

            let start = std::time::Instant::now();

            if !all.is_empty() {
                // errors handled in individual futures
                let _ = futures::future::join_all(all).await;
            }

            let out = Ok(());

            timing_trace_out!(out, start, byte_count, a = "send_remote_signal");

            out
        })
    }

    fn send_remote_signal_direct(
        &self,
        dna_hash: DnaHash,
        agents: Vec<AgentPubKey>,
        signal: Vec<u8>,
        from_agent: AgentPubKey,
        signature: Signature,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id.clone()))?;

            let mut all = Vec::with_capacity(agents.len());

            for agent in agents {
                let agent_id = agent.to_k2_agent();
                let to_url = match space
                    .peer_store()
                    .get(agent_id)
                    .await?
                    .and_then(|i| i.url.clone())
                {
                    Some(to_url) => to_url,
                    None => continue,
                };

                let req = WireMessage::remote_signal_direct_evt(
                    agent.clone(),
                    signal.clone(),
                    from_agent.clone(),
                    signature.clone(),
                );

                if self.should_bridge(&space, to_url.clone()) {
                    let wire_msg = WireMessage::encode_batch(&[&req]).inspect_err(|err| {
                        tracing::error!(
                            ?err,
                            "Failed to encode remote signal direct as a batch message"
                        );
                    })?;

                    if let Err(err) = self.recv_notify(to_url, space_id.clone(), wire_msg) {
                        tracing::debug!(?err, "send_remote_signal_direct failed to bridge call");
                    }
                } else {
                    all.push(async {
                        if let Err(err) = self.send_notify(&space, to_url, req).await {
                            tracing::debug!(?err, "send_remote_signal_direct failed");
                        }
                    });
                }
            }

            let start = std::time::Instant::now();

            if !all.is_empty() {
                // errors handled in individual futures
                let _ = futures::future::join_all(all).await;
            }

            let out = Ok(());

            timing_trace_out!(
                out,
                start,
                byte_count = signal.len(),
                a = "send_remote_signal_direct"
            );

            out
        })
    }

    fn publish(
        &self,
        dna_hash: DnaHash,
        basis_hash: OpBasis,
        _source: AgentPubKey,
        op_hash_list: Vec<DhtOpHash>,
        _timeout_ms: Option<u64>,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();

            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id))?;

            // -- actually publish the op hashes -- //

            let op_hash_list: Vec<PublishOp> = op_hash_list
                .into_iter()
                .map(|h| PublishOp {
                    op_id: h.to_located_k2_op_id(&basis_hash),
                    // Published ops request a receipt from the
                    // receiving validator.
                    metadata: crate::publish_metadata::encode_publish_metadata(true),
                })
                .collect();

            let urls: std::collections::HashSet<Url> = get_responsive_remote_agents_near_location(
                space.peer_store().clone(),
                space.local_agent_store().clone(),
                space.peer_meta_store().clone(),
                basis_hash.get_loc(),
                usize::MAX,
            )
            .await?
            .into_iter()
            .filter_map(|info| {
                if info.is_tombstone {
                    return None;
                }
                info.url.clone()
            })
            .collect();

            if !op_hash_list.is_empty() && urls.is_empty() {
                return Err(HolochainP2pError::NoPeersForLocation(
                    "publish".into(),
                    basis_hash.get_loc(),
                ));
            }

            for url in urls {
                space
                    .publish()
                    .publish_ops(op_hash_list.clone(), url)
                    .await?;
            }

            Ok(())
        })
    }

    fn publish_countersign(
        &self,
        dna_hash: DnaHash,
        basis_hash: OpBasis,
        op: ChainOp,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id))?;

            let peers = self
                .get_peers_for_location(&space, basis_hash.get_loc())
                .await?;

            let out = futures::future::join_all(peers.into_iter().map(|p| {
                let req = crate::wire::WireMessage::publish_countersign_evt(op.clone());

                Box::pin({
                    let space = space.clone();
                    async move {
                        self.send_notify(&space, p.1, req)
                            .await
                            .map_err(|e| (p.0, e))
                    }
                })
            }))
            .await;

            if out.iter().all(|r| r.is_err()) {
                return Err(HolochainP2pError::other(
                    "publish_countersign failed to publish to any peers",
                ));
            } else {
                // We don't need to publish to everyone, just a neighborhood. Any of those peers
                // can collect signatures and respond. Log any peers that we failed to notify
                // just for debugging purposes.
                out.into_iter()
                    .filter_map(|r| r.err())
                    .for_each(|(agent, err)| {
                        tracing::info!(
                            ?err,
                            ?agent,
                            "publish_countersign failed to publish to a peer"
                        );
                    });
            }

            Ok(())
        })
    }

    fn get(
        &self,
        dna_hash: DnaHash,
        dht_hash: AnyDhtHash,
        options: NetworkRequestOptions,
        zome_call_origin: Option<(ZomeName, FunctionName)>,
    ) -> BoxFut<'_, HolochainP2pResult<Vec<WireOps>>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id.clone()))?;

            let loc = dht_hash.get_loc();
            let agents = self
                .get_peers_for_location_weighted("get", &space, loc, &options)
                .await?;

            let start = std::time::Instant::now();

            let out = select_ok_non_empty(
                agents.into_iter().map(|(to_agent, to_url)| {
                    Box::pin(async {
                        let (msg_id, req) = WireMessage::get_req(to_agent, dht_hash.clone());

                        self.send_request(
                            "get",
                            &space,
                            to_url,
                            msg_id,
                            req,
                            dna_hash.clone(),
                            options.clone(),
                            zome_call_origin.clone(),
                            |res| match res {
                                WireMessage::GetRes { response, .. } => Ok(response),
                                _ => Err(HolochainP2pError::other(format!(
                                    "invalid response to get: {res:?}"
                                ))),
                            },
                        )
                        .await
                    })
                }),
                |wire_ops| match wire_ops {
                    WireOps::Entry(WireEntryOps {
                        creates,
                        deletes,
                        updates,
                        entry,
                        warrants,
                    }) if creates.is_empty()
                        && deletes.is_empty()
                        && updates.is_empty()
                        && entry.is_none()
                        && warrants.is_empty() =>
                    {
                        true
                    }
                    WireOps::Record(WireRecordOps {
                        action,
                        deletes,
                        updates,
                        entry,
                        warrants,
                    }) if action.is_none()
                        && deletes.is_empty()
                        && updates.is_empty()
                        && entry.is_none()
                        && warrants.is_empty() =>
                    {
                        true
                    }
                    _ => false,
                },
            )
            .await;

            timing_trace_out!(out, start, a = "send_get");
            out.map(|x| vec![x])
        })
    }

    fn get_links(
        &self,
        dna_hash: DnaHash,
        link_key: WireLinkKey,
        options: GetLinksRequestOptions,
        zome_call_origin: Option<(ZomeName, FunctionName)>,
    ) -> BoxFut<'_, HolochainP2pResult<Vec<WireLinkOps>>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id))?;
            let loc = link_key.base.get_loc();
            let agents = self
                .get_peers_for_location_weighted(
                    "get_links",
                    &space,
                    loc,
                    &options.network_req_options,
                )
                .await?;

            let start = std::time::Instant::now();

            let out = select_ok_non_empty(
                agents.into_iter().map(|(to_agent, to_url)| {
                    Box::pin(async {
                        let r_options: event::GetLinksOptions = (&options).into();

                        let (msg_id, req) = crate::wire::WireMessage::get_links_req(
                            to_agent,
                            link_key.clone(),
                            r_options,
                        );

                        self.send_request(
                            "get_links",
                            &space,
                            to_url,
                            msg_id,
                            req,
                            dna_hash.clone(),
                            options.network_req_options.clone(),
                            zome_call_origin.clone(),
                            |res| match res {
                                crate::wire::WireMessage::GetLinksRes { response, .. } => {
                                    Ok(response)
                                }
                                _ => Err(HolochainP2pError::other(format!(
                                    "invalid response to get_links: {res:?}"
                                ))),
                            },
                        )
                        .await
                    })
                }),
                |wire_link_ops| wire_link_ops.creates.is_empty(),
            )
            .await;

            timing_trace_out!(out, start, a = "send_get_links");

            out.map(|x| vec![x])
        })
    }

    fn count_links(
        &self,
        dna_hash: DnaHash,
        query: WireLinkQuery,
        options: NetworkRequestOptions,
        zome_call_origin: Option<(ZomeName, FunctionName)>,
    ) -> BoxFut<'_, HolochainP2pResult<CountLinksResponse>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id))?;
            let loc = query.base.get_loc();
            let agents = self
                .get_peers_for_location_weighted("count_links", &space, loc, &options)
                .await?;

            let start = std::time::Instant::now();

            let out = select_ok_non_empty(
                agents.into_iter().map(|(to_agent, to_url)| {
                    Box::pin(async {
                        let (msg_id, req) = WireMessage::count_links_req(to_agent, query.clone());

                        self.send_request(
                            "count_links",
                            &space,
                            to_url,
                            msg_id,
                            req,
                            dna_hash.clone(),
                            options.clone(),
                            zome_call_origin.clone(),
                            |res| match res {
                                crate::wire::WireMessage::CountLinksRes { response, .. } => {
                                    Ok(response)
                                }
                                _ => Err(HolochainP2pError::other(format!(
                                    "invalid response to count_links: {res:?}"
                                ))),
                            },
                        )
                        .await
                    })
                }),
                |count_links_res| count_links_res.create_link_actions().is_empty(),
            )
            .await;

            timing_trace_out!(out, start, a = "send_count_links");

            out
        })
    }

    fn get_agent_activity(
        &self,
        dna_hash: DnaHash,
        agent: AgentPubKey,
        query: ChainQueryFilter,
        options: actor::GetActivityOptions,
        zome_call_origin: Option<(ZomeName, FunctionName)>,
    ) -> BoxFut<'_, HolochainP2pResult<Vec<AgentActivityResponse>>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id))?;
            let loc = agent.get_loc();
            let agents = self
                .get_peers_for_location_weighted(
                    "get_agent_activity",
                    &space,
                    loc,
                    &options.network_req_options,
                )
                .await?;

            let start = std::time::Instant::now();

            let out = select_ok_non_empty(
                agents.into_iter().map(|(to_agent, to_url)| {
                    Box::pin(async {
                        let r_options: event::GetActivityOptions = (&options).into();

                        let (msg_id, req) = WireMessage::get_agent_activity_req(
                            to_agent,
                            agent.clone(),
                            query.clone(),
                            r_options,
                        );

                        self.send_request(
                            "get_agent_activity",
                            &space,
                            to_url,
                            msg_id,
                            req,
                            dna_hash.clone(),
                            options.network_req_options.clone(),
                            zome_call_origin.clone(),
                            |res| match res {
                                WireMessage::GetAgentActivityRes { response, .. } => Ok(response),
                                _ => Err(HolochainP2pError::other(format!(
                                    "invalid response to get_agent_activity: {res:?}"
                                ))),
                            },
                        )
                        .await
                    })
                }),
                AgentActivityResponse::is_empty,
            )
            .await;

            timing_trace_out!(out, start, a = "send_get_agent_activity");

            out.map(|x| vec![x])
        })
    }

    fn get_agent_activity_multi(
        &self,
        dna_hash: DnaHash,
        agent: AgentPubKey,
        query: ChainQueryFilter,
        options: actor::GetActivityMultiOptions,
    ) -> BoxFut<'_, HolochainP2pResult<Vec<(AgentPubKey, AgentActivityResponse)>>> {
        Box::pin(async move {
            if options.required_responses == 0
                || options.required_responses > options.target_peer_count
            {
                return Err(HolochainP2pError::InvalidRequest(format!(
                    "required_responses ({}) must be between 1 and target_peer_count ({})",
                    options.required_responses, options.target_peer_count
                )));
            }

            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id))?;
            let loc = agent.get_loc();

            // Only used for peer selection and the per-request timeout;
            // aggregation is handled by gather_required_responses below.
            let network_req_options = NetworkRequestOptions {
                remote_agent_count: options.target_peer_count,
                timeout_ms: options.timeout_ms,
                as_race: false,
            };
            let agents = self
                .get_peers_for_location_weighted(
                    "get_agent_activity_multi",
                    &space,
                    loc,
                    &network_req_options,
                )
                .await?;

            let timeout = match options.timeout_ms {
                Some(ms) => Duration::from_millis(ms),
                None => self.request_timeout,
            };

            let start = std::time::Instant::now();

            let r_options = options.remote_options.clone();
            let out = gather_required_responses(
                "get_agent_activity_multi",
                agents.into_iter().map(|(to_agent, to_url)| {
                    let r_options = r_options.clone();
                    Box::pin(async {
                        let (msg_id, req) = WireMessage::get_agent_activity_req(
                            to_agent.clone(),
                            agent.clone(),
                            query.clone(),
                            r_options,
                        );

                        let response = self
                            .send_request(
                                "get_agent_activity_multi",
                                &space,
                                to_url,
                                msg_id,
                                req,
                                dna_hash.clone(),
                                network_req_options.clone(),
                                None,
                                |res| match res {
                                    WireMessage::GetAgentActivityRes { response, .. } => {
                                        Ok(response)
                                    }
                                    _ => Err(HolochainP2pError::other(format!(
                                        "invalid response to get_agent_activity_multi: {res:?}"
                                    ))),
                                },
                            )
                            .await?;

                        Ok((to_agent, response))
                    })
                }),
                options.required_responses as usize,
                timeout,
                |(_, response)| response.is_empty(),
            )
            .await;

            timing_trace_out!(out, start, a = "send_get_agent_activity_multi");

            out
        })
    }

    fn must_get_agent_activity(
        &self,
        dna_hash: DnaHash,
        author: AgentPubKey,
        filter: ChainFilter,
        options: NetworkRequestOptions,
        zome_call_origin: Option<(ZomeName, FunctionName)>,
    ) -> BoxFut<'_, HolochainP2pResult<Vec<MustGetAgentActivityResponse>>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id))?;
            let loc = author.get_loc();
            let agents = self
                .get_peers_for_location_weighted("must_get_agent_activity", &space, loc, &options)
                .await?;

            let start = std::time::Instant::now();

            let out = select_ok_non_empty(
                agents.into_iter().map(|(to_agent, to_url)| {
                    Box::pin(async {
                        let (msg_id, req) = crate::wire::WireMessage::must_get_agent_activity_req(
                            to_agent,
                            author.clone(),
                            filter.clone(),
                        );

                        self.send_request(
                            "must_get_agent_activity",
                            &space,
                            to_url,
                            msg_id,
                            req,
                            dna_hash.clone(),
                            options.clone(),
                            zome_call_origin.clone(),
                            |res| match res {
                                crate::wire::WireMessage::MustGetAgentActivityRes {
                                    response,
                                    ..
                                } => Ok(response),
                                _ => Err(HolochainP2pError::other(format!(
                                    "invalid response to must_get_agent_activity: {res:?}"
                                ))),
                            },
                        )
                        .await
                    })
                }),
                |agent_activity| {
                    matches!(
                        agent_activity,
                        MustGetAgentActivityResponse::ChainTopNotFound(_)
                            | MustGetAgentActivityResponse::IncompleteChain
                            | MustGetAgentActivityResponse::UntilHashMissing(_)
                            | MustGetAgentActivityResponse::UntilTimestampIndeterminate(_)
                    )
                },
            )
            .await;

            timing_trace_out!(out, start, a = "send_must_get_agent_activity");

            out.map(|x| vec![x])
        })
    }

    fn was_agent_recently_online(
        &self,
        dna_hash: DnaHash,
        agent: AgentPubKey,
    ) -> BoxFut<'_, HolochainP2pResult<bool>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id))?;

            let agent_id = agent.to_k2_agent();
            let agent_url = space
                .peer_store()
                .get(agent_id)
                .await?
                .and_then(|i| i.url.clone());

            if let Some(agent_url) = agent_url {
                let unresponsive = space.peer_meta_store().get_unresponsive(agent_url).await?;

                // We have a peer URL and haven't marked this peer as unresponsive, so as far as we know,
                // they're online and will accept a connection.
                Ok(unresponsive.is_none())
            } else {
                // No peer URL available, we have no evidence the agent is online.
                Ok(false)
            }
        })
    }

    fn send_validation_receipts(
        &self,
        dna_hash: DnaHash,
        to_agent: AgentPubKey,
        receipts: ValidationReceiptBundle,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id))?;

            let agent_id = to_agent.to_k2_agent();

            let to_url = match space
                .peer_store()
                .get(agent_id)
                .await?
                .and_then(|i| i.url.clone())
            {
                Some(to_url) => to_url,
                None => {
                    return Err(HolochainP2pError::other(
                        "send_validation_receipts could not find url for peer",
                    ))
                }
            };

            // Ideally this would be filtered before here, but to protect against connecting to
            // ourselves, we want a check here.
            if space.current_url() == Some(to_url.clone()) {
                tracing::info!("ignoring send_validation_receipts to ourselves");
                return Ok(());
            }

            let (msg_id, req) =
                WireMessage::send_validation_receipts_req(to_agent.clone(), receipts);

            let start = std::time::Instant::now();

            let out = self
                .send_request(
                    "send_validation_receipts",
                    &space,
                    to_url,
                    msg_id,
                    req,
                    dna_hash,
                    NetworkRequestOptions::default(),
                    None,
                    |res| match res {
                        WireMessage::SendValidationReceiptsRes { .. } => Ok(()),
                        _ => Err(HolochainP2pError::other(format!(
                            "invalid response to send_validation_receipts: {res:?}"
                        ))),
                    },
                )
                .await;

            timing_trace_out!(out, start, a = "send_validation_receipts");

            Ok(())
        })
    }

    fn authority_for_hash(
        &self,
        dna_hash: DnaHash,
        basis: OpBasis,
    ) -> BoxFut<'_, HolochainP2pResult<bool>> {
        Box::pin(async move {
            let loc = basis.get_loc();
            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id))?;

            for agent in space.local_agent_store().get_all().await? {
                if agent.get_cur_storage_arc().contains(loc) {
                    return Ok(true);
                }
            }

            Ok(false)
        })
    }

    fn countersigning_session_negotiation(
        &self,
        dna_hash: DnaHash,
        agents: Vec<AgentPubKey>,
        message: event::CountersigningSessionNegotiationMessage,
    ) -> BoxFut<'_, HolochainP2pResult<()>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id.clone()))?;

            let mut peer_urls = Vec::with_capacity(agents.len());
            for agent in agents {
                let agent_id = agent.to_k2_agent();
                if let Some(agent_info) = space
                    .peer_store()
                    .get(agent_id.clone())
                    .await
                    .inspect_err(|e| {
                        tracing::error!(
                            ?e,
                            ?agent,
                            "Failed to get peer for countersigning negotiation"
                        );
                    })
                    .ok()
                    .flatten()
                {
                    if let Some(url) = &agent_info.url {
                        peer_urls.push((agent, url.clone()));
                    } else {
                        tracing::error!(?agent, "Peer has no url for countersigning negotiation");
                    }
                }
            }

            let res = futures::future::join_all(peer_urls.into_iter().map(|(agent, url)| {
                let req =
                    WireMessage::countersigning_session_negotiation_evt(agent, message.clone());

                Box::pin({
                    let space = space.clone();
                    let space_id = space_id.clone();
                    async move {
                        if self.should_bridge(&space, url.clone()) {
                            let message = WireMessage::encode_batch(&[&req])?;
                            self.recv_notify(url, space_id, message)?;

                            Ok(())
                        } else {
                            self.send_notify(&space, url, req).await
                        }
                    }
                })
            }))
            .await;

            // We need this to go to all the targets, log any errors and then return an error if any
            // are not okay.
            let any_failed = res.iter().any(|r| r.is_err());
            res.into_iter().filter_map(|r| r.err()).for_each(|err| {
                tracing::error!(
                    ?err,
                    "Failed to send countersigning session negotiation to a peer"
                );
            });

            if any_failed {
                Err(HolochainP2pError::other(
                    "Failed to send countersigning session negotiation to all peers",
                ))
            } else {
                Ok(())
            }
        })
    }

    fn dump_network_metrics(
        &self,
        request: Kitsune2NetworkMetricsRequest,
    ) -> BoxFut<'_, HolochainP2pResult<HashMap<DnaHash, Kitsune2NetworkMetrics>>> {
        Box::pin(async move {
            let spaces = match request.dna_hash {
                Some(dna_hash) => {
                    let space_id = dna_hash.to_k2_space();
                    vec![(
                        space_id.clone(),
                        self.kitsune
                            .space_if_exists(space_id)
                            .await
                            .ok_or_else(|| {
                                K2Error::other(format!("No space found for: {dna_hash:?}"))
                            })?,
                    )]
                }
                None => {
                    let all_space_ids = self.kitsune.list_spaces();
                    let mut spaces = Vec::with_capacity(all_space_ids.len());
                    for space_id in all_space_ids {
                        let Some(space) = self.kitsune.space_if_exists(space_id.clone()).await
                        else {
                            tracing::debug!("Cannot dump network metrics for space that does not exist with space id {space_id}.");
                            continue;
                        };

                        spaces.push((space_id.clone(), space));
                    }

                    spaces
                }
            };

            Ok(
                futures::future::join_all(spaces.into_iter().map(|(space_id, space)| {
                    Box::pin(async move {
                        let fetch_state_summary = space.fetch().get_state_summary().await?;
                        let gossip_state_summary = space
                            .gossip()
                            .get_state_summary(GossipStateSummaryRequest {
                                include_dht_summary: request.include_dht_summary,
                            })
                            .await?;

                        let local_agents = space
                            .local_agent_store()
                            .get_all()
                            .await?
                            .into_iter()
                            .map(|a| LocalAgentSummary {
                                agent: AgentPubKey::from_k2_agent(a.agent()),
                                storage_arc: a.get_cur_storage_arc().into(),
                                target_arc: a.get_tgt_storage_arc().into(),
                            })
                            .collect();

                        Ok((
                            DnaHash::from_k2_space(&space_id),
                            Kitsune2NetworkMetrics {
                                fetch_state_summary: fetch_state_summary.into(),
                                gossip_state_summary: gossip_state_summary.into(),
                                local_agents,
                            },
                        ))
                    })
                }))
                .await
                .into_iter()
                .collect::<K2Result<HashMap<_, _>>>()?,
            )
        })
    }

    fn dump_network_stats(&self) -> BoxFut<'_, HolochainP2pResult<ApiTransportStats>> {
        Box::pin(async move { Ok(self.kitsune.transport().await?.dump_network_stats().await?) })
    }

    fn target_arcs(
        &self,
        dna_hash: DnaHash,
    ) -> BoxFut<'_, HolochainP2pResult<Vec<kitsune2_api::DhtArc>>> {
        Box::pin(async move {
            let space_id = dna_hash.to_k2_space();
            let space = self
                .kitsune
                .space_if_exists(space_id.clone())
                .await
                .ok_or(HolochainP2pError::K2SpaceNotFound(space_id))?;

            Ok(space
                .local_agent_store()
                .get_all()
                .await?
                .into_iter()
                .map(|a| a.get_tgt_storage_arc())
                .collect())
        })
    }

    fn conductor_store_getter(&self) -> GetConductorStore {
        self.get_conductor_store.clone()
    }

    fn block(&self, block: Block) -> BoxFut<'_, HolochainP2pResult<()>> {
        Box::pin(async move {
            // Capture the target up front so we can move `block` into the DB call without cloning.
            let target = block.target().clone();
            let store = self.conductor_store_getter()().await;
            // Write block to database.
            store.block(block).await.map_err(|err| {
                HolochainP2pError::other(format!("Could not write block to database: {err}"))
            })?;

            if let holochain_zome_types::block::BlockTarget::Cell(cell_id, _) = target {
                // Best-effort removal: do not error if the space is missing or removal fails.
                match self
                    .kitsune
                    .space_if_exists(cell_id.dna_hash().to_k2_space())
                    .await
                {
                    Some(space) => {
                        if let Err(err) = space
                            .peer_store()
                            .remove(cell_id.agent_pubkey().to_k2_agent())
                            .await
                        {
                            tracing::warn!(
                                ?err,
                                ?cell_id,
                                "Failed to remove agent from peer store after writing block"
                            );
                        }
                    }
                    None => {
                        tracing::debug!(
                            ?cell_id,
                            "No Kitsune space exists for this DNA; skipping peer removal"
                        );
                    }
                }
            }
            Ok(())
        })
    }

    fn is_blocked(&self, target: BlockTargetId) -> BoxFut<'_, HolochainP2pResult<bool>> {
        Box::pin(async move {
            let store = self.conductor_store_getter()().await;
            store
                .as_read()
                .is_blocked(target, holochain_timestamp::Timestamp::now())
                .await
                .map_err(|err| {
                    HolochainP2pError::other(format!("Could not read block from database: {err}"))
                })
        })
    }
}

#[cfg(test)]
mod preflight_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        actor::HcP2p,
        event::{
            CountersigningSessionNegotiationMessage, GetActivityOptions, GetLinksOptions,
            HcP2pHandler,
        },
    };

    #[tokio::test(flavor = "multi_thread")]
    async fn correct_id_loc_calc() {
        // make sure our "Once" kitsune2 setup is executed
        let _ = HolochainP2pActor::create(Default::default(), holochain_keystore::test_keystore())
            .await;

        let h_space = DnaHash::from_raw_32(vec![0xdb; 32]);
        let k_space = h_space.to_k2_space();

        assert_eq!(h_space.get_loc(), k_space.loc());

        let h_agent = AgentPubKey::from_raw_32(vec![0xdc; 32]);
        let k_agent = h_agent.to_k2_agent();

        assert_eq!(h_agent.get_loc(), k_agent.loc());

        let h_op = DhtOpHash::from_raw_32(vec![0xdd; 32]);
        let op_basis = OpBasis::from_raw_32_and_type(vec![0xde; 32], hash_type::AnyLinkable::Entry);
        let k_op = h_op.to_located_k2_op_id(&op_basis);

        assert_eq!(op_basis.get_loc(), k_op.loc());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn correct_id_display() {
        // make sure our "Once" kitsune2 setup is executed
        let _ = HolochainP2pActor::create(Default::default(), holochain_keystore::test_keystore())
            .await;

        let h_space = DnaHash::from_raw_32(vec![0xdb; 32]);
        let k_space = h_space.to_k2_space();

        assert_eq!(h_space.to_string(), k_space.to_string());

        let h_agent = AgentPubKey::from_raw_32(vec![0xdc; 32]);
        let k_agent = h_agent.to_k2_agent();

        assert_eq!(h_agent.to_string(), k_agent.to_string());

        let h_op = DhtOpHash::from_raw_32(vec![0xdd; 32]);
        let k_op = h_op.to_located_k2_op_id(&OpBasis::from_raw_32_and_type(
            vec![0xde; 32],
            hash_type::AnyLinkable::Entry,
        ));

        assert_eq!(h_op.to_string(), k_op.to_string());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn creates_overridable_kitsune2_config() {
        let actor = test_p2p_actor().await;

        let actor_p2p: Arc<HolochainP2pActor> =
            Arc::downcast(actor).expect("failed to downcast actor");

        // convert back to kitsune config
        let retrieved_kitsune_config = actor_p2p.space_overridable_kitsune2_config.clone();

        let bootstrap_config: kitsune2_core::factories::CoreBootstrapModConfig =
            retrieved_kitsune_config
                .get_module_config()
                .expect("failed to get bootstrap config");
        assert_eq!(
            bootstrap_config.core_bootstrap.backoff_max_ms, 5_000,
            "backoff_max_ms should match"
        );
        assert_eq!(
            bootstrap_config.core_bootstrap.backoff_min_ms, 100,
            "backoff_min_ms should match"
        );
        // get iroh transport module config
        let iroh_transport_config: kitsune2_transport_iroh::IrohTransportModConfig =
            retrieved_kitsune_config
                .get_module_config()
                .expect("failed to get Iroh transport config");
        assert_eq!(
            iroh_transport_config.iroh_transport.relay_url.unwrap(),
            "wss://localhost:9999",
            "relay_url should match"
        );
        assert_eq!(
            iroh_transport_config.iroh_transport.connect_timeout_s, 300,
            "connect_timeout_s should match"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn should_get_no_overrides_for_space_if_default() {
        let actor = test_p2p_actor().await;
        let actor_p2p: Arc<HolochainP2pActor> =
            Arc::downcast(actor).expect("failed to downcast actor");

        // should not override if default
        let space_overrides = CellConfigOverrides::default();
        let overrides = actor_p2p
            .space_config_override(space_overrides)
            .expect("failed to get overrides");
        assert!(overrides.is_none(), "overrides should be none");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn should_get_overrides_for_space_if_provided() {
        let actor = test_p2p_actor().await;
        let actor_p2p: Arc<HolochainP2pActor> =
            Arc::downcast(actor).expect("failed to downcast actor");
        // should not override if default
        let space_overrides = CellConfigOverrides {
            bootstrap_url: Some("http://override:1234".to_string()),
            relay_url: Some("wss://override:5678".to_string()),
            base64_auth_material: None,
            base64_relay_auth_material: None,
        };
        let overrides = actor_p2p
            .space_config_override(space_overrides)
            .expect("failed to get overrides")
            .expect("overrides should be some");

        // convert back to kitsune config to check values
        let bootstrap_config: kitsune2_core::factories::CoreBootstrapModConfig = overrides
            .get_module_config()
            .expect("failed to get bootstrap config");
        assert_eq!(
            bootstrap_config.core_bootstrap.server_url,
            Some("http://override:1234".to_string()),
            "bootstrap_url should match"
        );
        let iroh_transport_config: kitsune2_transport_iroh::IrohTransportModConfig = overrides
            .get_module_config()
            .expect("failed to get iroh transport config");
        assert_eq!(
            iroh_transport_config.iroh_transport.relay_url.unwrap(),
            "wss://override:5678",
            "relay_url should match"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn should_get_overrides_for_space_with_iroh_relay_url() {
        let actor = test_p2p_actor_iroh().await;
        let actor_p2p: Arc<HolochainP2pActor> =
            Arc::downcast(actor).expect("failed to downcast actor");

        let space_overrides = CellConfigOverrides {
            bootstrap_url: Some("http://override:1234".to_string()),
            relay_url: Some("wss://override:5678".to_string()),
            base64_auth_material: None,
            base64_relay_auth_material: None,
        };
        let overrides = actor_p2p
            .space_config_override(space_overrides)
            .expect("failed to get overrides")
            .expect("overrides should be some");

        let bootstrap_config: kitsune2_core::factories::CoreBootstrapModConfig = overrides
            .get_module_config()
            .expect("failed to get bootstrap config");
        assert_eq!(
            bootstrap_config.core_bootstrap.server_url,
            Some("http://override:1234".to_string()),
            "bootstrap_url should match"
        );

        let iroh_transport_config: kitsune2_transport_iroh::IrohTransportModConfig = overrides
            .get_module_config()
            .expect("failed to get iroh transport config");
        assert_eq!(
            iroh_transport_config.iroh_transport.relay_url,
            Some("wss://override:5678".to_string()),
            "relay_url should match"
        );
        assert!(
            iroh_transport_config
                .iroh_transport
                .auth_material_relay_base64
                .is_none(),
            "relay auth stays unset when the override names neither credential"
        );
    }

    /// An explicit per-space relay credential is copied onto the iroh module.
    /// It does not replace the bootstrap credential.
    #[tokio::test(flavor = "multi_thread")]
    async fn explicit_relay_auth_is_used_for_the_space_relay() {
        let actor = test_p2p_actor_iroh().await;
        let actor_p2p: Arc<HolochainP2pActor> =
            Arc::downcast(actor).expect("failed to downcast actor");

        let space_overrides = CellConfigOverrides {
            bootstrap_url: Some("http://override:1234".to_string()),
            relay_url: Some("http://gated-relay:5678".to_string()),
            base64_auth_material: Some("Ym9vdHN0cmFw".to_string()),
            base64_relay_auth_material: Some("cmVsYXk=".to_string()),
        };
        let overrides = actor_p2p
            .space_config_override(space_overrides)
            .expect("failed to get overrides")
            .expect("overrides should be some");

        let bootstrap_config: kitsune2_core::factories::CoreBootstrapModConfig = overrides
            .get_module_config()
            .expect("failed to get bootstrap config");
        assert_eq!(
            bootstrap_config
                .core_bootstrap
                .auth_material_base64
                .as_deref(),
            Some("Ym9vdHN0cmFw"),
        );

        let iroh_transport_config: kitsune2_transport_iroh::IrohTransportModConfig = overrides
            .get_module_config()
            .expect("failed to get iroh transport config");
        assert_eq!(
            iroh_transport_config.iroh_transport.relay_url.as_deref(),
            Some("http://gated-relay:5678"),
        );
        assert_eq!(
            iroh_transport_config
                .iroh_transport
                .auth_material_relay_base64
                .as_deref(),
            Some("cmVsYXk="),
            "explicit relay auth must win over bootstrap auth"
        );
    }

    /// Bootstrap auth stays on the bootstrap module. The conductor decides
    /// when that secret may also be the relay credential and writes
    /// `base64_relay_auth_material` before this actor runs.
    #[tokio::test(flavor = "multi_thread")]
    async fn bootstrap_auth_is_not_copied_onto_the_relay() {
        let actor = test_p2p_actor_iroh().await;
        let actor_p2p: Arc<HolochainP2pActor> =
            Arc::downcast(actor).expect("failed to downcast actor");

        let space_overrides = CellConfigOverrides {
            bootstrap_url: Some("http://override:1234".to_string()),
            relay_url: Some("http://gated-relay:5678".to_string()),
            base64_auth_material: Some("c2FtZS1sb2dpbg==".to_string()),
            base64_relay_auth_material: None,
        };
        let overrides = actor_p2p
            .space_config_override(space_overrides)
            .expect("failed to get overrides")
            .expect("overrides should be some");

        let iroh_transport_config: kitsune2_transport_iroh::IrohTransportModConfig = overrides
            .get_module_config()
            .expect("failed to get iroh transport config");
        assert!(
            iroh_transport_config
                .iroh_transport
                .auth_material_relay_base64
                .is_none(),
            "bootstrap auth must not be copied onto the relay"
        );

        let bootstrap_config: kitsune2_core::factories::CoreBootstrapModConfig = overrides
            .get_module_config()
            .expect("failed to get bootstrap config");
        assert_eq!(
            bootstrap_config
                .core_bootstrap
                .auth_material_base64
                .as_deref(),
            Some("c2FtZS1sb2dpbg=="),
        );
    }

    /// Kitsune ignores relay auth that has no relay URL. Do not set the field.
    #[tokio::test(flavor = "multi_thread")]
    async fn relay_auth_is_not_applied_without_relay_url() {
        let actor = test_p2p_actor_iroh().await;
        let actor_p2p: Arc<HolochainP2pActor> =
            Arc::downcast(actor).expect("failed to downcast actor");

        let space_overrides = CellConfigOverrides {
            bootstrap_url: Some("http://override:1234".to_string()),
            relay_url: None,
            base64_auth_material: Some("Ym9vdHN0cmFw".to_string()),
            base64_relay_auth_material: Some("cmVsYXk=".to_string()),
        };
        let overrides = actor_p2p
            .space_config_override(space_overrides)
            .expect("failed to get overrides")
            .expect("bootstrap override should still be some");

        let json = serde_json::to_string(&overrides).expect("serialize config");
        assert!(
            !json.contains("authMaterialRelayBase64"),
            "relay auth must not be written when relay_url is unset: {json}"
        );

        let bootstrap_config: kitsune2_core::factories::CoreBootstrapModConfig = overrides
            .get_module_config()
            .expect("failed to get bootstrap config");
        assert_eq!(
            bootstrap_config
                .core_bootstrap
                .auth_material_base64
                .as_deref(),
            Some("Ym9vdHN0cmFw"),
        );
    }

    async fn test_p2p_actor() -> Arc<dyn HcP2p> {
        use kitsune2_core::factories::{CoreBootstrapConfig, CoreBootstrapModConfig};

        // prepare a kitsune config json
        let bootstrap = CoreBootstrapModConfig {
            core_bootstrap: CoreBootstrapConfig {
                server_url: None,
                auth_material_base64: None,
                backoff_max_ms: 5_000,
                backoff_min_ms: 100,
            },
        };
        let tx_config = kitsune2_transport_iroh::IrohTransportModConfig {
            iroh_transport: kitsune2_transport_iroh::IrohTransportConfig {
                relay_url: Some("wss://localhost:9999".to_string()),
                connect_timeout_s: 300,
                ..Default::default()
            },
        };
        let kitsune_config = Config::default();
        kitsune_config
            .set_module_config(&bootstrap)
            .expect("failed to set config");
        kitsune_config
            .set_module_config(&tx_config)
            .expect("failed to set config");

        let kitsune_config_json =
            serde_json::to_value(&kitsune_config).expect("failed to serialize kitsune config");

        let config = HolochainP2pConfig {
            network_config: Some(kitsune_config_json),
            ..Default::default()
        };

        HolochainP2pActor::create(config, holochain_keystore::test_keystore())
            .await
            .expect("failed to create actor")
    }

    async fn test_p2p_actor_iroh() -> Arc<dyn HcP2p> {
        use kitsune2_core::factories::{CoreBootstrapConfig, CoreBootstrapModConfig};

        let bootstrap = CoreBootstrapModConfig {
            core_bootstrap: CoreBootstrapConfig {
                server_url: None,
                auth_material_base64: None,
                backoff_max_ms: 5_000,
                backoff_min_ms: 100,
            },
        };
        let kitsune_config = Config::default();
        kitsune_config
            .set_module_config(&bootstrap)
            .expect("failed to set config");

        let kitsune_config_json =
            serde_json::to_value(&kitsune_config).expect("failed to serialize kitsune config");

        let config = HolochainP2pConfig {
            network_config: Some(kitsune_config_json),
            ..Default::default()
        };

        HolochainP2pActor::create(config, holochain_keystore::test_keystore())
            .await
            .expect("failed to create actor")
    }

    struct TestP2pActorHarness {
        pub actor: Arc<HolochainP2pActor>,
        pub event_handler: Arc<BlockingEventHandler>,
    }

    #[derive(Clone, Debug)]
    struct BlockingEventHandler {
        pub handle_call_remote_count: Arc<Mutex<u32>>,
        pub handle_remote_signal_direct_count: Arc<Mutex<u32>>,
        pub handle_publish_count: Arc<Mutex<u32>>,
        pub handle_get_count: Arc<Mutex<u32>>,
        pub handle_get_links_count: Arc<Mutex<u32>>,
        pub handle_count_links_count: Arc<Mutex<u32>>,
        pub handle_get_agent_activity_count: Arc<Mutex<u32>>,
        pub handle_must_get_agent_activity_count: Arc<Mutex<u32>>,
        pub handle_validation_receipts_received_count: Arc<Mutex<u32>>,
        pub handle_publish_countersign_count: Arc<Mutex<u32>>,
        pub handle_countersigning_session_negotiation_count: Arc<Mutex<u32>>,
    }

    impl BlockingEventHandler {
        fn new() -> Self {
            Self {
                handle_call_remote_count: Arc::new(Mutex::new(0)),
                handle_remote_signal_direct_count: Arc::new(Mutex::new(0)),
                handle_publish_count: Arc::new(Mutex::new(0)),
                handle_get_count: Arc::new(Mutex::new(0)),
                handle_get_links_count: Arc::new(Mutex::new(0)),
                handle_count_links_count: Arc::new(Mutex::new(0)),
                handle_get_agent_activity_count: Arc::new(Mutex::new(0)),
                handle_must_get_agent_activity_count: Arc::new(Mutex::new(0)),
                handle_validation_receipts_received_count: Arc::new(Mutex::new(0)),
                handle_publish_countersign_count: Arc::new(Mutex::new(0)),
                handle_countersigning_session_negotiation_count: Arc::new(Mutex::new(0)),
            }
        }
    }

    // All handlers return a future that never resolves
    impl HcP2pHandler for BlockingEventHandler {
        fn handle_call_remote(
            &self,
            _dna_hash: DnaHash,
            _to_agent: AgentPubKey,
            _zome_call_params_serialized: ExternIO,
            _signature: holochain_types::prelude::Signature,
        ) -> BoxFut<'_, HolochainP2pResult<SerializedBytes>> {
            // Increment counter
            let mut count = self.handle_call_remote_count.lock().unwrap();
            *count += 1;

            // Block indefinitely
            Box::pin(std::future::pending())
        }

        fn handle_remote_signal_direct(
            &self,
            _dna_hash: DnaHash,
            _to_agent: AgentPubKey,
            _signal: Vec<u8>,
            _from_agent: AgentPubKey,
            _signature: Signature,
        ) -> BoxFut<'_, HolochainP2pResult<()>> {
            // Increment counter
            let mut count = self.handle_remote_signal_direct_count.lock().unwrap();
            *count += 1;

            // Block indefinitely
            Box::pin(std::future::pending())
        }

        fn handle_publish(
            &self,
            _dna_hash: DnaHash,
            _ops: Vec<(DhtOp, bool)>,
        ) -> BoxFut<'_, HolochainP2pResult<()>> {
            // Increment counter
            let mut count = self.handle_publish_count.lock().unwrap();
            *count += 1;

            // Block indefinitely
            Box::pin(std::future::pending())
        }

        fn handle_get(
            &self,
            _dna_hash: DnaHash,
            _to_agent: AgentPubKey,
            _dht_hash: holo_hash::AnyDhtHash,
        ) -> BoxFut<'_, HolochainP2pResult<WireOps>> {
            // Increment counter
            let mut count = self.handle_get_count.lock().unwrap();
            *count += 1;

            // Block indefinitely
            Box::pin(std::future::pending())
        }

        fn handle_get_links(
            &self,
            _dna_hash: DnaHash,
            _to_agent: AgentPubKey,
            _link_key: WireLinkKey,
            _options: GetLinksOptions,
        ) -> BoxFut<'_, HolochainP2pResult<WireLinkOps>> {
            // Increment counter
            let mut count = self.handle_get_links_count.lock().unwrap();
            *count += 1;

            // Block indefinitely
            Box::pin(std::future::pending())
        }

        fn handle_count_links(
            &self,
            _dna_hash: DnaHash,
            _to_agent: AgentPubKey,
            _query: WireLinkQuery,
        ) -> BoxFut<'_, HolochainP2pResult<CountLinksResponse>> {
            // Increment counter
            let mut count = self.handle_count_links_count.lock().unwrap();
            *count += 1;

            // Block indefinitely
            Box::pin(std::future::pending())
        }

        fn handle_get_agent_activity(
            &self,
            _dna_hash: DnaHash,
            _to_agent: AgentPubKey,
            _agent: AgentPubKey,
            _query: ChainQueryFilter,
            _options: GetActivityOptions,
        ) -> BoxFut<'_, HolochainP2pResult<AgentActivityResponse>> {
            // Increment counter
            let mut count = self.handle_get_agent_activity_count.lock().unwrap();
            *count += 1;

            // Block indefinitely
            Box::pin(std::future::pending())
        }

        fn handle_must_get_agent_activity(
            &self,
            _dna_hash: DnaHash,
            _to_agent: AgentPubKey,
            _author: AgentPubKey,
            _filter: ChainFilter,
        ) -> BoxFut<'_, HolochainP2pResult<MustGetAgentActivityResponse>> {
            // Increment counter
            let mut count = self.handle_must_get_agent_activity_count.lock().unwrap();
            *count += 1;

            // Block indefinitely
            Box::pin(std::future::pending())
        }

        fn handle_validation_receipts_received(
            &self,
            _dna_hash: DnaHash,
            _to_agent: AgentPubKey,
            _receipts: holochain_types::prelude::ValidationReceiptBundle,
        ) -> BoxFut<'_, HolochainP2pResult<()>> {
            // Increment counter
            let mut count = self
                .handle_validation_receipts_received_count
                .lock()
                .unwrap();
            *count += 1;

            // Block indefinitely
            Box::pin(std::future::pending())
        }

        fn handle_publish_countersign(
            &self,
            _dna_hash: DnaHash,
            _op: ChainOp,
        ) -> BoxFut<'_, HolochainP2pResult<()>> {
            // Increment counter
            let mut count = self.handle_publish_countersign_count.lock().unwrap();
            *count += 1;

            // Block indefinitely
            Box::pin(std::future::pending())
        }

        fn handle_countersigning_session_negotiation(
            &self,
            _dna_hash: DnaHash,
            _to_agent: AgentPubKey,
            _message: CountersigningSessionNegotiationMessage,
        ) -> BoxFut<'_, HolochainP2pResult<()>> {
            // Increment counter
            let mut count = self
                .handle_countersigning_session_negotiation_count
                .lock()
                .unwrap();
            *count += 1;

            // Block indefinitely
            Box::pin(std::future::pending())
        }
    }

    impl TestP2pActorHarness {
        async fn new(concurrency_limit: u16) -> Self {
            let config = HolochainP2pConfig {
                incoming_request_concurrency_limit: concurrency_limit,
                network_config: Some(serde_json::json!({
                    "coreBootstrap": {
                        "serverUrl": "https://not_a_host"
                    },

                })),
                ..Default::default()
            };
            let actor = HolochainP2pActor::create(config, holochain_keystore::test_keystore())
                .await
                .unwrap();
            let actor: Arc<HolochainP2pActor> = Arc::downcast(actor).unwrap();
            let event_handler = Arc::new(BlockingEventHandler::new());
            actor.register_handler(event_handler.clone()).await.unwrap();

            Self {
                actor,
                event_handler,
            }
        }

        fn recv_notify(
            &self,
            from_peer: Url,
            space_id: SpaceId,
            data: bytes::Bytes,
        ) -> K2Result<()> {
            self.actor.recv_notify(from_peer, space_id, data)
        }

        fn register_pending_message_response_handler(
            &self,
            msg_id: u64,
        ) -> tokio::sync::oneshot::Receiver<WireMessage> {
            let (s, r) = tokio::sync::oneshot::channel();
            self.actor
                .pending
                .lock()
                .unwrap()
                .register(msg_id, s, Duration::from_secs(60));
            r
        }

        fn register_pending_ping_response_handler(
            &self,
            msg_id: u64,
            expected_url: kitsune2_api::Url,
        ) -> tokio::sync::oneshot::Receiver<WireMessage> {
            let (s, r) = tokio::sync::oneshot::channel();
            self.actor.pending.lock().unwrap().register_ping(
                msg_id,
                expected_url,
                s,
                Duration::from_secs(60),
            );
            r
        }
    }

    fn create_encode_wire_message_get_req(msg_id: u64) -> bytes::Bytes {
        let msg = WireMessage::GetReq {
            msg_id,
            to_agent: AgentPubKey::from_raw_32(vec![1; 32]),
            dht_hash: ActionHash::from_raw_32(vec![2; 32]).into(),
        };
        WireMessage::encode_batch(&[&msg]).unwrap()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn incoming_authority_requests_are_concurrency_limited() {
        let dna_hash = DnaHash::from_raw_32(vec![0; 32]);
        let space_id = dna_hash.to_k2_space();
        let from_peer = kitsune2_api::Url::from_str("ws://test:80/1").unwrap();

        let concurrency_limit = 15;
        let harness = TestP2pActorHarness::new(concurrency_limit).await;

        // Receive concurrency-limited messages up to limit
        for i in 0..concurrency_limit {
            let msg_data = create_encode_wire_message_get_req(i as u64);
            harness
                .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
                .unwrap();
        }

        // Messages were all handled
        let all_handled = retry_fn_until_timeout(
            async || {
                let handled_count = harness.event_handler.handle_get_count.lock().unwrap();
                *handled_count == concurrency_limit as u32
            },
            None,
            None,
        )
        .await;
        assert!(all_handled.is_ok());

        // Concurrency limit permits were claimed
        assert_eq!(
            harness
                .actor
                .incoming_request_concurrency_limit_semaphore
                .available_permits(),
            0
        );

        // Receive another message that is concurrency-limited
        let msg_data = create_encode_wire_message_get_req(3);
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message beyond limit is not handled
        let is_handled = retry_fn_until_timeout(
            async || {
                let handled_count = harness.event_handler.handle_get_count.lock().unwrap();
                *handled_count == concurrency_limit as u32 + 1
            },
            None,
            None,
        )
        .await;
        assert!(is_handled.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn authority_request_wire_messages_are_concurrency_limited() {
        let dna_hash = DnaHash::from_raw_32(vec![0; 32]);
        let space_id = dna_hash.to_k2_space();
        let from_peer = kitsune2_api::Url::from_str("ws://test:80/1").unwrap();

        let concurrency_limit = 2;
        let harness = TestP2pActorHarness::new(concurrency_limit).await;

        // Initially all permits should be available
        assert_eq!(
            harness
                .actor
                .incoming_request_concurrency_limit_semaphore
                .available_permits(),
            concurrency_limit as usize
        );

        // Receive concurrency-limited messages up to limit
        for i in 0..concurrency_limit {
            let msg_data = create_encode_wire_message_get_req(i as u64);
            harness
                .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
                .unwrap();
        }

        // GetReq is limited
        let msg = WireMessage::GetReq {
            msg_id: 1,
            to_agent: AgentPubKey::from_raw_32(vec![1; 32]),
            dht_hash: ActionHash::from_raw_32(vec![2; 32]).into(),
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was not handled
        let is_handled = retry_fn_until_timeout(
            async || {
                let handled_count = harness.event_handler.handle_get_count.lock().unwrap();
                *handled_count == concurrency_limit as u32 + 1
            },
            Some(1000),
            None,
        )
        .await;
        assert!(is_handled.is_err());

        // GetLinksReq is limited
        let msg = WireMessage::GetLinksReq {
            msg_id: 2,
            to_agent: AgentPubKey::from_raw_32(vec![1; 32]),
            options: GetLinksOptions {},
            link_key: WireLinkKey {
                base: ActionHash::from_raw_32(vec![2; 32]).into(),
                type_query: LinkTypeFilter::Types(Vec::new()),
                tag: None,
                after: None,
                before: None,
                author: None,
            },
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was not handled
        let is_handled = retry_fn_until_timeout(
            async || {
                let handled_count = harness.event_handler.handle_get_links_count.lock().unwrap();
                *handled_count == 1
            },
            Some(1000),
            None,
        )
        .await;
        assert!(is_handled.is_err());

        // CountLinksReq is limited
        let msg = WireMessage::CountLinksReq {
            msg_id: 3,
            to_agent: AgentPubKey::from_raw_32(vec![1; 32]),
            query: WireLinkQuery {
                base: ActionHash::from_raw_32(vec![2; 32]).into(),
                link_type: LinkTypeFilter::Types(Vec::new()),
                tag_prefix: None,
                before: None,
                after: None,
                author: None,
            },
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was not handled
        let is_handled = retry_fn_until_timeout(
            async || {
                let handled_count = harness
                    .event_handler
                    .handle_count_links_count
                    .lock()
                    .unwrap();
                *handled_count == 1
            },
            Some(1000),
            None,
        )
        .await;
        assert!(is_handled.is_err());

        // GetAgentActivityReq is limited
        let msg = WireMessage::GetAgentActivityReq {
            msg_id: 4,
            to_agent: AgentPubKey::from_raw_32(vec![1; 32]),
            agent: AgentPubKey::from_raw_32(vec![2; 32]),
            query: ChainQueryFilter::new(),
            options: GetActivityOptions {
                include_valid_activity: true,
                include_rejected_activity: true,
                include_warrants: true,
                include_full_records: true,
            },
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was not handled
        let is_handled = retry_fn_until_timeout(
            async || {
                let handled_count = harness
                    .event_handler
                    .handle_get_agent_activity_count
                    .lock()
                    .unwrap();
                *handled_count == 1
            },
            Some(1000),
            None,
        )
        .await;
        assert!(is_handled.is_err());

        // MustGetAgentActivityReq is limited
        let msg = WireMessage::MustGetAgentActivityReq {
            msg_id: 5,
            to_agent: AgentPubKey::from_raw_32(vec![1; 32]),
            agent: AgentPubKey::from_raw_32(vec![2; 32]),
            filter: ChainFilter::new(ActionHash::from_raw_32(vec![3; 32])),
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was not handled
        let is_handled = retry_fn_until_timeout(
            async || {
                let handled_count = harness
                    .event_handler
                    .handle_must_get_agent_activity_count
                    .lock()
                    .unwrap();
                *handled_count == 1
            },
            Some(1000),
            None,
        )
        .await;
        assert!(is_handled.is_err());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn other_wire_messages_are_not_concurrency_limited() {
        let dna_hash = DnaHash::from_raw_32(vec![0; 32]);
        let space_id = dna_hash.to_k2_space();
        let from_peer = kitsune2_api::Url::from_str("ws://test:80/1").unwrap();

        let concurrency_limit = 2;
        let harness = TestP2pActorHarness::new(concurrency_limit).await;

        // Initially all permits should be available
        assert_eq!(
            harness
                .actor
                .incoming_request_concurrency_limit_semaphore
                .available_permits(),
            concurrency_limit as usize
        );

        // Receive concurrency-limited messages up to limit
        for i in 0..concurrency_limit {
            let msg_data = create_encode_wire_message_get_req(i as u64);
            harness
                .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
                .unwrap();
        }

        // ErrorRes is not limited
        let msg = WireMessage::ErrorRes {
            msg_id: 1,
            error: "test error".to_string(),
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();

        let msg_receiver = harness.register_pending_message_response_handler(1);
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was handled
        assert!(msg_receiver.await.is_ok());

        // CallRemoteRes is not limited
        let msg = WireMessage::CallRemoteRes {
            msg_id: 2,
            response: SerializedBytes::try_from(()).unwrap(),
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();

        let msg_receiver = harness.register_pending_message_response_handler(2);
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was handled
        assert!(msg_receiver.await.is_ok());

        // GetRes is not limited
        let msg = WireMessage::GetRes {
            msg_id: 3,
            response: WireOps::Record(WireRecordOps::new()),
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();

        let msg_receiver = harness.register_pending_message_response_handler(3);
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was handled
        assert!(msg_receiver.await.is_ok());

        // GetLinksRes is not limited
        let msg = WireMessage::GetLinksRes {
            msg_id: 4,
            response: WireLinkOps::default(),
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();

        let msg_receiver = harness.register_pending_message_response_handler(4);
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was handled
        assert!(msg_receiver.await.is_ok());

        // CountLinksRes is not limited
        let msg = WireMessage::CountLinksRes {
            msg_id: 5,
            response: CountLinksResponse::new(Vec::new()),
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();

        let msg_receiver = harness.register_pending_message_response_handler(5);
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was handled
        assert!(msg_receiver.await.is_ok());

        // GetAgentActivityRes is not limited
        let msg = WireMessage::GetAgentActivityRes {
            msg_id: 6,
            response: AgentActivityResponse {
                agent: AgentPubKey::from_raw_32(vec![1; 32]),
                valid_activity: ChainItems::NotRequested,
                rejected_activity: ChainItems::NotRequested,
                status: ChainStatus::Valid(ChainHead {
                    action_seq: 0,
                    hash: ActionHash::from_raw_32(vec![2; 32]),
                }),
                highest_observed: None,
                warrants: Vec::new(),
            },
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();

        let msg_receiver = harness.register_pending_message_response_handler(6);
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was handled
        assert!(msg_receiver.await.is_ok());

        // MustGetAgentActivityRes is not limited
        let msg = WireMessage::MustGetAgentActivityRes {
            msg_id: 7,
            response: MustGetAgentActivityResponse::IncompleteChain,
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();

        let msg_receiver = harness.register_pending_message_response_handler(7);
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was handled
        assert!(msg_receiver.await.is_ok());

        // SendValidationReceiptsRes is not limited
        let msg = WireMessage::SendValidationReceiptsRes { msg_id: 8 };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();

        let msg_receiver = harness.register_pending_message_response_handler(8);
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was handled
        assert!(msg_receiver.await.is_ok());

        // PingRes is not limited
        let msg = WireMessage::PingRes { msg_id: 11 };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();

        let msg_receiver = harness.register_pending_ping_response_handler(11, from_peer.clone());
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was handled
        assert!(msg_receiver.await.is_ok());

        // CallRemoteReq is not limited
        let msg = WireMessage::CallRemoteReq {
            msg_id: 9,
            to_agent: AgentPubKey::from_raw_32(vec![1; 32]),
            zome_call_params_serialized: ExternIO::encode(()).unwrap(),
            signature: Signature([0; 64]),
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was handled
        let is_handled = retry_fn_until_timeout(
            async || {
                let handled_count = harness
                    .event_handler
                    .handle_call_remote_count
                    .lock()
                    .unwrap();
                *handled_count == 1
            },
            None,
            None,
        )
        .await;
        assert!(is_handled.is_ok());

        // SendValidationReceiptsReq is not limited
        let msg = WireMessage::SendValidationReceiptsReq {
            msg_id: 10,
            to_agent: AgentPubKey::from_raw_32(vec![1; 32]),
            receipts: Vec::new().into(),
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was handled
        let is_handled = retry_fn_until_timeout(
            async || {
                let handled_count = harness
                    .event_handler
                    .handle_validation_receipts_received_count
                    .lock()
                    .unwrap();
                *handled_count == 1
            },
            None,
            None,
        )
        .await;
        assert!(is_handled.is_ok());

        // RemoteSignalEvt is not limited
        let msg = WireMessage::RemoteSignalEvt {
            to_agent: AgentPubKey::from_raw_32(vec![1; 32]),
            zome_call_params_serialized: ExternIO::encode(()).unwrap(),
            signature: Signature([0; 64]),
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was handled
        let is_handled = retry_fn_until_timeout(
            async || {
                let handled_count = harness
                    .event_handler
                    .handle_call_remote_count
                    .lock()
                    .unwrap();
                *handled_count == 2 // Should be 2 now (CallRemoteReq + RemoteSignalEvt)
            },
            None,
            None,
        )
        .await;
        assert!(is_handled.is_ok());

        // PublishCountersignEvt is not limited
        let msg = WireMessage::PublishCountersignEvt {
            op: ChainOp::AgentActivity(SignedAction::new(
                Action {
                    header: ActionHeader {
                        author: AgentPubKey::from_raw_32(vec![1; 32]),
                        timestamp: holochain_types::prelude::Timestamp::now(),
                        action_seq: 0,
                        prev_action: Some(ActionHash::from_raw_32(vec![2; 32])),
                    },
                    data: ActionData::InitZomesComplete(InitZomesCompleteData {}),
                },
                Signature([0; 64]),
            )),
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was handled
        let is_handled = retry_fn_until_timeout(
            async || {
                let handled_count = harness
                    .event_handler
                    .handle_publish_countersign_count
                    .lock()
                    .unwrap();
                *handled_count == 1 // Should be 2 now (CallRemoteReq + RemoteSignalEvt)
            },
            None,
            None,
        )
        .await;
        assert!(is_handled.is_ok());

        // CountersigningSessionNegotiationEvt is not limited
        let msg = WireMessage::CountersigningSessionNegotiationEvt {
            to_agent: AgentPubKey::from_raw_32(vec![1; 32]),
            message: CountersigningSessionNegotiationMessage::AuthorityResponse(Vec::new()),
        };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Message was handled
        let is_handled = retry_fn_until_timeout(
            async || {
                let handled_count = harness
                    .event_handler
                    .handle_countersigning_session_negotiation_count
                    .lock()
                    .unwrap();
                *handled_count == 1 // Should be 2 now (CallRemoteReq + RemoteSignalEvt)
            },
            None,
            None,
        )
        .await;
        assert!(is_handled.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn batch_wire_messages_apply_concurrency_limit_only_to_authority_requests() {
        let dna_hash = DnaHash::from_raw_32(vec![0; 32]);
        let space_id = dna_hash.to_k2_space();
        let from_peer = kitsune2_api::Url::from_str("ws://test:80/1").unwrap();

        let concurrency_limit = 2;
        let harness = TestP2pActorHarness::new(concurrency_limit).await;

        // Initially all permits should be available
        assert_eq!(
            harness
                .actor
                .incoming_request_concurrency_limit_semaphore
                .available_permits(),
            concurrency_limit as usize
        );

        // The batch of messages contains concurrency-limited messages up to limit
        let mut wire_messages_batch = vec![];

        for i in 0..concurrency_limit {
            let msg = WireMessage::GetReq {
                msg_id: i as u64,
                to_agent: AgentPubKey::from_raw_32(vec![1; 32]),
                dht_hash: ActionHash::from_raw_32(vec![2; 32]).into(),
            };
            wire_messages_batch.push(msg);
        }

        // The batch of messages contains an ErrorRes which is is not limited
        let msg_id = 888;
        let unlimited_message_reciever = harness.register_pending_message_response_handler(msg_id);
        let msg = WireMessage::ErrorRes {
            msg_id,
            error: "test error".to_string(),
        };
        wire_messages_batch.push(msg);

        // The batch of messages contains an additional concurrency-limited message
        let msg = WireMessage::GetReq {
            msg_id: 999,
            to_agent: AgentPubKey::from_raw_32(vec![1; 32]),
            dht_hash: ActionHash::from_raw_32(vec![2; 32]).into(),
        };
        wire_messages_batch.push(msg);

        // The batch is received in one payload
        let wire_message_batch: Vec<&WireMessage> = wire_messages_batch.iter().collect();
        let wire_message_batch_slice: &[&WireMessage] = &wire_message_batch;
        let wire_messages_batch_bytes =
            WireMessage::encode_batch(wire_message_batch_slice).unwrap();
        harness
            .recv_notify(
                from_peer.clone(),
                space_id.clone(),
                wire_messages_batch_bytes,
            )
            .unwrap();

        // The concurrency-limited messages within the limit are handled
        let is_handled = retry_fn_until_timeout(
            async || {
                let handled_count = harness.event_handler.handle_get_count.lock().unwrap();
                *handled_count == concurrency_limit as u32
            },
            None,
            None,
        )
        .await;
        assert!(is_handled.is_ok());

        // The additional concurrency-limited message is not handled
        let is_handled = retry_fn_until_timeout(
            async || {
                let handled_count = harness.event_handler.handle_get_count.lock().unwrap();
                *handled_count == concurrency_limit as u32 + 1
            },
            None,
            None,
        )
        .await;
        assert!(is_handled.is_err());

        // The non limited message is handled
        assert!(unlimited_message_reciever.await.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn ping_req_is_not_concurrency_limited() {
        let dna_hash = DnaHash::from_raw_32(vec![0; 32]);
        let space_id = dna_hash.to_k2_space();
        let from_peer = kitsune2_api::Url::from_str("ws://test:80/1").unwrap();

        // Use a concurrency limit of 1 so the single GetReq saturates it.
        let harness = TestP2pActorHarness::new(1).await;

        // Saturate the concurrency limit with a blocking GetReq.
        let msg_data = create_encode_wire_message_get_req(1);
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        let is_handled = retry_fn_until_timeout(
            async || {
                let count = harness.event_handler.handle_get_count.lock().unwrap();
                *count == 1
            },
            None,
            None,
        )
        .await;
        assert!(is_handled.is_ok());

        // All concurrency permits are now taken.
        assert_eq!(
            harness
                .actor
                .incoming_request_concurrency_limit_semaphore
                .available_permits(),
            0
        );

        // PingReq should still be accepted (not concurrency-limited).
        // It will fail to send a response (no real space), but it must not
        // block or consume a concurrency permit.
        let msg = WireMessage::PingReq { msg_id: 42 };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();
        harness
            .recv_notify(from_peer.clone(), space_id.clone(), msg_data)
            .unwrap();

        // Verify permits are still exhausted (PingReq did not take one).
        assert_eq!(
            harness
                .actor
                .incoming_request_concurrency_limit_semaphore
                .available_permits(),
            0
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn close_shuts_down_kitsune_and_background_tasks() {
        let harness = TestP2pActorHarness::new(10).await;
        let transport = harness.actor.kitsune.transport().await.unwrap();
        assert!(!harness.actor.latency_service.is_worker_finished());
        assert!(!harness.actor.pruning_task_abort_handle.is_finished());

        harness.actor.close().await;
        // A second close is a no-op and returns promptly.
        tokio::time::timeout(Duration::from_secs(5), harness.actor.close())
            .await
            .expect("second close did not return");

        let err = harness.actor.kitsune.transport().await.unwrap_err();
        assert!(
            err.to_string().contains(kitsune2_api::KITSUNE_CLOSED_ERR),
            "unexpected error: {err}"
        );

        let err = transport
            .send_module(
                Url::from_str("ws://test:80/1").unwrap(),
                DnaHash::from_raw_32(vec![0; 32]).to_k2_space(),
                "mod".to_string(),
                bytes::Bytes::new(),
            )
            .await
            .unwrap_err();
        assert!(
            err.to_string().contains(kitsune2_api::TRANSPORT_CLOSED_ERR),
            "unexpected error: {err}"
        );

        retry_fn_until_timeout(
            || async { harness.actor.pruning_task_abort_handle.is_finished() },
            Some(5_000),
            None,
        )
        .await
        .expect("pruning task still running after close");

        retry_fn_until_timeout(
            || async { harness.actor.latency_service.is_worker_finished() },
            Some(5_000),
            None,
        )
        .await
        .expect("peer latency worker still running after close");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn ping_res_from_expected_peer_resolves() {
        let dna_hash = DnaHash::from_raw_32(vec![0; 32]);
        let space_id = dna_hash.to_k2_space();
        let expected_peer = kitsune2_api::Url::from_str("ws://expected:80/1").unwrap();
        let harness = TestP2pActorHarness::new(10).await;

        let msg_receiver =
            harness.register_pending_ping_response_handler(42, expected_peer.clone());

        let msg = WireMessage::PingRes { msg_id: 42 };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();
        harness
            .recv_notify(expected_peer, space_id, msg_data)
            .unwrap();

        let result = tokio::time::timeout(Duration::from_millis(500), msg_receiver).await;
        let received = result.expect("receiver should resolve before timeout");
        assert!(
            matches!(received, Ok(WireMessage::PingRes { msg_id: 42 })),
            "expected matching PingRes, got {received:?}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn ping_res_from_wrong_peer_is_dropped() {
        let dna_hash = DnaHash::from_raw_32(vec![0; 32]);
        let space_id = dna_hash.to_k2_space();
        let expected_peer = kitsune2_api::Url::from_str("ws://expected:80/1").unwrap();
        let wrong_peer = kitsune2_api::Url::from_str("ws://attacker:80/2").unwrap();
        let harness = TestP2pActorHarness::new(10).await;

        // Register a ping for msg_id 99 targeting `expected_peer`.
        let msg_receiver =
            harness.register_pending_ping_response_handler(99, expected_peer.clone());

        // A PingRes with the same msg_id arrives from a different peer.
        let msg = WireMessage::PingRes { msg_id: 99 };
        let msg_data = WireMessage::encode_batch(&[&msg]).unwrap();
        harness.recv_notify(wrong_peer, space_id, msg_data).unwrap();

        // The receiver should not resolve — the response was dropped.
        let result = tokio::time::timeout(Duration::from_millis(200), msg_receiver).await;
        assert!(
            result.is_err(),
            "PingRes from wrong peer should not resolve the pending ping"
        );
    }

    /// No value is considered empty; used by tests that don't exercise
    /// the empty-response filter.
    fn never_empty(_: &u8) -> bool {
        false
    }

    #[tokio::test(start_paused = true)]
    async fn select_ok_non_empty_prefers_slow_data_over_fast_empty() {
        // A fast "I hold nothing" reply must not win the race over a
        // slower peer that actually has data.
        let futures = vec![
            Box::pin(async { Ok::<_, HolochainP2pError>(0u8) }) as BoxFut<'static, _>,
            Box::pin(async {
                tokio::time::sleep(Duration::from_millis(10)).await;
                Ok(7u8)
            }),
        ];

        let out = select_ok_non_empty(futures, |v| *v == 0).await.unwrap();
        assert_eq!(out, 7);
    }

    #[tokio::test(start_paused = true)]
    async fn select_ok_non_empty_falls_back_to_empty_when_no_data() {
        // When every peer answers empty, the empty response is still
        // returned once all futures have completed.
        let futures = vec![
            Box::pin(async { Ok::<_, HolochainP2pError>(0u8) }) as BoxFut<'static, _>,
            Box::pin(async { Err(HolochainP2pError::other("boom")) }),
        ];

        let out = select_ok_non_empty(futures, |v: &u8| *v == 0)
            .await
            .unwrap();
        assert_eq!(out, 0u8);
    }

    #[tokio::test(start_paused = true)]
    async fn gather_required_responses_stops_at_threshold() {
        let futures = vec![
            futures::future::ready(Ok::<_, HolochainP2pError>(1u8)),
            futures::future::ready(Ok(2u8)),
            futures::future::ready(Ok(3u8)),
        ];

        let out = gather_required_responses("t", futures, 2, Duration::from_secs(5), never_empty)
            .await
            .unwrap();
        assert_eq!(out.len(), 2, "must stop at the threshold: {out:?}");
    }

    #[tokio::test(start_paused = true)]
    async fn gather_required_responses_skips_errors_but_keeps_successes() {
        let futures = vec![
            Box::pin(async { Ok::<_, HolochainP2pError>(1u8) }) as BoxFut<'static, _>,
            Box::pin(async { Err(HolochainP2pError::other("boom")) }),
            Box::pin(async { Ok(3u8) }),
        ];

        let mut out =
            gather_required_responses("t", futures, 2, Duration::from_secs(5), never_empty)
                .await
                .unwrap();
        out.sort();
        assert_eq!(out, vec![1u8, 3]);
    }

    #[tokio::test(start_paused = true)]
    async fn gather_required_responses_ignores_empty_responses() {
        // Zeroes are "empty": they must not count towards the threshold.
        // With at most one non-empty response available the call must
        // fail as soon as the threshold becomes unreachable.
        let futures = vec![
            Box::pin(async { Ok::<_, HolochainP2pError>(0u8) }) as BoxFut<'static, _>,
            Box::pin(async { Ok(0u8) }),
            Box::pin(async { Ok(3u8) }),
        ];

        let err = gather_required_responses("t", futures, 2, Duration::from_secs(5), |v| *v == 0)
            .await
            .unwrap_err();
        assert!(
            matches!(
                err,
                HolochainP2pError::InsufficientResponses {
                    received: 0 | 1,
                    required: 2,
                    ..
                }
            ),
            "unexpected error: {err:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn gather_required_responses_collects_past_empty_responses() {
        // Empty responses are skipped but non-empty ones from other
        // peers still satisfy the threshold.
        let futures = vec![
            Box::pin(async { Ok::<_, HolochainP2pError>(0u8) }) as BoxFut<'static, _>,
            Box::pin(async { Ok(2u8) }),
            Box::pin(async { Ok(3u8) }),
        ];

        let mut out =
            gather_required_responses("t", futures, 2, Duration::from_secs(5), |v| *v == 0)
                .await
                .unwrap();
        out.sort();
        assert_eq!(out, vec![2u8, 3]);
    }

    #[tokio::test(start_paused = true)]
    async fn gather_required_responses_times_out_below_threshold() {
        // One instant success, one peer that never answers: with
        // required_responses = 2 the deadline fires and the call must
        // fail with InsufficientResponses(received = 1, required = 2)
        // instead of hanging or returning a short vector.
        let futures = vec![
            Box::pin(async { Ok::<_, HolochainP2pError>(1u8) }) as BoxFut<'static, _>,
            Box::pin(std::future::pending()),
        ];

        let err = gather_required_responses("t", futures, 2, Duration::from_secs(5), never_empty)
            .await
            .unwrap_err();
        assert!(
            matches!(
                err,
                HolochainP2pError::InsufficientResponses {
                    received: 1,
                    required: 2,
                    ..
                }
            ),
            "unexpected error: {err:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn gather_required_responses_slow_peer_does_not_block_result() {
        // A peer that never answers must not delay the call at all once
        // the threshold has been met.
        let futures = vec![
            Box::pin(async { Ok::<_, HolochainP2pError>(1u8) }) as BoxFut<'static, _>,
            Box::pin(std::future::pending()),
        ];

        let start = tokio::time::Instant::now();
        let out = gather_required_responses("t", futures, 1, Duration::from_secs(5), never_empty)
            .await
            .unwrap();
        assert_eq!(out, vec![1u8]);
        assert_eq!(
            start.elapsed(),
            Duration::ZERO,
            "must return without waiting for the slow peer"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn gather_required_responses_fails_fast_with_too_few_futures() {
        // A single peer can never satisfy a threshold of two: the call
        // must fail immediately instead of burning the whole timeout.
        let futures =
            vec![Box::pin(std::future::pending()) as BoxFut<'static, HolochainP2pResult<u8>>];

        let start = tokio::time::Instant::now();
        let err = gather_required_responses("t", futures, 2, Duration::from_secs(5), never_empty)
            .await
            .unwrap_err();
        assert!(
            matches!(
                err,
                HolochainP2pError::InsufficientResponses {
                    received: 0,
                    required: 2,
                    ..
                }
            ),
            "unexpected error: {err:?}"
        );
        assert_eq!(
            start.elapsed(),
            Duration::ZERO,
            "must fail without waiting for the timeout"
        );
    }
}
