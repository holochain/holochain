#![deny(missing_docs)]
#![allow(deprecated)]

//! A Conductor is a dynamically changing group of [Cell]s.
//!
//! A Conductor can be managed:
//! - externally, via an [`AppInterfaceApi`]
//! - from within a [`Cell`], via [`CellConductorApi`](super::api::CellConductorApi)
//!
//! In normal use cases, a single Holochain user runs a single Conductor in a single process.
//! However, there's no reason we can't have multiple Conductors in a single process, simulating multiple
//! users in a testing environment.
//!
//! ```rust, no_run
//! async fn async_main () {
//! use holochain_state::test_utils::test_db_dir;
//! use holochain::conductor::{Conductor, ConductorBuilder};
//! use holochain::conductor::ConductorHandle;
//!
//! let env_dir = test_db_dir();
//! let conductor: ConductorHandle = ConductorBuilder::new()
//!    .test(&[])
//!    .await
//!    .unwrap();
//!
//! // conductors are cloneable
//! let conductor2 = conductor.clone();
//!
//! assert!(conductor.list_dna_hashes().await.unwrap().is_empty());
//! conductor.shutdown();
//!
//! }
//! ```

pub use self::share::RwShare;
use super::api::error::ConductorApiError;
use super::api::AppInterfaceApi;
use super::config::AdminInterfaceConfig;
use super::config::InterfaceDriver;
use super::entry_def_store::get_entry_defs;
use super::error::{CellUnavailableReason, ConductorError};
use super::interface::error::InterfaceResult;
use super::interface::websocket::spawn_admin_interface_tasks;
use super::interface::websocket::spawn_app_interface_task;
use super::interface::websocket::spawn_websocket_listener;
use super::manager::TaskManagerResult;
use super::ribosome_store::RibosomeStore;
use super::space::Space;
use super::space::Spaces;
use super::CellError;
use super::{api::AdminInterfaceApi, manager::TaskManagerClient};
use crate::conductor::cell::Cell;
use crate::conductor::conductor::app_auth_token_store::AppAuthTokenStore;
use crate::conductor::conductor::app_broadcast::AppBroadcast;
use crate::conductor::config::ConductorConfig;
use crate::conductor::error::ConductorResult;
use crate::core::queue_consumer::spawn_space_validation_consumers;
use crate::core::queue_consumer::InitialQueueTriggers;
use crate::core::queue_consumer::QueueConsumerMap;
#[cfg(any(test, feature = "test_utils"))]
use crate::core::queue_consumer::QueueTriggers;
use crate::core::queue_consumer::TriggerSender;
use crate::core::ribosome::guest_callback::post_commit::PostCommitArgs;
use crate::core::ribosome::guest_callback::post_commit::POST_COMMIT_CHANNEL_BOUND;
use crate::core::ribosome::guest_callback::post_commit::POST_COMMIT_CONCURRENT_LIMIT;
use crate::core::ribosome::real_ribosome::module_cache::ModuleCache;
use crate::core::ribosome::real_ribosome::WasmBackend;
use crate::core::workflow::restore_workflow::{restore_workflow, RestoreOutcome};
use crate::core::workflow::ZomeCallResult;
use crate::{
    conductor::api::error::ConductorApiResult, core::ribosome::real_ribosome::RealRibosome,
};
pub use builder::*;
use futures::future;
use futures::future::FutureExt;
use futures::future::TryFutureExt;
use futures::stream::StreamExt;
use holo_hash::{DnaHash, DnaHashB64};
use holochain_cascade::CascadeImpl;
use holochain_conductor_api::conductor::KeystoreConfig;
use holochain_conductor_api::state::AppInterfaceConfig;
use holochain_conductor_api::state::AppInterfaceId;
use holochain_conductor_api::state::ConductorState;
use holochain_conductor_api::AppInfo;
use holochain_conductor_api::AppStatusFilter;
use holochain_conductor_api::FullStateDump;
use holochain_conductor_api::IntegrationStateDump;
use holochain_conductor_api::PeerMetaInfo;
use holochain_conductor_api::{
    DhtOpsCursor, FullIntegrationStateDump, OpTimingsCursor, OpTimingsDump, SourceChainCursor,
};
use holochain_keystore::lair_keystore::spawn_lair_keystore;
use holochain_keystore::lair_keystore::spawn_lair_keystore_in_proc;
use holochain_keystore::MetaLairClient;
use holochain_p2p::HolochainP2pDnaT;
use holochain_state::host_fn_workspace::SourceChainWorkspace;
use holochain_state::prelude::*;
use holochain_state::source_chain;
use holochain_state::DhtStore;
pub use holochain_types::share;
use holochain_zome_types::prelude::{AppCapGrantInfo, ClonedCell, Signature, Timestamp};
use indexmap::IndexMap;
use itertools::Itertools;
use kitsune2_api::AgentInfoSigned;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::mpsc::error::SendError;
use tokio::task::JoinHandle;
use tracing::*;

mod builder;

mod app_auth_token_store;

mod hc_p2p_handler_impl;

mod state_dump_helpers;

/// Verify signature of a signed zome call.
///
/// [Signature verification](holochain_conductor_api::AppRequest::CallZome)
pub(crate) mod zome_call_signature_verification;

pub(crate) mod app_broadcast;

#[cfg(test)]
pub(crate) mod tests;

/// Cloneable reference to a Conductor
pub type ConductorHandle = Arc<Conductor>;

#[allow(dead_code)]
pub(crate) type StopBroadcaster = task_motel::StopBroadcaster;
pub(crate) type StopReceiver = task_motel::StopListener;

/// A Conductor is a group of [Cell]s
pub struct Conductor {
    /// The collection of available, running cells associated with this Conductor
    running_cells: RwShare<IndexMap<CellId, Arc<Cell>>>,

    /// Cells currently undergoing source-chain restore.
    ///
    /// These need to be able to query peers and keep the DNA space's sys and app validation
    /// consumers running, so that warrants found during the restore can reach a verdict. Warrants
    /// themselves only require sys validation but the action it accuses requires app and sys
    /// validation so both need to be running. Restoring cells cannot be part of `running_cells`
    /// since the app is not yet enabled.
    restoring_cells: RwShare<HashSet<CellId>>,

    /// The config used to create this Conductor
    pub config: Arc<ConductorConfig>,

    /// The map of dna hash spaces.
    pub(crate) spaces: Spaces,

    /// Keeps resources alive during DNA registration, updates, and app/cell
    /// lifecycle operations while excluding final cleanup.
    pub(super) dna_resource_lock: tokio::sync::RwLock<()>,

    /// Set to true when `conductor.shutdown()` has been called, so that other
    /// tasks can check on the shutdown status
    shutting_down: Arc<AtomicBool>,

    /// The admin websocket ports this conductor has open.
    /// This exists so that we can run tests and bind to port 0, and find out
    /// the dynamically allocated port later.
    admin_websocket_ports: RwShare<Vec<u16>>,

    /// The interface to the task manager
    task_manager: TaskManagerClient,

    /// The JoinHandle for the long-running task which processes the outcomes of ended tasks,
    /// taking actions like disabling cells or shutting down the conductor on errors.
    /// It terminates only when the TaskManager and all of its tasks have ended and dropped.
    pub(crate) outcomes_task: RwShare<Option<JoinHandle<TaskManagerResult>>>,

    /// Placeholder for what will be the real DNA/Wasm cache
    ribosome_store: RwShare<RibosomeStore>,

    /// Store for inline zomes.
    ///
    // TOOD ideally this would live on the sweet conductor and the Ribosome implementation would
    //      be injected.
    #[cfg(feature = "test_utils")]
    pub(crate) inline_zome_store: crate::core::ribosome::inline_ribosome::InlineZomeStore,

    /// Access to private keys for signing and encryption.
    keystore: MetaLairClient,

    /// Handle to the network actor.
    holochain_p2p: holochain_p2p::actor::DynHcP2p,

    post_commit: tokio::sync::mpsc::Sender<PostCommitArgs>,

    scheduler: Arc<parking_lot::Mutex<Option<tokio::task::JoinHandle<()>>>>,

    /// The WASM backend that is in use for this conductor.
    wasm_backend: WasmBackend,

    /// Cache for wasmer modules, both in the database and in memory.
    ///
    /// This cache serves as a central storage location for wasmer modules,
    /// shared across all ribosomes
    pub(crate) wasmer_module_cache: Arc<ModuleCache>,

    app_auth_token_store: RwShare<AppAuthTokenStore>,

    /// Held while a clone cell is created, so that two simultaneous calls cannot run genesis
    /// for the identical clone cell.
    create_clone_cell_lock: tokio::sync::Mutex<()>,

    /// Container to connect app signals to app interfaces, by installed app id.
    app_broadcast: AppBroadcast,
}

impl std::fmt::Debug for Conductor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Conductor").finish()
    }
}

impl Conductor {
    /// Create a conductor builder.
    pub fn builder() -> ConductorBuilder {
        ConductorBuilder::new()
    }
}

/// Methods related to conductor startup/shutdown
mod startup_shutdown_impls {
    use super::*;
    use crate::conductor::manager::{spawn_task_outcome_handler, OutcomeReceiver, OutcomeSender};
    use crate::conductor::metrics::register_uptime_metric;
    use crate::core::ribosome::real_ribosome::module_cache::make_module_cache;
    use crate::core::ribosome::real_ribosome::WasmBackend;

    //-----------------------------------------------------------------------------
    /// Methods used by the [ConductorHandle]
    //-----------------------------------------------------------------------------
    impl Conductor {
        #[allow(clippy::too_many_arguments)]
        pub(crate) fn new(
            config: Arc<ConductorConfig>,
            ribosome_store: RwShare<RibosomeStore>,
            keystore: MetaLairClient,
            holochain_p2p: holochain_p2p::actor::DynHcP2p,
            spaces: Spaces,
            post_commit: tokio::sync::mpsc::Sender<PostCommitArgs>,
            outcome_sender: OutcomeSender,
            #[cfg(feature = "test_utils")]
            inline_zome_store: crate::core::ribosome::inline_ribosome::InlineZomeStore,
        ) -> Self {
            let tracing_scope = config.tracing_scope().unwrap_or_default();

            let wasm_backend = match &config.wasm_backend {
                Some(wasm_backend) => match wasm_backend {
                    holochain_conductor_api::conductor::WasmBackend::Cranelift => {
                        #[cfg(not(feature = "wasmer-sys-cranelift"))]
                        panic!("Conductor is configured to use the Cranelift WASM backend but this binary does not support it");

                        #[cfg(feature = "wasmer-sys-cranelift")]
                        WasmBackend::Cranelift
                    }
                    holochain_conductor_api::conductor::WasmBackend::Llvm => {
                        #[cfg(not(feature = "wasmer-sys-llvm"))]
                        panic!("Conductor is configured to use the LLVM WASM backend but this binary does not support it");

                        #[cfg(feature = "wasmer-sys-llvm")]
                        WasmBackend::Llvm
                    }
                    holochain_conductor_api::conductor::WasmBackend::Wasmi => {
                        #[cfg(not(feature = "wasmer-wasmi"))]
                        panic!("Conductor is configured to use the wasmi WASM backend but this binary does not support it");

                        #[cfg(feature = "wasmer-wasmi")]
                        WasmBackend::Wasmi
                    }
                },
                None => {
                    cfg_select! {
                        feature = "wasmer-sys-cranelift" => WasmBackend::Cranelift,
                        feature = "wasmer-wasmi" => WasmBackend::Wasmi,
                        feature = "wasmer-sys-llvm" => WasmBackend::Llvm,
                    }
                }
            };
            info!("Using the {wasm_backend:?} WASM backend");

            let wasmer_module_cache =
                Arc::new(make_module_cache(wasm_backend, spaces.wasm_store.clone()));

            Self {
                spaces,
                dna_resource_lock: tokio::sync::RwLock::new(()),
                running_cells: RwShare::new(IndexMap::new()),
                restoring_cells: RwShare::new(HashSet::new()),
                config,
                shutting_down: Arc::new(AtomicBool::new(false)),
                task_manager: TaskManagerClient::new(outcome_sender, tracing_scope),
                // Must be initialized later, since it requires an Arc<Conductor>
                outcomes_task: RwShare::new(None),
                admin_websocket_ports: RwShare::new(Vec::new()),
                scheduler: Arc::new(parking_lot::Mutex::new(None)),
                ribosome_store,
                #[cfg(feature = "test_utils")]
                inline_zome_store,
                keystore,
                holochain_p2p,
                post_commit,
                wasm_backend,
                wasmer_module_cache,
                app_auth_token_store: RwShare::default(),
                create_clone_cell_lock: Default::default(),
                app_broadcast: AppBroadcast::default(),
            }
        }

        /// A gate to put at the top of public functions to ensure that work is not
        /// attempted after a shutdown has been issued
        pub fn check_running(&self) -> ConductorResult<()> {
            if self
                .shutting_down
                .load(std::sync::atomic::Ordering::Relaxed)
            {
                Err(ConductorError::ShuttingDown)
            } else {
                Ok(())
            }
        }

        /// Take ownership of the TaskManagerClient as well as the task which completes
        /// when all managed tasks have completed
        pub fn detach_task_management(&self) -> Option<JoinHandle<TaskManagerResult>> {
            self.outcomes_task.share_mut(|tm| tm.take())
        }

        /// Broadcasts the shutdown signal to all managed tasks
        /// and returns a future to await for shutdown to complete.
        pub fn shutdown(self: Arc<Self>) -> JoinHandle<TaskManagerResult> {
            self.shutting_down
                .store(true, std::sync::atomic::Ordering::Relaxed);

            let mut tm = self.task_manager();
            let task = self.detach_task_management().expect("Attempting to shut down after already detaching task management or previous shutdown");

            tokio::task::spawn(async move {
                // Shutdown conductor tasks
                let running_cell_ids: Vec<_> = self
                    .running_cells
                    .share_mut(|c| c.keys().cloned().collect());
                let remove_cells_task = self.remove_cells(&running_cell_ids);

                tracing::info!("Sending shutdown signal to all managed tasks and removing cells.");
                let (.., result) = futures::join!(remove_cells_task, tm.shutdown().boxed(), task,);

                // Cells are removed and tasks stopped, so nothing new uses the network.
                tracing::info!("Closing the network.");
                self.holochain_p2p.close().await;

                result?
            })
        }

        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all, fields(scope=self.config.network.tracing_scope)))]
        pub(crate) async fn initialize_conductor(
            self: Arc<Self>,
            outcome_rx: OutcomeReceiver,
            admin_configs: Vec<AdminInterfaceConfig>,
        ) -> ConductorResult<()> {
            // Load the wasms and dna defs from the database and populate the RibosomeStore
            self.load_wasms_into_ribosomes().await?;

            info!("Conductor startup: Ribosomes loaded.");

            // Start the task manager
            self.outcomes_task.share_mut(|lock| {
                if lock.is_some() {
                    panic!("Cannot start task manager twice");
                }
                let task = spawn_task_outcome_handler(self.clone(), outcome_rx);
                *lock = Some(task);
            });

            self.clone().add_admin_interfaces(admin_configs).await?;

            info!("Conductor startup: admin interface(s) added.");

            self.clone().startup_app_interfaces().await?;

            info!("Conductor startup: app interfaces started.");

            // Determine cells to create
            let state = self.get_state().await?;
            // create cells with their config override
            for (_, app) in state.enabled_apps() {
                let config_override = Self::p2p_config_overrides(&app.manifest);
                let cell_ids = app.all_enabled_cells();
                self.clone()
                    .create_cells_and_startup(cell_ids, config_override)
                    .await?;
            }

            info!("Conductor startup: apps enabled.");

            // Resume the restore orchestrator for any app whose restore is in progress
            for (installed_app_id, _) in state.awaiting_restore_apps() {
                self.clone()
                    .spawn_restore_orchestrator(installed_app_id.clone());
            }

            // Start recording conductor uptime
            register_uptime_metric(std::time::Instant::now());

            Ok(())
        }
    }
}

/// Methods related to conductor interfaces
mod interface_impls {
    use super::*;
    use holochain_conductor_api::AppInterfaceInfo;
    use holochain_types::websocket::AllowedOrigins;

    impl Conductor {
        /// Spawn all admin interface tasks, register them with the TaskManager,
        /// and modify the conductor accordingly, based on the config passed in
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub async fn add_admin_interfaces(
            self: Arc<Self>,
            configs: Vec<AdminInterfaceConfig>,
        ) -> ConductorResult<Vec<u16>> {
            let admin_api = AdminInterfaceApi::new(self.clone());
            let tm = self.task_manager();

            // Closure to process each admin config item
            let spawn_from_config = |AdminInterfaceConfig { driver, .. }| {
                let admin_api = admin_api.clone();
                let tm = tm.clone();
                async move {
                    match driver {
                        InterfaceDriver::Websocket {
                            port,
                            danger_bind_addr,
                            allowed_origins,
                        } => {
                            let listener =
                                spawn_websocket_listener(port, danger_bind_addr, allowed_origins)
                                    .await?;
                            let port = listener.local_addrs()?[0].port();
                            spawn_admin_interface_tasks(
                                tm.clone(),
                                listener,
                                admin_api.clone(),
                                port,
                            );

                            InterfaceResult::Ok(port)
                        }
                    }
                }
            };

            // spawn interface tasks, collect their JoinHandles,
            // panic on errors.
            let ports: Result<Vec<_>, _> =
                future::join_all(configs.into_iter().map(spawn_from_config))
                    .await
                    .into_iter()
                    .collect();
            // Exit if the admin interfaces fail to be created
            let ports = ports.map_err(Box::new)?;

            for p in &ports {
                self.add_admin_port(*p);
            }

            Ok(ports)
        }

        /// Spawn a new app interface task, register it with the TaskManager,
        /// and modify the conductor accordingly, based on the config passed in.
        ///
        /// Returns the given or auto-chosen port number if giving an Ok Result
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub async fn add_app_interface(
            self: Arc<Self>,
            port: either::Either<u16, AppInterfaceId>,
            danger_bind_addr: Option<String>,
            allowed_origins: AllowedOrigins,
            installed_app_id: Option<InstalledAppId>,
        ) -> ConductorResult<u16> {
            let interface_id = match port {
                either::Either::Left(port) => AppInterfaceId::new(port),
                either::Either::Right(id) => id,
            };
            let port = interface_id.port();
            debug!("Attaching interface {}", port);
            let app_api = AppInterfaceApi::new(self.clone());

            let tm = self.task_manager();

            // TODO: RELIABILITY: Handle this task by restarting it if it fails and log the error
            let port = spawn_app_interface_task(
                tm.clone(),
                port,
                danger_bind_addr.clone(),
                allowed_origins.clone(),
                installed_app_id.clone(),
                app_api,
                self.app_broadcast.clone(),
            )
            .await
            .map_err(Box::new)?;

            let config = AppInterfaceConfig::websocket(
                port,
                danger_bind_addr,
                allowed_origins,
                installed_app_id,
            );
            self.update_state(|mut state| {
                state.app_interfaces.insert(interface_id, config);

                Ok(state)
            })
            .await?;
            debug!("App interface added at port: {}", port);
            Ok(port)
        }

        /// Returns a port which is guaranteed to have a websocket listener with an Admin interface
        /// on it. Useful for specifying port 0 and letting the OS choose a free port.
        pub fn get_arbitrary_admin_websocket_port(&self) -> Option<u16> {
            self.admin_websocket_ports.share_ref(|p| p.first().copied())
        }

        /// Give a list of networking ports taken up as running app interface tasks
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub async fn list_app_interfaces(&self) -> ConductorResult<Vec<AppInterfaceInfo>> {
            Ok(self
                .get_state()
                .await?
                .app_interfaces
                .values()
                .map(|config| AppInterfaceInfo {
                    port: config.driver.port(),
                    allowed_origins: config.driver.allowed_origins().clone(),
                    installed_app_id: config.installed_app_id.clone(),
                })
                .collect())
        }

        /// Start all app interfaces currently in state.
        /// This should only be run at conductor initialization.
        #[allow(irrefutable_let_patterns)]
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub(crate) async fn startup_app_interfaces(self: Arc<Self>) -> ConductorResult<()> {
            for (id, config) in &self.get_state().await?.app_interfaces {
                debug!("Starting up app interface: {:?}", id);
                let _ = self
                    .clone()
                    .add_app_interface(
                        either::Right(id.clone()),
                        config.driver.danger_bind_addr().cloned(),
                        config.driver.allowed_origins().clone(),
                        config.installed_app_id.clone(),
                    )
                    .await?;
            }
            Ok(())
        }
    }
}

/// DNA-related methods
mod dna_impls {
    use super::*;
    use crate::core::ribosome::Ribosome;

    impl Conductor {
        /// Get the list of hashes of all installed DNAs in this Conductor.
        ///
        /// This reads from the DNA definition store rather than the in-memory
        /// ribosome store. Ribosomes are loaded on demand, so the in-memory
        /// store may hold only a partial set (for example, the ribosomes of
        /// disabled or awaiting-memproof apps are not loaded). The database is
        /// the authoritative record of every registered and installed DNA.
        pub async fn list_dna_hashes(&self) -> ConductorResult<HashSet<DnaHash>> {
            Ok(self
                .spaces
                .dna_def_store
                .as_read()
                .list_dna_hashes()
                .await?)
        }

        /// Get a [`DnaDef`] from the [`RibosomeStore`]
        pub fn get_dna_def(&self, cell_id: &CellId) -> Option<DnaDefHashed> {
            self.ribosome_store()
                .share_ref(|ds| ds.get_dna_def(cell_id))
        }

        /// Get a [`DnaDefHashed`] from the DNA definition store.
        ///
        /// Unlike [`Conductor::get_dna_def`], which reads the in-memory ribosome
        /// store, this reads from the database — the authoritative record of
        /// every registered and installed DNA — so it also resolves DNAs whose
        /// ribosomes are not currently loaded (for example, disabled or
        /// awaiting-memproof apps). This keeps `GetDnaDefinition` consistent with
        /// `ListDnas`.
        pub async fn get_dna_definition(
            &self,
            cell_id: &CellId,
        ) -> ConductorResult<Option<DnaDefHashed>> {
            Ok(self.spaces.dna_def_store.as_read().get(cell_id).await?)
        }

        /// Get an [`EntryDef`] from the [`EntryDefBufferKey`]
        pub fn get_entry_def(&self, key: &EntryDefBufferKey) -> Option<EntryDef> {
            self.ribosome_store().share_ref(|ds| ds.get_entry_def(key))
        }

        /// Create a hash map of all existing DNA definitions, mapped to cell
        /// ids.
        pub async fn get_dna_definitions(
            &self,
            app: &InstalledApp,
        ) -> ConductorResult<IndexMap<CellId, DnaDefHashed>> {
            let mut dna_defs = IndexMap::new();
            for cell_id in app.all_cells() {
                let def = match self.spaces.dna_def_store.as_read().get(&cell_id).await? {
                    Some(def) => def,
                    None => return Err(ConductorError::DnaDefMissing(cell_id)),
                };
                dna_defs.insert(cell_id.to_owned(), def.to_owned());
            }
            Ok(dna_defs)
        }

        pub(crate) fn register_dna_entry_defs(
            &self,
            entry_defs: Vec<(EntryDefBufferKey, EntryDef)>,
        ) {
            self.ribosome_store
                .share_mut(|d| d.add_entry_defs(entry_defs));
        }

        pub(crate) fn add_ribosome_to_store(&self, cell_id: CellId, ribosome: Ribosome) {
            self.ribosome_store
                .share_mut(|d| d.add_ribosome(cell_id, ribosome));
        }

        pub(crate) async fn load_wasms_into_ribosomes(&self) -> ConductorResult<()> {
            let _resource_guard = self.dna_resource_lock.read().await;
            // Get all installed cells from conductor state
            let state = self.get_state().await?;

            let enabled_apps: Vec<_> = state.enabled_apps().map(|(_, app)| app.clone()).collect();
            for enabled_app in enabled_apps {
                self.load_wasms_into_ribosome_for_app_inner(&enabled_app)
                    .await?;
            }

            Ok(())
        }

        pub(crate) async fn load_wasms_into_ribosome_for_app(
            &self,
            installed_app: &InstalledApp,
        ) -> ConductorResult<()> {
            let _resource_guard = self.dna_resource_lock.read().await;
            self.load_wasms_into_ribosome_for_app_inner(installed_app)
                .await
        }

        /// Load an app's resources while the caller holds the DNA resource lock.
        pub(super) async fn load_wasms_into_ribosome_for_app_inner(
            &self,
            installed_app: &InstalledApp,
        ) -> ConductorResult<()> {
            let all_cells: Vec<CellId> = installed_app.all_cells().collect();

            // Retrieve DNA definitions from wasm database
            let mut dna_defs_with_cell_id = Vec::new();
            for cell_id in all_cells {
                let def = match self.spaces.dna_def_store.as_read().get(&cell_id).await? {
                    Some(def) => def,
                    None => return Err(ConductorError::DnaDefMissing(cell_id)),
                };
                dna_defs_with_cell_id.push((cell_id, def));
            }

            let entry_defs = self.spaces.entry_def_store.as_read().get_all().await?;

            // try to join all the tasks and return the list of dna files
            let ribosomes_with_cell_id_future =
                dna_defs_with_cell_id
                    .into_iter()
                    .map(|(cell_id, dna_def_hashed)| {
                        #[cfg(feature = "test_utils")]
                        let inline_zome_store = self.inline_zome_store.clone();
                        async move {
                            #[cfg(feature = "test_utils")]
                            {
                                let all_inline = dna_def_hashed
                                    .all_zomes()
                                    .into_iter()
                                    .all(|z| matches!(z.1, ZomeDef::Inline(_)));

                                if all_inline {
                                    let ribosome =
                                        crate::core::ribosome::inline_ribosome::InlineRibosome::new(
                                            dna_def_hashed.clone(),
                                            inline_zome_store,
                                        );
                                    return ConductorResult::Ok((
                                        cell_id,
                                        Ribosome::new(dna_def_hashed, ribosome).await?,
                                    ));
                                }
                            }

                            let ribosome = RealRibosome::new(
                                self.wasm_backend,
                                dna_def_hashed.clone(),
                                self.wasmer_module_cache.clone(),
                            )
                            .await?;
                            let ribosome = Ribosome::new(dna_def_hashed, ribosome).await?;

                            ConductorResult::Ok((cell_id, ribosome))
                        }
                    });

            let ribosomes_with_cell_id =
                futures::future::try_join_all(ribosomes_with_cell_id_future).await?;

            self.ribosome_store().share_mut(|ds| {
                ds.add_ribosomes(ribosomes_with_cell_id);
                ds.add_entry_defs(entry_defs);
            });

            Ok(())
        }

        /// Get the root environment directory.
        pub fn root_db_dir(&self) -> &PathBuf {
            &self.spaces.db_dir
        }

        /// Get the keystore.
        pub fn keystore(&self) -> &MetaLairClient {
            &self.keystore
        }

        /// Get a reference to the conductor's HolochainP2p.
        pub fn holochain_p2p(&self) -> &holochain_p2p::actor::DynHcP2p {
            &self.holochain_p2p
        }

        /// Remove cells from conductor state,
        /// then call cleanup on each cell, which stops its networking tasks.
        pub(crate) async fn remove_cells(&self, cell_ids: &[CellId]) {
            // Remove cells from conductor state
            let cells = self.running_cells.share_mut(|c| -> Vec<_> {
                cell_ids
                    .iter()
                    .filter_map(|cell_id| c.remove(cell_id))
                    .collect()
            });

            // Cleanup cells
            future::join_all(cells.into_iter().map(|cell| async move {
                if let Err(err) = cell.cleanup().await {
                    tracing::error!("Error cleaning up Cell: {:?}\nCellId: {}", err, cell.id());
                }
            }))
            .await;
        }

        pub(crate) async fn put_wasm_and_defs(
            &self,
            cell_id: CellId,
            ribosome: Ribosome,
        ) -> ConductorResult<Vec<(EntryDefBufferKey, EntryDef)>> {
            let dna_def = ribosome.dna_def().clone();
            let zome_defs = get_entry_defs(ribosome).await?;
            self.put_defs_in_databases(cell_id, dna_def, zome_defs)
                .await
        }

        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub(crate) async fn put_defs_in_databases(
            &self,
            cell_id: CellId,
            dna_def_hashed: DnaDefHashed,
            zome_defs: Vec<(EntryDefBufferKey, EntryDef)>,
        ) -> ConductorResult<Vec<(EntryDefBufferKey, EntryDef)>> {
            for (key, entry_def) in zome_defs.clone() {
                self.spaces.entry_def_store.put(key, &entry_def).await?;
            }

            self.spaces
                .dna_def_store
                .put(cell_id.agent_pubkey(), &dna_def_hashed.into_content())
                .await?;

            Ok(zome_defs)
        }

        /// Install a [`DnaFile`] in this Conductor
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub async fn register_dna_file(
            &self,
            cell_id: CellId,
            dna_file: DnaFile,
        ) -> ConductorResult<()> {
            let _resource_guard = self.dna_resource_lock.read().await;
            self.register_dna_file_inner(cell_id, dna_file).await
        }

        /// Register resources while the caller holds the DNA resource lock.
        pub(super) async fn register_dna_file_inner(
            &self,
            cell_id: CellId,
            dna_file: DnaFile,
        ) -> ConductorResult<()> {
            if self.get_ribosome(&cell_id).is_ok() {
                // ribosome for dna is already registered in store
                return Ok(());
            }

            // Store the WASM code for this DNA. Makes the code available to the `RealRibosome` to
            // load on demand.
            for (hash, code) in dna_file.code() {
                if !self.spaces.wasm_store.as_read().contains(hash).await? {
                    self.spaces
                        .wasm_store
                        .put(DnaWasmHashed::with_pre_hashed(code.clone(), hash.clone()))
                        .await?;
                }
            }

            #[cfg(feature = "test_utils")]
            for zome in dna_file.inline_zomes() {
                self.inline_zome_store
                    .insert(dna_file.dna_def_hashed().clone(), zome.clone());
            }

            #[allow(unused_labels)]
            let ribosome = 'build: {
                #[cfg(feature = "test_utils")]
                {
                    let all_inline = dna_file
                        .dna_def()
                        .all_zomes()
                        .all(|z| matches!(z.1, ZomeDef::Inline(_)));

                    if all_inline {
                        let ribosome = crate::core::ribosome::inline_ribosome::InlineRibosome::new(
                            dna_file.dna_def_hashed().clone(),
                            self.inline_zome_store.clone(),
                        );
                        break 'build Ribosome::new(dna_file.dna_def_hashed().clone(), ribosome)
                            .await?;
                    }
                }

                let ribosome = RealRibosome::new(
                    self.wasm_backend,
                    dna_file.dna_def_hashed().clone(),
                    self.wasmer_module_cache.clone(),
                )
                .await?;
                Ribosome::new(dna_file.dna_def_hashed().clone(), ribosome).await?
            };

            let entry_defs = self
                .put_wasm_and_defs(cell_id.clone(), ribosome.clone())
                .await?;

            self.register_dna_entry_defs(entry_defs);

            self.add_ribosome_to_store(cell_id, ribosome);

            Ok(())
        }
    }
}

/// Network-related methods
mod network_impls {
    use super::*;
    use crate::conductor::api::error::{
        zome_call_response_to_conductor_api_result, ConductorApiError,
    };
    use holochain_conductor_api::ZomeCallParamsSigned;
    use holochain_conductor_api::{DnaStorageInfo, StorageBlob, StorageInfo};
    use holochain_state::conductor::WitnessNonceResult;
    use holochain_zome_types::block::BlockTargetId;
    use kitsune2_api::Url;
    use zome_call_signature_verification::is_valid_signature;

    impl Conductor {
        /// Get signed agent info from the conductor
        pub async fn get_agent_infos(
            &self,
            maybe_dna_hashes: Option<Vec<DnaHash>>,
        ) -> ConductorApiResult<Vec<Arc<AgentInfoSigned>>> {
            let dna_hashes = match maybe_dna_hashes {
                Some(hashes) => hashes,
                None => self
                    .spaces
                    .get_from_spaces(|space| (*space.dna_hash).clone()),
            };

            let mut out = HashSet::new();
            for dna_hash in dna_hashes {
                let peer_store = self
                    .holochain_p2p
                    .peer_store(dna_hash.clone())
                    .await
                    .map_err(|err| ConductorApiError::Other(err.into()))?;
                let all_peers = peer_store.get_all().await?;
                out.extend(all_peers);
            }
            Ok(out.into_iter().collect())
        }

        /// Get signed agent info from the conductor for a given app
        pub async fn get_app_agent_infos(
            &self,
            installed_app_id: &InstalledAppId,
            maybe_dna_hashes: Option<Vec<DnaHash>>,
        ) -> ConductorApiResult<Vec<Arc<AgentInfoSigned>>> {
            let mut app_dnas = self.get_dna_hashes_for_app(installed_app_id).await?;

            if let Some(dna_hashes) = maybe_dna_hashes {
                app_dnas.retain(|h| dna_hashes.contains(h));
            };

            self.get_agent_infos(Some(app_dnas)).await
        }

        /// Get the content of the peer meta store(s) for an agent at a given Url
        /// for spaces (dna hashes) of a specific app
        pub async fn app_peer_meta_info(
            &self,
            installed_app_id: &InstalledAppId,
            url: Url,
            maybe_dna_hashes: Option<Vec<DnaHash>>,
        ) -> ConductorApiResult<BTreeMap<DnaHash, BTreeMap<String, PeerMetaInfo>>> {
            let mut app_hashes = self.get_dna_hashes_for_app(installed_app_id).await?;
            if let Some(dna_hashes) = maybe_dna_hashes {
                app_hashes.retain(|h| dna_hashes.contains(h));
            }
            self.peer_meta_info(url, Some(app_hashes)).await
        }

        /// Get the content of the peer meta store(s) for an agent at a given Url
        pub async fn peer_meta_info(
            &self,
            url: Url,
            maybe_dna_hashes: Option<Vec<DnaHash>>,
        ) -> ConductorApiResult<BTreeMap<DnaHash, BTreeMap<String, PeerMetaInfo>>> {
            let mut space_ids = self
                .spaces
                .get_from_spaces(|space| (*space.dna_hash).clone());

            if let Some(dna_hashes) = maybe_dna_hashes {
                space_ids.retain(|dna_hash| dna_hashes.contains(dna_hash));
            }

            if space_ids.is_empty() {
                return Err(ConductorApiError::Other(
                    "No cell found for the provided dna hashes.".into(),
                ));
            }

            let mut all_infos = BTreeMap::new();

            for dna_hash in space_ids {
                let store = self.spaces.peer_meta_store(&dna_hash)?;
                let entries = store
                    .as_read()
                    .get_all_by_url(url.as_str())
                    .await
                    .map_err(|e| ConductorApiError::Other(e.into()))?;

                let infos = entries
                    .into_iter()
                    .map(|entry| {
                        let meta_value: serde_json::Value =
                            serde_json::from_slice(&entry.meta_value)
                                .map_err(|e| ConductorApiError::Other(e.into()))?;
                        let peer_meta_info = PeerMetaInfo {
                            meta_value,
                            expires_at: entry
                                .expires_at
                                .map(|seconds| Timestamp::from_micros(seconds * 1_000_000)),
                        };

                        Ok((entry.meta_key, peer_meta_info))
                    })
                    .collect::<ConductorApiResult<_>>()?;

                all_infos.insert(dna_hash, infos);
            }

            Ok(all_infos)
        }

        pub(crate) async fn witness_nonce_from_calling_agent(
            &self,
            agent: AgentPubKey,
            nonce: Nonce256Bits,
            expires: Timestamp,
        ) -> ConductorResult<WitnessNonceResult> {
            self.spaces
                .conductor_store
                .witness_nonce(agent, nonce, Timestamp::now(), expires)
                .await
                .map_err(ConductorError::other)
        }

        /// Check if some target is blocked.
        pub async fn is_blocked(
            &self,
            input: BlockTargetId,
            timestamp: Timestamp,
        ) -> ConductorResult<bool> {
            self.spaces
                .is_blocked(input, timestamp, self.holochain_p2p.clone())
                .await
        }

        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub(crate) async fn storage_info(&self) -> ConductorResult<StorageInfo> {
            let state = self.get_state().await?;

            let all_dna: HashMap<DnaHash, Vec<InstalledAppId>> = HashMap::new();
            let all_dna =
                state
                    .installed_apps()
                    .iter()
                    .fold(all_dna, |mut acc, (installed_app_id, app)| {
                        for cell_id in app.all_cells() {
                            acc.entry(cell_id.dna_hash().clone())
                                .or_default()
                                .push(installed_app_id.clone());
                        }

                        acc
                    });

            let app_data_blobs =
                futures::future::join_all(all_dna.iter().map(|(dna_hash, used_by)| async {
                    self.storage_info_for_dna(dna_hash, used_by).await
                }))
                .await
                .into_iter()
                .collect::<Result<Vec<StorageBlob>, ConductorError>>()?;

            Ok(StorageInfo {
                blobs: app_data_blobs,
            })
        }

        async fn storage_info_for_dna(
            &self,
            dna_hash: &DnaHash,
            used_by: &[InstalledAppId],
        ) -> ConductorResult<StorageBlob> {
            // Get the storage sizes from the DhtStore.
            let dht_store = self.get_or_create_dht_store(dna_hash)?.as_read();

            Ok(StorageBlob::Dna(DnaStorageInfo {
                dht_data_size_on_disk: dht_store.size_on_disk().await? as usize,
                dht_data_size: dht_store.used_size().await? as usize,
                dna_hash: dna_hash.clone(),
                used_by: used_by.to_vec(),
            }))
        }

        /// List all host functions provided by this conductor for wasms.
        pub async fn list_wasm_host_functions(&self) -> ConductorApiResult<Vec<String>> {
            Ok(
                RealRibosome::tooling_imports(self.wasm_backend, self.spaces.wasm_store.clone())
                    .await?,
            )
        }

        /// Handle a zome call coming from outside of the conductor, e.g. through the ConductorApi.
        pub async fn handle_external_zome_call(
            &self,
            zome_call_params_signed: ZomeCallParamsSigned,
        ) -> ConductorApiResult<ZomeCallResult> {
            let zome_call_params = zome_call_params_signed
                .bytes
                .clone()
                .decode::<ZomeCallParams>()
                .map_err(|e| ConductorApiError::SerializationError(e.into()))?;
            if !is_valid_signature(
                &zome_call_params.provenance,
                zome_call_params_signed.bytes.as_bytes(),
                &zome_call_params_signed.signature,
            )
            .await?
            {
                return Ok(Ok(ZomeCallResponse::AuthenticationFailed(
                    zome_call_params_signed.signature,
                    zome_call_params.provenance,
                )));
            }

            self.call_zome(zome_call_params.clone()).await
        }

        /// Invoke a zome function on a Cell
        pub async fn call_zome(
            &self,
            params: ZomeCallParams,
        ) -> ConductorApiResult<ZomeCallResult> {
            let cell = self.cell_by_id(&params.cell_id).await?;
            Ok(cell.call_zome(params, None).await?)
        }

        pub(crate) async fn call_zome_with_workspace(
            &self,
            params: ZomeCallParams,
            workspace_lock: SourceChainWorkspace,
        ) -> ConductorApiResult<ZomeCallResult> {
            debug!(cell_id = ?params.cell_id);
            let cell = self.cell_by_id(&params.cell_id).await?;
            Ok(cell.call_zome(params, Some(workspace_lock)).await?)
        }

        /// Make a zome call with deserialization and some error unwrapping built in
        pub async fn easy_call_zome<I, O, Z>(
            &self,
            provenance: &AgentPubKey,
            cap_secret: Option<CapSecret>,
            cell_id: CellId,
            zome_name: Z,
            fn_name: impl Into<FunctionName>,
            payload: I,
        ) -> ConductorApiResult<O>
        where
            ZomeName: From<Z>,
            I: Serialize + std::fmt::Debug,
            O: serde::de::DeserializeOwned + std::fmt::Debug,
        {
            let payload = ExternIO::encode(payload).expect("Couldn't serialize payload");
            let now = Timestamp::now();
            let (nonce, expires_at) =
                holochain_nonce::fresh_nonce(now).map_err(ConductorApiError::Other)?;
            let call_params = ZomeCallParams {
                cell_id,
                zome_name: zome_name.into(),
                fn_name: fn_name.into(),
                cap_secret,
                provenance: provenance.clone(),
                payload,
                nonce,
                expires_at,
            };
            let response = self.call_zome(call_params).await;
            match response {
                Ok(Ok(response)) => Ok(zome_call_response_to_conductor_api_result(response)?),
                Ok(Err(error)) => Err(ConductorApiError::Other(Box::new(error))),
                Err(error) => Err(error),
            }
        }
    }
}

/// Common install app flags.
#[derive(Default)]
pub struct InstallAppCommonFlags {
    /// From [`AppManifestV0::allow_deferred_memproofs`]
    pub defer_memproofs: bool,
    /// From [`InstallAppPayload::ignore_genesis_failure`]
    pub ignore_genesis_failure: bool,
    /// From [`InstallAppPayload::restore_from_dht`]
    pub restore_from_dht: bool,
}

/// Methods related to app installation and management
///
/// Tests related to app installation can be found in ../../tests/tests/app_installation/mod.rs
mod app_impls {
    use super::*;
    use holochain_conductor_api::CellInfo;

    impl Conductor {
        /// Install an app from minimal elements, without needing to construct a whole AppBundle.
        // (This function constructs a bundle under the hood.)
        // This is just a convenience for testing.
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        #[cfg(feature = "test_utils")]
        pub(crate) async fn install_app_minimal(
            self: Arc<Self>,
            installed_app_id: InstalledAppId,
            agent: Option<AgentPubKey>,
            data: &[(impl DnaWithRole, Option<MembraneProof>)],
            network_seed: Option<NetworkSeed>,
            flags: Option<InstallAppCommonFlags>,
        ) -> ConductorResult<AgentPubKey> {
            let dnas_with_roles: Vec<_> = data.iter().map(|(dr, _)| dr).cloned().collect();
            let manifest = app_manifest_from_dnas(&dnas_with_roles, 255, false, network_seed);

            self.install_app_with_manifest(installed_app_id, agent, data, flags, manifest)
                .await
        }

        /// Like [`Self::install_app_minimal`] but with a custom manifest.
        ///
        // This is just a convenience for testing.
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        #[cfg(feature = "test_utils")]
        pub(crate) async fn install_app_with_manifest(
            self: Arc<Self>,
            installed_app_id: InstalledAppId,
            agent: Option<AgentPubKey>,
            data: &[(impl DnaWithRole, Option<MembraneProof>)],
            flags: Option<InstallAppCommonFlags>,
            manifest: AppManifest,
        ) -> ConductorResult<AgentPubKey> {
            let (dnas_to_register, role_assignments): (Vec<_>, Vec<_>) = data
                .iter()
                .map(|(dr, mp)| {
                    let dna = dr.dna().clone();
                    let dna_hash = dna.dna_hash().clone();
                    let dnas_to_register = (dna, mp.clone());
                    let role_assignments =
                        (dr.role(), AppRolePrimary::new(dna_hash, true, 255).into());
                    (dnas_to_register, role_assignments)
                })
                .unzip();

            let ops = AppRoleResolution {
                dnas_to_register,
                role_assignments,
            };

            let app = self
                .install_app_common(
                    installed_app_id,
                    manifest,
                    agent.clone(),
                    ops,
                    flags.unwrap_or(InstallAppCommonFlags {
                        defer_memproofs: false,
                        ignore_genesis_failure: false,
                        restore_from_dht: false,
                    }),
                    InitPropertiesMap::new(),
                )
                .await?;

            Ok(app.agent_key().clone())
        }

        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        async fn install_app_common(
            self: Arc<Self>,
            installed_app_id: InstalledAppId,
            manifest: AppManifest,
            agent_key: Option<AgentPubKey>,
            ops: AppRoleResolution,
            flags: InstallAppCommonFlags,
            init_properties: InitPropertiesMap,
        ) -> ConductorResult<InstalledApp> {
            // Keep registered resources alive through genesis until the app is
            // persisted and cleanup can see its DNA references.
            let _resource_guard = self.dna_resource_lock.read().await;

            if flags.restore_from_dht {
                if agent_key.is_none() {
                    return Err(ConductorError::InvalidInstallAppPayload(
                        "restore_from_dht requires agent_key to be specified".to_string(),
                    ));
                }

                if !init_properties.is_empty() {
                    return Err(ConductorError::InvalidInstallAppPayload(
                        "restore_from_dht cannot be combined with init_properties".to_string(),
                    ));
                }

                if flags.defer_memproofs {
                    return Err(ConductorError::InvalidInstallAppPayload(
                        "restore_from_dht cannot be combined with defer_memproofs".to_string(),
                    ));
                }

                if ops.dnas_to_register.iter().any(|(_, mp)| mp.is_some()) {
                    return Err(ConductorError::InvalidInstallAppPayload(
                        "restore_from_dht cannot be combined with membrane_proofs".to_string(),
                    ));
                }
            }

            let agent_key = match agent_key {
                Some(key) => key,
                None => {
                    // No agent key given. Generate a new key.
                    self.keystore.new_sign_keypair_random().await?
                }
            };

            let cells_to_create = ops.cells_to_create(agent_key.clone());

            // check if cells_to_create contains a cell identical to an existing one
            let state = self.get_state().await?;
            let all_cells: HashSet<_> = state
                .installed_apps()
                .values()
                .flat_map(|app| app.all_cells())
                .collect();
            let maybe_duplicate_cell_id = cells_to_create
                .iter()
                .find(|(cell_id, _)| all_cells.contains(cell_id));
            if let Some((duplicate_cell_id, _)) = maybe_duplicate_cell_id {
                return Err(ConductorError::CellAlreadyExists(
                    duplicate_cell_id.to_owned(),
                ));
            };

            for (dna, _) in ops.dnas_to_register {
                let cell_id = CellId::new(dna.dna_hash().clone(), agent_key.clone());
                self.register_dna_file_inner(cell_id, dna).await?;
            }

            if flags.restore_from_dht {
                let roles = ops.role_assignments;
                let app = InstalledAppCommon::new(
                    installed_app_id.clone(),
                    agent_key.clone(),
                    roles,
                    manifest,
                    Timestamp::now(),
                )?;

                let (_, app) = self
                    .update_state_prime(move |mut state| {
                        let app = state.add_app_awaiting_restore(app)?;
                        Ok((state, app))
                    })
                    .await?;

                self.clone().spawn_restore_orchestrator(installed_app_id);

                Ok(app)
            } else if flags.defer_memproofs {
                let roles = ops.role_assignments;
                let app = InstalledAppCommon::new(
                    installed_app_id.clone(),
                    agent_key.clone(),
                    roles,
                    manifest,
                    Timestamp::now(),
                )?;

                let (_, app) = self
                    .update_state_prime(move |mut state| {
                        let app = state.add_app_awaiting_memproofs(app)?;
                        Ok((state, app))
                    })
                    .await?;
                Ok(app)
            } else {
                let genesis_result =
                    crate::conductor::conductor::genesis_cells(self.clone(), cells_to_create).await;

                if genesis_result.is_ok() || flags.ignore_genesis_failure {
                    let roles = ops.role_assignments;
                    let app = InstalledAppCommon::new(
                        installed_app_id.clone(),
                        agent_key.clone(),
                        roles,
                        manifest,
                        Timestamp::now(),
                    )?;

                    for cell in app.all_cells() {
                        if let Ok(ribosome) = self.get_ribosome(&cell) {
                            ribosome.genesis_complete().await;
                        }
                    }

                    // Write the app row and init_properties atomically so the app
                    // can never be enabled into a state where init_properties are missing.
                    let disabled_app = self.add_disabled_app_to_db(app, init_properties).await?;

                    // Return the result, which be may be an error if no_rollback was specified
                    genesis_result.map(|_| disabled_app)
                } else if let Err(err) = genesis_result {
                    Err(err)
                } else {
                    unreachable!()
                }
            }
        }

        /// Install DNAs and set up Cells as specified by an AppBundle
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub async fn install_app_bundle(
            self: Arc<Self>,
            payload: InstallAppPayload,
        ) -> ConductorResult<InstalledApp> {
            let InstallAppPayload {
                source,
                agent_key,
                installed_app_id,
                network_seed,
                roles_settings,
                ignore_genesis_failure,
                restore_from_dht,
            } = payload;

            if let Some(ref key) = agent_key {
                let keys_in_lair = self.keystore.list_public_keys().await?;
                if !keys_in_lair.contains(key) {
                    return Err(ConductorError::AgentKeyNotInKeystore(key.clone()));
                }
            }

            let modifiers = get_modifiers_map_from_role_settings(&roles_settings);
            let membrane_proofs = get_memproof_map_from_role_settings(&roles_settings);
            let existing_cells = get_existing_cells_map_from_role_settings(&roles_settings);
            let init_properties = get_init_properties_map_from_role_settings(&roles_settings);

            let bundle = {
                let original_bundle = source.resolve().await?;
                let mut manifest = original_bundle.manifest().to_owned();
                if let Some(network_seed) = network_seed {
                    manifest.set_network_seed(network_seed);
                }
                manifest.override_modifiers(modifiers)?;
                AppBundle::from(original_bundle.into_inner().update_manifest(manifest)?)
            };

            let manifest = bundle.manifest().clone();

            // Use deferred memproofs only if no memproofs are provided for any of the roles.
            // If a memproof is provided for any of the roles, it will override the app wide
            // allow_deferred_memproofs setting and the provided memproofs will be used immediately.
            let defer_memproofs = match &manifest {
                AppManifest::V0(m) => m.allow_deferred_memproofs && membrane_proofs.is_empty(),
            };

            let flags = InstallAppCommonFlags {
                defer_memproofs,
                ignore_genesis_failure,
                restore_from_dht,
            };

            let installed_app_id =
                installed_app_id.unwrap_or_else(|| manifest.app_name().to_owned());

            let ops = bundle
                .resolve_cells(membrane_proofs, existing_cells)
                .await?;

            // Reject any init_properties whose role name is unknown or belongs to a
            // non-provisioned role (UseExisting / CloneOnly cells have no init callback).
            for role_name in init_properties.keys() {
                let role = manifest
                    .app_roles()
                    .into_iter()
                    .find(|r| &r.name == role_name)
                    .ok_or_else(|| {
                        ConductorError::InitPropertiesError(format!(
                            "init_properties specifies unknown role '{role_name}'"
                        ))
                    })?;
                if !matches!(
                    role.provisioning,
                    None | Some(CellProvisioning::Create { .. })
                ) {
                    return Err(ConductorError::InitPropertiesError(format!(
                        "init_properties specifies role '{role_name}' which is not a provisioned cell"
                    )));
                }
            }

            let app = self
                .clone()
                .install_app_common(
                    installed_app_id.clone(),
                    manifest,
                    agent_key,
                    ops,
                    flags,
                    init_properties,
                )
                .await?;

            Ok(app)
        }

        /// Uninstall an app, removing all traces of it including its cells.
        ///
        /// This will fail if the app is depended upon by other apps via the UseExisting
        /// cell provisioning strategy, in which case the dependent app(s) would first need
        /// to be uninstalled, or the `force` param can be set to true.
        #[cfg_attr(feature = "instrument", tracing::instrument(skip(self)))]
        pub async fn uninstall_app(
            self: Arc<Self>,
            installed_app_id: &InstalledAppId,
            force: bool,
        ) -> ConductorResult<()> {
            let state = self.get_state().await?;
            let deps = state.get_dependent_apps(installed_app_id, true)?;

            // Only uninstall the app if there are no protected dependents,
            // or if force is used
            if force || deps.is_empty() {
                let app = state.get_app(installed_app_id)?;
                let cells_to_remove = app.all_cells().collect::<Vec<_>>();

                // Remove the app from state first so app-status reconciliation
                // cannot restart its cells while they are being torn down.
                self.remove_app_from_db(installed_app_id).await?;
                tracing::debug!(msg = "Removed app from db.", app = ?app);

                // Stop the cells next so their workflows and networking release
                // the databases before we delete them. Deleting databases out
                // from under running cells leaves background tasks querying
                // files that no longer exist.
                self.remove_cells(&cells_to_remove).await;

                // Delete the cells' databases and drop the now-unused spaces.
                self.delete_cell_databases(cells_to_remove.clone()).await?;

                // Remove the app's signal broadcast from conductor.
                let installed_app_ids = self
                    .get_state()
                    .await?
                    .installed_apps()
                    .iter()
                    .map(|(app_id, _)| app_id.clone())
                    .collect::<HashSet<_>>();
                self.app_broadcast.retain(installed_app_ids);

                Ok(())
            } else {
                Err(ConductorError::AppHasDependents(
                    installed_app_id.clone(),
                    deps,
                ))
            }
        }

        /// List active AppIds
        pub async fn list_enabled_apps(&self) -> ConductorResult<Vec<InstalledAppId>> {
            let state = self.get_state().await?;
            Ok(state.enabled_apps().map(|(id, _)| id).cloned().collect())
        }

        /// List Apps with their information,
        /// sorted by their installed_at timestamp, in descending order
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub async fn list_apps(
            &self,
            status_filter: Option<AppStatusFilter>,
        ) -> ConductorResult<Vec<AppInfo>> {
            use AppStatusFilter::*;
            let conductor_state = self.get_state().await?;

            let apps_ids: Vec<&String> = match status_filter {
                Some(Enabled) => conductor_state.enabled_apps().map(|(id, _)| id).collect(),
                Some(Disabled) => conductor_state.disabled_apps().map(|(id, _)| id).collect(),
                Some(AwaitingMemproofs) => conductor_state
                    .awaiting_memproofs_apps()
                    .map(|(id, _)| id)
                    .collect(),
                Some(AwaitingRestore) => conductor_state
                    .awaiting_restore_apps()
                    .map(|(id, _)| id)
                    .collect(),
                Some(Unrecoverable) => conductor_state
                    .installed_apps()
                    .iter()
                    .filter(|(_, app)| matches!(&app.status, AppStatus::Unrecoverable(..)))
                    .map(|(id, _)| id)
                    .collect(),
                None => conductor_state.installed_apps().keys().collect(),
            };

            let mut app_infos: Vec<AppInfo> = futures::future::join_all(
                apps_ids
                    .into_iter()
                    .map(|app_id| self.get_app_info_inner(app_id, &conductor_state)),
            )
            .await
            .into_iter()
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect();
            app_infos.sort_by_key(|app_info| std::cmp::Reverse(app_info.installed_at));

            Ok(app_infos)
        }

        /// Get the IDs of all active installed Apps which use this Cell
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub async fn list_enabled_apps_for_dependent_cell_id(
            &self,
            cell_id: &CellId,
        ) -> ConductorResult<HashSet<InstalledAppId>> {
            Ok(self
                .get_state()
                .await?
                .enabled_apps()
                .filter(|(_, v)| v.all_cells().any(|i| i == *cell_id))
                .map(|(k, _)| k)
                .cloned()
                .collect())
        }

        /// Find the ID of the first active installed App which uses this Cell
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub async fn find_cell_with_role_alongside_cell(
            &self,
            cell_id: &CellId,
            role_name: &RoleName,
        ) -> ConductorResult<Option<CellId>> {
            Ok(self
                .get_state()
                .await?
                .enabled_apps()
                .find(|(_, enabled_app)| enabled_app.all_cells().any(|i| i == *cell_id))
                .and_then(|(_, enabled_app)| {
                    enabled_app.role(role_name).ok().map(|role| match role {
                        AppRoleAssignment::Primary(primary) => {
                            CellId::new(primary.dna_hash().clone(), enabled_app.agent_key().clone())
                        }
                        AppRoleAssignment::Dependency(dependency) => dependency.cell_id.clone(),
                    })
                }))
        }

        /// Get the IDs of all active installed Apps which use this Dna
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub async fn list_enabled_apps_for_dependent_dna_hash(
            &self,
            dna_hash: &DnaHash,
        ) -> ConductorResult<HashSet<InstalledAppId>> {
            Ok(self
                .get_state()
                .await?
                .enabled_apps()
                .filter(|(_, v)| v.all_cells().any(|i| i.dna_hash() == dna_hash))
                .map(|(k, _)| k)
                .cloned()
                .collect())
        }

        /// Get info about an installed App, regardless of status
        pub async fn get_app_info(
            &self,
            installed_app_id: &InstalledAppId,
        ) -> ConductorResult<Option<AppInfo>> {
            let state = self.get_state().await?;
            let maybe_app_info = self.get_app_info_inner(installed_app_id, &state).await?;
            Ok(maybe_app_info)
        }

        /// Run genesis for cells of an app which was installed using `allow_deferred_memproofs`
        pub async fn provide_memproofs(
            self: Arc<Self>,
            installed_app_id: &InstalledAppId,
            mut memproofs: MemproofMap,
        ) -> ConductorResult<()> {
            let _resource_guard = self.dna_resource_lock.read().await;
            let state = self.get_state().await?;

            let app = state.get_app(installed_app_id)?;
            let cells_to_genesis = app
                .primary_roles()
                .map(|(role_name, role)| {
                    (
                        CellId::new(role.dna_hash().clone(), app.agent_key.clone()),
                        memproofs.remove(role_name),
                    )
                })
                .collect();

            self.load_wasms_into_ribosome_for_app_inner(app).await?;

            crate::conductor::conductor::genesis_cells(self.clone(), cells_to_genesis).await?;

            // Evict the modules loaded for genesis from the in-memory cache, mirroring
            // the non-deferred install path. They will be rebuilt on demand if needed.
            for cell in app.all_cells() {
                if let Ok(ribosome) = self.get_ribosome(&cell) {
                    ribosome.genesis_complete().await;
                }
            }

            self.update_state({
                let installed_app_id = installed_app_id.clone();
                move |mut state| {
                    let app = state.get_app_mut(&installed_app_id)?;
                    app.status =
                        AppStatus::Disabled(DisabledAppReason::NotStartedAfterProvidingMemproofs);
                    Ok(state)
                }
            })
            .await?;

            Ok(())
        }

        async fn get_app_info_inner(
            &self,
            app_id: &InstalledAppId,
            state: &ConductorState,
        ) -> ConductorResult<Option<AppInfo>> {
            match state.get_app(app_id) {
                Err(_) => Ok(None),
                Ok(app) => {
                    let dna_definitions = self.get_dna_definitions(app).await?;
                    Ok(Some(AppInfo::from_installed_app(app, &dna_definitions)))
                }
            }
        }

        pub(crate) async fn get_dna_hashes_for_app(
            &self,
            installed_app_id: &InstalledAppId,
        ) -> ConductorResult<Vec<DnaHash>> {
            let app_info = self.get_app_info(installed_app_id).await?.ok_or_else(|| {
                ConductorError::other(format!("App not installed: {installed_app_id}"))
            })?;

            let mut app_dnas: HashSet<DnaHash> = HashSet::new();
            for cell_infos in app_info.cell_info.values() {
                for cell_info in cell_infos {
                    let dna = match cell_info {
                        CellInfo::Provisioned(cell) => cell.cell_id.dna_hash().clone(),
                        CellInfo::Cloned(cell) => cell.cell_id.dna_hash().clone(),
                        CellInfo::Stem(cell) => cell.original_dna_hash.clone(),
                    };
                    app_dnas.insert(dna);
                }
            }

            Ok(app_dnas.into_iter().collect())
        }
    }
}

/// The backoff duration between retrying restore attempts. Used for a cell's own retryable states
/// (peer disagreement, incomplete chain, pending warrants) and between cells if the per-app
/// orchestrator needs to wait.
const RESTORE_RETRY_DELAY: std::time::Duration = std::time::Duration::from_secs(5);

/// Methods related to the per-app source-chain-restore orchestrator. The per-cell workflow itself
/// lives in [`crate::core::workflow::restore_workflow`]. This module drives that workflow for each
/// of an app's cells and determines the app-level status and signals from the per-cell results.
mod restore_impls {
    use super::*;
    use holochain_types::cell_config_overrides::CellConfigOverrides;

    impl Conductor {
        /// Spawn the per-app restore orchestrator as a conductor-managed task, so it is cancelled
        /// if the conductor shuts down mid-restore. Errors are logged but not propagated, since a
        /// failed attempt is recoverable by a conductor restart rather than something that should
        /// affect other managed tasks.
        ///
        /// Used at install time, for a fresh `restore_from_dht` install, and during conductor
        /// startup to resume any app left in [`AppStatus::AwaitingRestore`] by an unexpected
        /// shutdown.
        pub(crate) fn spawn_restore_orchestrator(
            self: Arc<Self>,
            installed_app_id: InstalledAppId,
        ) {
            self.task_manager().add_conductor_task_ignored(
                "restore_orchestrator",
                move || async move {
                    if let Err(err) =
                        run_restore_orchestrator(self, installed_app_id.clone()).await
                    {
                        tracing::error!(?err, %installed_app_id, "Restore orchestrator stopped due to an error. A conductor restart will retry the restore");
                    }
                    Ok(())
                },
            );
        }
    }

    /// Drives the [`restore_workflow`] across every provisioned cell of the `installed_app_id`, in
    /// order, stopping at the first permanent failure. Determines the app's status and emits the
    /// corresponding [`SystemSignal`] as each cell, and eventually the whole app, settles.
    ///
    /// A cell-workflow error is treated as an exception which should not lead to a retry. Instead,
    /// the error is returned to the caller, leaving the app in [`AppStatus::AwaitingRestore`]. A
    /// future conductor restart will rerun the orchestrator from scratch. This is the same recovery
    /// path a mid-restore crash takes.
    async fn run_restore_orchestrator(
        conductor: ConductorHandle,
        installed_app_id: InstalledAppId,
    ) -> ConductorResult<()> {
        let state = conductor.get_state().await?;
        let app = state.get_app(&installed_app_id)?;
        let cell_ids: Vec<CellId> = app
            .provisioned_cells()
            .map(|(_, cell_id)| cell_id)
            .collect();

        // Required for gossip received during restore, otherwise it fails validation as DnaMissing
        conductor.load_wasms_into_ribosome_for_app(app).await?;

        let app_config_override = Conductor::p2p_config_overrides(&app.manifest);
        let quorum = conductor.config.restore_chain_quorum;

        for cell_id in cell_ids {
            // Same merge `enable_app` uses before join. The manifest carries
            // URLs only; conductor `space_overrides` add this DNA's bootstrap,
            // relay, and auth. The first join creates the Kitsune space.
            let config_override =
                conductor.resolve_cell_overrides(cell_id.dna_hash(), app_config_override.clone());
            let (cascade, dht_store, network, sys_validation_trigger) =
                join_network_and_build_restore_cascade(&conductor, &cell_id, config_override)
                    .await?;

            // Marks the cell as undergoing chain restore for the lifetime of this guard
            let _restoring_guard = RestoringCellGuard::new(conductor.clone(), cell_id.clone())?;

            let outcome = restore_workflow(
                cell_id.clone(),
                cascade,
                dht_store,
                quorum,
                RESTORE_RETRY_DELAY,
                sys_validation_trigger,
            )
            .await?;

            let signal_tx = conductor
                .app_broadcast
                .create_send_handle(installed_app_id.clone());

            match outcome {
                RestoreOutcome::Complete => {
                    signal_tx
                        .send(Signal::System(SystemSignal::RestoreComplete {
                            cell_id: cell_id.clone(),
                        }))
                        .ok();
                }
                RestoreOutcome::PermanentFailure(reason) => {
                    // Cell will never run, so it should leave the network to not linger as a peer.
                    if let Err(err) = network.leave(cell_id.agent_pubkey().clone()).await {
                        tracing::warn!(
                            ?err,
                            ?cell_id,
                            "Failed to leave the network for a permanently failed restore cell"
                        );
                    }

                    conductor
                        .update_state_prime({
                            let installed_app_id = installed_app_id.clone();
                            let cell_id = cell_id.clone();
                            let reason = reason.clone();
                            move |mut state| {
                                let app = state.get_app_mut(&installed_app_id)?;
                                app.status = AppStatus::Unrecoverable(cell_id, reason);
                                Ok((state, ()))
                            }
                        })
                        .await?;
                    signal_tx
                        .send(Signal::System(SystemSignal::RestoreFailed {
                            cell_id,
                            reason,
                        }))
                        .ok();
                    return Ok(());
                }
            }
        }

        conductor
            .update_state_prime({
                let installed_app_id = installed_app_id.clone();
                move |mut state| {
                    let app = state.get_app_mut(&installed_app_id)?;
                    app.status = AppStatus::Disabled(DisabledAppReason::NeverStarted);
                    Ok((state, ()))
                }
            })
            .await?;

        conductor
            .app_broadcast
            .create_send_handle(installed_app_id.clone())
            .send(Signal::System(SystemSignal::AppRestoreComplete {
                installed_app_id,
            }))
            .ok();

        Ok(())
    }

    /// Joins the cell's agent to the DNA's network and builds restore's cascade and store.
    ///
    /// Joining the network is required, otherwise the cell wouldn't join until the app is enabled
    /// and any P2P query against it would fail. The joined network handle is returned so the caller
    /// can leave it again if restore ends in permanent failure. `config_override` is the per-cell
    /// value `enable_app` joins with: the app manifest merged with this DNA's conductor
    /// `space_overrides`, so restore does not create the space without that bootstrap, relay,
    /// and auth.
    ///
    /// Also spawns (or reuses, if already running for this DNA) the sys/app validation, integration
    /// and validation-receipt consumers, and returns the sys-validation trigger. A restoring cell
    /// has not gone through [`Cell::create`], so without this, warrants staged by the restore
    /// workflow would sit in limbo forever with nothing to process them.
    async fn join_network_and_build_restore_cascade(
        conductor: &ConductorHandle,
        cell_id: &CellId,
        config_override: Option<CellConfigOverrides>,
    ) -> ConductorResult<(
        CascadeImpl,
        DhtStore,
        holochain_p2p::DynHolochainP2pDna,
        TriggerSender,
    )> {
        let space = conductor.get_or_create_space(cell_id.dna_hash())?;
        let dht_store = space.dht_store.clone();
        let network = Arc::new(holochain_p2p::HolochainP2pDna::new(
            conductor.holochain_p2p().clone(),
            cell_id.dna_hash().clone(),
        ));
        network
            .join(cell_id.agent_pubkey().clone(), None, config_override)
            .await?;
        let cascade = CascadeImpl::empty(dht_store.clone()).with_network(network.clone());

        // No publish consumer runs during restore (republishing is deferred to `enable_app`,
        // which spawns one covering every `ChainOpPublish` row already written by then), so the
        // trigger threaded into app/sys validation here has no consumer behind it. Triggering it
        // is a harmless no-op.
        let (dummy_publish_trigger, _) = TriggerSender::new();
        let triggers = spawn_space_validation_consumers(
            Arc::new(cell_id.dna_hash().clone()),
            network.clone(),
            &space,
            conductor.clone(),
            dummy_publish_trigger,
        );
        // In case this DNA space already has warrants sitting in limbo from a previous run of
        // this cell's restore (e.g. after a crash), give sys validation an immediate nudge rather
        // than waiting for a fresh warrant to be staged.
        triggers.sys_validation.trigger(&"restore_workflow");

        Ok((cascade, dht_store, network, triggers.sys_validation))
    }

    /// Keeps the `cell_id` marked as restoring for as long as the guard is alive, so
    /// `get_representative_agent` treats it as having a valid representative agent. Unmarks it on
    /// drop so it stays correct during normal completion and any failures.
    struct RestoringCellGuard {
        conductor: ConductorHandle,
        cell_id: CellId,
    }

    impl RestoringCellGuard {
        /// Fails if cell is already marked so there can't be overlapping guards for the same cell.
        fn new(conductor: ConductorHandle, cell_id: CellId) -> ConductorResult<Self> {
            if !conductor.mark_cell_restoring(cell_id.clone()) {
                return Err(ConductorError::other(format!(
                    "cell {cell_id:?} is already marked as restoring"
                )));
            }
            Ok(Self { conductor, cell_id })
        }
    }

    impl Drop for RestoringCellGuard {
        fn drop(&mut self) {
            self.conductor.unmark_cell_restoring(&self.cell_id);
        }
    }
}

/// Methods related to cell access
mod cell_impls {
    use super::*;

    /// Classifies why a cell belonging to `app` is registered but not running.
    fn cell_unavailable_reason(app: &InstalledApp, cell_id: &CellId) -> CellUnavailableReason {
        match &app.status {
            AppStatus::Disabled(reason) => CellUnavailableReason::AppDisabled(reason.clone()),
            AppStatus::AwaitingMemproofs => CellUnavailableReason::AppAwaitingMemproofs,
            AppStatus::AwaitingRestore => CellUnavailableReason::AppAwaitingRestore,
            AppStatus::Unrecoverable(_, reason) => {
                CellUnavailableReason::AppUnrecoverable(reason.clone())
            }
            // The app runs its cells, so the cell is either a disabled clone or still starting.
            AppStatus::Enabled => {
                if app.disabled_clone_cell_ids().any(|id| id == *cell_id) {
                    CellUnavailableReason::CloneCellDisabled
                } else {
                    CellUnavailableReason::NotStarted
                }
            }
        }
    }

    impl Conductor {
        pub(crate) async fn cell_by_id(&self, cell_id: &CellId) -> ConductorResult<Arc<Cell>> {
            // Can only get a cell from the running_cells list
            if let Some(cell) = self.running_cells.share_ref(|c| c.get(cell_id).cloned()) {
                Ok(cell)
            } else {
                // If not in running_cells list, find the app that owns the cell so the caller
                // learns why it isn't callable, or that it isn't registered at all.
                let state = self.get_state().await?;
                let owning_app = state
                    .installed_apps()
                    .values()
                    .find(|app| app.all_cells().any(|id| id == *cell_id));
                match owning_app {
                    Some(app) => Err(ConductorError::CellNotRunning(
                        cell_id.clone(),
                        cell_unavailable_reason(app, cell_id),
                    )),
                    None => Err(ConductorError::CellMissing(cell_id.clone())),
                }
            }
        }

        /// Iterator over cells which are fully "live", meaning they have been
        /// fully initialized and are registered with the kitsune network layer.
        /// Generally used to handle conductor interface requests.
        ///
        /// If a cell is in `running_cells`, then it is "live".
        pub fn running_cell_ids(&self) -> HashSet<CellId> {
            self.running_cells
                .share_ref(|cells| cells.keys().cloned().collect())
        }

        /// Cell IDs currently undergoing source-chain restore.
        /// See [`Self::restoring_cells`] for why this exists alongside `running_cell_ids`.
        pub(crate) fn restoring_cell_ids(&self) -> HashSet<CellId> {
            self.restoring_cells.share_ref(|cells| cells.clone())
        }

        /// Marks the `cell_id` as undergoing source-chain restore. Must be paired with
        /// [`Self::unmark_cell_restoring`] once restore ends for the cell, success or failure.
        ///
        /// Returns `false` without changing anything if `cell_id` was already marked.
        pub(crate) fn mark_cell_restoring(&self, cell_id: CellId) -> bool {
            self.restoring_cells
                .share_mut(|cells| cells.insert(cell_id))
        }

        /// Unmarks the `cell_id` as undergoing source-chain restore due to a successful restore or
        /// a failure. Reverses [`Self::mark_cell_restoring`].
        pub(crate) fn unmark_cell_restoring(&self, cell_id: &CellId) {
            self.restoring_cells.share_mut(|cells| {
                cells.remove(cell_id);
            });
        }

        /// Returns all installed cells which are forward compatible with the specified DNA,
        /// including direct matches, by examining the "lineage" specified by DNAs of currently installed cells.
        ///
        /// Each DnaDef specifies a "lineage" field of DNA hashes, which indicates that the DNA is forward-compatible
        /// with the DNAs specified in its lineage. If the DnaHash parameter is contained within the lineage of any
        /// installed cell's DNA, that cell will be returned in the result set, since it has declared
        /// itself forward-compatible.
        #[cfg(feature = "unstable-migration")]
        pub async fn cells_by_dna_lineage(
            &self,
            dna_hash: &DnaHash,
        ) -> ConductorResult<holochain_conductor_api::CompatibleCells> {
            // TODO: OPTIMIZE: cache the DNA lineages
            use std::collections::BTreeSet;
            Ok(self
                .get_state()
                .await?
                // Look in all installed apps
                .installed_apps()
                .values()
                .filter_map(|app| {
                    let cells_in_lineage: BTreeSet<_> = app
                        // Look in all cells for the app
                        .all_cells()
                        .filter_map(|cell_id| {
                            let cell_dna_hash = cell_id.dna_hash();
                            if cell_dna_hash == dna_hash {
                                // If a direct hit, include this CellId in the list of candidates
                                Some(cell_id.clone())
                            } else {
                                // If this cell *contains* the given DNA in *its* lineage, include it.
                                self.get_dna_def(&cell_id)
                                    .map(|dna_def| dna_def.lineage.contains(dna_hash))
                                    .unwrap_or(false)
                                    .then(|| cell_id.clone())
                            }
                        })
                        .collect();
                    if cells_in_lineage.is_empty() {
                        None
                    } else {
                        Some((app.installed_app_id.clone(), cells_in_lineage))
                    }
                })
                .collect())
        }
    }

    #[cfg(test)]
    mod cell_unavailable_reason_tests {
        use super::*;
        use ::fixt::prelude::*;
        use holo_hash::fixt::{AgentPubKeyFixturator, DnaHashFixturator};

        /// Builds an app with one provisioned cell and one disabled clone, returning both cell IDs.
        fn app_with_status(status: AppStatus) -> (InstalledApp, CellId, CellId) {
            let agent = fixt!(AgentPubKey);
            let base_dna_hash = fixt!(DnaHash);
            let clone_dna_hash = fixt!(DnaHash);
            let role_name: RoleName = "role".into();

            let manifest = AppManifestCurrentBuilder::default()
                .name("test".into())
                .description(None)
                .roles(vec![AppRoleManifest {
                    name: role_name.clone(),
                    dna: AppRoleDnaManifest {
                        path: None,
                        modifiers: DnaModifiersOpt::none(),
                        installed_hash: Some(base_dna_hash.clone().into()),
                        clone_limit: 1,
                    },
                    provisioning: Some(CellProvisioning::Create { deferred: false }),
                }])
                .allow_deferred_memproofs(false)
                .build()
                .unwrap()
                .into();

            let mut primary = AppRolePrimary::new(base_dna_hash.clone(), true, 1);
            primary
                .disabled_clones
                .insert(CloneId::new(&role_name, 0), clone_dna_hash.clone());

            let app = InstalledApp::new(
                InstalledAppCommon::new(
                    "app".to_string(),
                    agent.clone(),
                    [(role_name, AppRoleAssignment::Primary(primary))],
                    manifest,
                    Timestamp::now(),
                )
                .unwrap(),
                status,
            );

            (
                app,
                CellId::new(base_dna_hash, agent.clone()),
                CellId::new(clone_dna_hash, agent),
            )
        }

        #[test]
        fn disabled_app_reports_the_disabled_reason() {
            let (app, cell_id, _) =
                app_with_status(AppStatus::Disabled(DisabledAppReason::NeverStarted));
            assert_eq!(
                cell_unavailable_reason(&app, &cell_id),
                CellUnavailableReason::AppDisabled(DisabledAppReason::NeverStarted)
            );
        }

        #[test]
        fn app_awaiting_memproofs_is_distinguished() {
            let (app, cell_id, _) = app_with_status(AppStatus::AwaitingMemproofs);
            assert_eq!(
                cell_unavailable_reason(&app, &cell_id),
                CellUnavailableReason::AppAwaitingMemproofs
            );
        }

        #[test]
        fn app_awaiting_restore_is_distinguished() {
            let (app, cell_id, _) = app_with_status(AppStatus::AwaitingRestore);
            assert_eq!(
                cell_unavailable_reason(&app, &cell_id),
                CellUnavailableReason::AppAwaitingRestore
            );
        }

        #[test]
        fn unrecoverable_app_carries_the_failure_reason() {
            let summary = WarrantSummary {
                author: fixt!(AgentPubKey),
                warrantee: fixt!(AgentPubKey),
                timestamp: Timestamp::from_micros(1_000_000),
            };
            let reason = UnrecoverableCellReason::ChainForkWarrant(Box::new(summary));
            let (app, cell_id, _) = app_with_status(AppStatus::Unrecoverable(
                CellId::new(fixt!(DnaHash), fixt!(AgentPubKey)),
                reason.clone(),
            ));
            assert_eq!(
                cell_unavailable_reason(&app, &cell_id),
                CellUnavailableReason::AppUnrecoverable(reason)
            );
        }

        #[test]
        fn disabled_clone_of_an_enabled_app_is_not_reported_as_an_app_problem() {
            let (app, _, clone_cell_id) = app_with_status(AppStatus::Enabled);
            assert_eq!(
                cell_unavailable_reason(&app, &clone_cell_id),
                CellUnavailableReason::CloneCellDisabled
            );
        }

        #[test]
        fn enabled_app_with_a_cell_yet_to_start_reports_not_started() {
            let (app, cell_id, _) = app_with_status(AppStatus::Enabled);
            assert_eq!(
                cell_unavailable_reason(&app, &cell_id),
                CellUnavailableReason::NotStarted
            );
        }
    }
}

/// Methods related to clone cell management
mod clone_cell_impls {
    use super::*;
    use holochain_zome_types::prelude::ClonedCell;

    impl Conductor {
        /// Create a new cell in an existing app based on an existing DNA.
        ///
        /// Cells of an invalid agent key cannot be cloned.
        pub async fn create_clone_cell(
            self: Arc<Self>,
            installed_app_id: &InstalledAppId,
            payload: CreateCloneCellPayload,
        ) -> ConductorResult<ClonedCell> {
            let _resource_guard = self.dna_resource_lock.read().await;
            let CreateCloneCellPayload {
                role_name,
                modifiers,
                membrane_proof,
                name,
                init_properties,
            } = payload;

            if !modifiers.has_some_option_set() {
                return Err(ConductorError::CloneCellError(
                    "neither network_seed nor properties provided for clone cell".to_string(),
                ));
            }

            // The duplicate cell check, genesis and the state update are not atomic. Without this
            // lock, two simultaneous calls for the identical clone cell both run genesis and fork
            // the source chain of the clone cell.
            let conductor = self.clone();
            let _create_clone_cell_guard = conductor.create_clone_cell_lock.lock().await;

            let state = self.get_state().await?;
            let app = state.get_app(installed_app_id)?;
            let app_role = app.primary_role(&role_name)?;
            if app_role.is_provisioned {
                // Check source chain if agent key is valid
                let source_chain = SourceChain::new(
                    self.get_or_create_dht_store(app_role.dna_hash())?,
                    self.keystore.clone(),
                    app.agent_key().clone(),
                )
                .await?;
                source_chain.valid_create_agent_key_action().await?;
            }
            // Register the clone cell DNA and run genesis before the clone cell is added to the
            // app, as `install_app_common` does. A failed genesis must not leave a cell without
            // genesis in the conductor state, because the conductor cannot start with such a cell.
            let (clone_cell_id, original_dna_hash, name, dna_modifiers) = self
                .register_clone_cell_dna(
                    installed_app_id,
                    app.agent_key.clone(),
                    &role_name,
                    modifiers.serialized()?,
                    name,
                )
                .await?;

            // run genesis on cloned cell
            let cells = vec![(clone_cell_id.clone(), membrane_proof)];
            crate::conductor::conductor::genesis_cells(self.clone(), cells).await?;

            // add cell to app
            let clone_cell = self
                .add_clone_cell_to_app(
                    installed_app_id.clone(),
                    role_name.clone(),
                    clone_cell_id,
                    original_dna_hash,
                    name,
                    dna_modifiers,
                    init_properties,
                )
                .await?;
            let state = self.get_state().await?;
            let app = state.get_app(installed_app_id)?;
            let p2p_config_override = Self::p2p_config_overrides(&app.manifest);
            self.clone()
                .create_cells_and_startup_inner(
                    [clone_cell.cell_id.clone()].into_iter(),
                    p2p_config_override,
                )
                .await?;
            Ok(clone_cell)
        }

        /// Disable a clone cell.
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub(crate) async fn disable_clone_cell(
            &self,
            installed_app_id: &InstalledAppId,
            DisableCloneCellPayload { clone_cell_id }: &DisableCloneCellPayload,
        ) -> ConductorResult<()> {
            let (_, removed_cell_id) = self
                .update_state_prime({
                    let app_id = installed_app_id.clone();
                    let clone_cell_id = clone_cell_id.to_owned();
                    move |mut state| {
                        let app = state.get_app_mut(&app_id)?;
                        let clone_id = app.get_clone_id(&clone_cell_id)?;
                        let dna_hash = app.get_clone_dna_hash(&clone_cell_id)?;
                        app.disable_clone_cell(&clone_id)?;
                        let cell_id = CellId::new(dna_hash, app.agent_key().clone());
                        Ok((state, cell_id))
                    }
                })
                .await?;
            self.remove_cells(&[removed_cell_id]).await;
            Ok(())
        }

        /// Enable a disabled clone cell.
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub async fn enable_clone_cell(
            self: Arc<Self>,
            installed_app_id: &InstalledAppId,
            payload: &EnableCloneCellPayload,
        ) -> ConductorResult<ClonedCell> {
            let _resource_guard = self.dna_resource_lock.read().await;
            let conductor = self.clone();
            let (_, enabled_cell) = self
                .update_state_prime({
                    let app_id = installed_app_id.clone();
                    let clone_cell_id = payload.clone_cell_id.to_owned();
                    move |mut state| {
                        let app = state.get_app_mut(&app_id)?;
                        let clone_id = app.get_clone_id(&clone_cell_id)?;
                        let (cell_id, _) = app.enable_clone_cell(&clone_id)?.into_inner();
                        let app_role = app.primary_role(&clone_id.as_base_role_name())?;
                        let original_dna_hash = app_role.dna_hash().clone();
                        let ribosome = conductor.get_ribosome(&cell_id)?;
                        let dna_def = ribosome.dna_def();
                        let dna_modifiers = dna_def.modifiers.clone();
                        let name = dna_def.name.clone();
                        let enabled_cell = ClonedCell {
                            cell_id,
                            clone_id,
                            original_dna_hash,
                            dna_modifiers,
                            name,
                            enabled: true,
                        };
                        Ok((state, enabled_cell))
                    }
                })
                .await?;

            let state = self.get_state().await?;
            let app = state.get_app(installed_app_id)?;
            let p2p_config_override = Self::p2p_config_overrides(&app.manifest);

            self.clone()
                .create_cells_and_startup_inner(
                    [enabled_cell.cell_id.clone()].into_iter(),
                    p2p_config_override,
                )
                .await?;
            Ok(enabled_cell)
        }

        /// Delete a clone cell.
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub(crate) async fn delete_clone_cell(
            &self,
            DeleteCloneCellPayload {
                app_id,
                clone_cell_id,
            }: &DeleteCloneCellPayload,
        ) -> ConductorResult<()> {
            let (_, (cell_id, clone_id)) = self
                .update_state_prime({
                    let app_id = app_id.clone();
                    let clone_cell_id = clone_cell_id.clone();
                    move |mut state| {
                        let app = state.get_app_mut(&app_id)?;
                        let cell_id = app
                            .disabled_clone_cells()
                            .find(|(id, cell_id)| match &clone_cell_id {
                                CloneCellId::CloneId(clone_id) => *id == clone_id,
                                CloneCellId::DnaHash(dna_hash) => cell_id.dna_hash() == dna_hash,
                            })
                            .expect("disabled clone cell not part of this app")
                            .1;
                        let clone_id = app.get_clone_id(&clone_cell_id)?;
                        app.delete_clone_cell(&clone_id)?;
                        Ok((state, (cell_id, clone_id)))
                    }
                })
                .await?;
            // The clone is already gone from the state, so neither cleanup can be retried
            // through it. Attempt both and report the first error.
            run_both_cleanups(
                self.delete_cell_databases(vec![cell_id]),
                self.spaces
                    .conductor_store
                    .delete_init_properties(app_id, &clone_id.to_string())
                    .map_err(ConductorError::from),
            )
            .await
        }
    }
}

/// Methods related to management of app and cell status
mod app_status_impls {
    use super::*;
    use crate::conductor::cell::error::CellResult;
    use holochain_types::cell_config_overrides::CellConfigOverrides;

    impl Conductor {
        /// Resolve the effective [`CellConfigOverrides`] for a cell by merging:
        /// 1. App manifest overrides (highest priority)
        /// 2. Conductor `space_overrides` for this DNA hash (fallback)
        ///
        /// If neither source provides any overrides, returns the app_overrides as-is.
        pub(super) fn resolve_cell_overrides(
            &self,
            dna_hash: &DnaHash,
            app_overrides: Option<CellConfigOverrides>,
        ) -> Option<CellConfigOverrides> {
            let space_key = DnaHashB64::from(dna_hash.clone()).to_string();
            let conductor_override = self.config.network.space_overrides.get(&space_key);

            match (app_overrides, conductor_override) {
                (Some(app), None) => Some(app),
                (app, Some(conductor)) => {
                    let mut merged = app.unwrap_or_default();
                    conductor.fill_cell_overrides(&mut merged);
                    if merged.base64_relay_auth_material.is_some() && merged.relay_url.is_none() {
                        tracing::warn!(
                            %space_key,
                            "space override sets a relay credential but neither it nor the app manifest sets a relay_url; the credential is not used"
                        );
                    }
                    if merged.is_overriding() {
                        Some(merged)
                    } else {
                        None
                    }
                }
                (None, None) => None,
            }
        }

        /// Instantiate cells, add them to the conductor's state, then initialize them.
        pub(crate) async fn create_cells_and_startup(
            self: Arc<Self>,
            cell_ids: impl Iterator<Item = CellId>,
            app_config_override: Option<CellConfigOverrides>,
        ) -> ConductorResult<()> {
            let _resource_guard = self.dna_resource_lock.read().await;
            self.clone()
                .create_cells_and_startup_inner(cell_ids, app_config_override)
                .await
        }

        /// Start cells while the caller holds the DNA resource lock.
        pub(super) async fn create_cells_and_startup_inner(
            self: Arc<Self>,
            cell_ids: impl Iterator<Item = CellId>,
            app_config_override: Option<CellConfigOverrides>,
        ) -> ConductorResult<()> {
            let cells_to_create = cell_ids.map(|cell_id| {
                let handle = self.clone();
                let overrides =
                    handle.resolve_cell_overrides(cell_id.dna_hash(), app_config_override.clone());
                async move { handle.clone().create_cell(&cell_id, overrides).await }
            });
            // Create cells with bounded parallelism (max 5 concurrent)
            let cells = futures::stream::iter(cells_to_create)
                .buffer_unordered(5)
                .collect::<Vec<_>>()
                .await
                .into_iter()
                .collect::<Result<Vec<_>, _>>()?;

            let (new_cells, triggers): (Vec<_>, Vec<_>) = cells.into_iter().unzip();
            let new_cells_map: IndexMap<CellId, Arc<Cell>> = new_cells
                .into_iter()
                .map(|c| (c.id().clone(), Arc::new(c)))
                .collect();
            let new_cell_ids: HashSet<_> = new_cells_map.keys().cloned().collect();

            // Add agents to local agent store in kitsune with bounded parallelism (max 10 concurrent)
            let join_futures = new_cells_map
                .values()
                .enumerate()
                .map(|(i, cell)| {
                    let config_override = self
                        .resolve_cell_overrides(cell.id().dna_hash(), app_config_override.clone());
                    let cell_id = cell.id().clone();
                    let agent_pubkey = cell_id.agent_pubkey().clone();
                    let holochain_p2p_dna = cell.holochain_p2p_dna().clone();
                    async move {
                        if let Err(e) = holochain_p2p_dna
                            .join(agent_pubkey, None, config_override)
                            .await
                        {
                            tracing::error!(?e, ?cell_id, "Network join failed.");
                        }
                    }
                    .instrument(tracing::info_span!("network join task", ?i))
                })
                .collect::<Vec<_>>();
            futures::stream::iter(join_futures)
                .buffer_unordered(10)
                .collect::<Vec<_>>()
                .await;

            // Add cells to conductor state as running cells
            self.running_cells.share_mut(|cells| {
                cells.extend(new_cells_map.clone());
                tracing::debug!(?new_cell_ids, "added cells to running_cells");
            });

            // Trigger cell workflows
            for trigger in triggers {
                trigger.initialize_workflows();
            }

            Ok(())
        }

        /// Instantiate a cell.
        async fn create_cell(
            self: Arc<Self>,
            cell_id: &CellId,
            overrides: Option<CellConfigOverrides>,
        ) -> CellResult<(Cell, InitialQueueTriggers)> {
            // check if there are any cell with the same DNA with a different overrides' config.
            let overrides = overrides.unwrap_or_default();
            if let Some(conflicting_cell_id) =
                self.check_p2p_overrides_conflicting(cell_id.dna_hash(), &overrides)
            {
                let conflicting_app_id = self
                    .find_app_containing_cell(&conflicting_cell_id)
                    .await
                    .ok()
                    .flatten()
                    .map(|app| Box::new(app.installed_app_id.clone()));
                let app_id = self
                    .find_app_containing_cell(cell_id)
                    .await
                    .ok()
                    .flatten()
                    .map(|app| Box::new(app.installed_app_id.clone()));
                return Err(CellError::P2pConfigOverridesConflict {
                    app_id,
                    cell_id: cell_id.clone(),
                    conflicting_app_id,
                    conflicting_cell_id,
                });
            }

            let holochain_p2p_cell = holochain_p2p::HolochainP2pDna::new(
                self.holochain_p2p.clone(),
                cell_id.dna_hash().clone(),
            );
            let space = self
                .get_or_create_space(cell_id.dna_hash())
                .map_err(|e| CellError::FailedToCreateDnaSpace(e.into()))?;
            let signal_tx = self
                .get_signal_tx(cell_id)
                .await
                .map_err(|err| CellError::ConductorError(Box::new(err)))?;
            tracing::info!(?cell_id, "Creating a cell");
            Cell::create(
                cell_id.clone(),
                self.clone(),
                space,
                holochain_p2p_cell,
                signal_tx,
                overrides,
            )
            .await
        }

        /// Enable an installed app
        #[cfg_attr(feature = "instrument", tracing::instrument(skip(self)))]
        pub async fn enable_app(
            self: Arc<Self>,
            app_id: InstalledAppId,
        ) -> ConductorResult<InstalledApp> {
            let _resource_guard = self.dna_resource_lock.read().await;
            // Check if app can be enabled.
            let state = self.clone().get_state().await?;
            let app = state.get_app(&app_id)?;
            match app.status {
                AppStatus::AwaitingMemproofs => {
                    return Err(ConductorError::AppStatusError(
                        "App is awaiting membrane proofs and cannot be enabled.".to_string(),
                    ));
                }
                AppStatus::AwaitingRestore => {
                    return Err(ConductorError::AppStatusError(
                        "App is awaiting source chain restore and cannot be enabled.".to_string(),
                    ));
                }
                AppStatus::Unrecoverable(_, _) => {
                    return Err(ConductorError::AppStatusError(
                        "App's source chain restore failed permanently. It cannot be enabled and must be uninstalled.".to_string(),
                    ));
                }

                // If app is already enabled, short circuit here.
                AppStatus::Enabled => return Ok(app.clone()),

                AppStatus::Disabled(_) => {}
            }

            self.load_wasms_into_ribosome_for_app_inner(app).await?;

            // Prepare module config overrides from app manifest
            let config_override = Self::p2p_config_overrides(&app.manifest);

            // Determine cells to create
            let cell_ids_in_app = app.all_enabled_cells();
            self.clone()
                .create_cells_and_startup_inner(cell_ids_in_app, config_override)
                .await?;

            // Set app status to enabled in conductor state.
            let (_, app) = self
                .update_state_prime(move |mut state| {
                    let app = state.get_app_mut(&app_id)?;
                    app.status = AppStatus::Enabled;
                    let app = app.clone();
                    Ok((state, app))
                })
                .await?;
            Ok(app)
        }

        /// Disable an installed app
        #[cfg_attr(feature = "instrument", tracing::instrument(skip(self)))]
        pub async fn disable_app(
            self: Arc<Self>,
            app_id: InstalledAppId,
            reason: DisabledAppReason,
        ) -> ConductorResult<InstalledApp> {
            let state = self.clone().get_state().await?;
            let app = state.get_app(&app_id)?;

            // If app is already disabled, short circuit here.
            if matches!(app.status, AppStatus::Disabled(_)) {
                return Ok(app.clone());
            }

            // Remove cells from state.
            let cell_ids_to_cleanup = app.all_cells().collect::<Vec<_>>();
            self.remove_cells(&cell_ids_to_cleanup).await;

            // Set app status to disabled.
            let (_, app) = self
                .update_state_prime(move |mut state| {
                    let app = state.get_app_mut(&app_id)?;
                    app.status = AppStatus::Disabled(reason);
                    let app = app.clone();
                    Ok((state, app))
                })
                .await?;
            Ok(app)
        }

        /// Register an app as disabled in the database
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub(crate) async fn add_disabled_app_to_db(
            &self,
            app: InstalledAppCommon,
            init_properties: InitPropertiesMap,
        ) -> ConductorResult<InstalledApp> {
            let app_id = app.id().to_string();
            let (_, disabled_app) = self
                .update_state_prime_and_init_properties(
                    move |mut state| {
                        let disabled_app = state.add_app(app)?;
                        Ok((state, disabled_app, init_properties))
                    },
                    &app_id,
                )
                .await?;
            Ok(disabled_app)
        }

        /// Get from [`AppManifest`] the [`CellConfigOverrides`] to apply when creating cells for the app.
        ///
        /// Manifests carry bootstrap and relay URLs only. Per-space auth,
        /// including `base64_relay_auth_material`, is filled from the conductor
        /// `space_overrides` in [`Self::resolve_cell_overrides`].
        pub(crate) fn p2p_config_overrides(manifest: &AppManifest) -> Option<CellConfigOverrides> {
            let mut overrides = CellConfigOverrides::default();
            match manifest {
                AppManifest::V0(manifest) => {
                    overrides.bootstrap_url = manifest.bootstrap_url.clone();
                    overrides.relay_url = manifest.relay_url.clone();
                }
            }
            if overrides.is_overriding() {
                Some(overrides)
            } else {
                None
            }
        }

        /// Check whether there is any already installed app with conflicting P2P overrides.
        ///
        /// If there is a conflicting app, return its [`CellId`].
        pub(crate) fn check_p2p_overrides_conflicting(
            &self,
            dna_hash: &DnaHash,
            overrides: &CellConfigOverrides,
        ) -> Option<CellId> {
            self.running_cells.share_ref(|c| {
                c.values().find_map(|cell| {
                    if cell.id().dna_hash() == dna_hash && cell.overrides() != overrides {
                        Some(cell.id().clone())
                    } else {
                        None
                    }
                })
            })
        }
    }
}

/// Methods related to management of Conductor state
mod state_impls {
    use super::*;

    impl Conductor {
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub(crate) async fn get_state(&self) -> ConductorResult<ConductorState> {
            self.spaces.get_state().await
        }

        /// Update the internal state with a pure function mapping old state to new
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub(crate) async fn update_state<F>(&self, f: F) -> ConductorResult<ConductorState>
        where
            F: Send + FnOnce(ConductorState) -> ConductorResult<ConductorState> + 'static,
        {
            self.spaces.update_state(f).await
        }

        /// Update the internal state with a pure function mapping old state to new,
        /// writing the `init_properties` rows returned by `f` for `app_id` in the same transaction.
        ///
        /// When the returned `init_properties` are empty the `app_id` is not used. Callers
        /// that do not need to persist init properties should use [`Self::update_state_prime`].
        ///
        /// Any value produced by the state change will be the output of this function.
        pub(crate) async fn update_state_prime_and_init_properties<F, O>(
            &self,
            f: F,
            app_id: &str,
        ) -> ConductorResult<(ConductorState, O)>
        where
            F: FnOnce(ConductorState) -> ConductorResult<(ConductorState, O, InitPropertiesMap)>
                + Send
                + 'static,
            O: Send + 'static,
        {
            self.check_running()?;
            self.spaces.update_state_prime(f, app_id).await
        }

        /// Convenience wrapper around [`Self::update_state_prime_and_init_properties`] for callers
        /// that do not need to persist init properties.
        pub(crate) async fn update_state_prime<F, O>(
            &self,
            f: F,
        ) -> ConductorResult<(ConductorState, O)>
        where
            F: FnOnce(ConductorState) -> ConductorResult<(ConductorState, O)> + Send + 'static,
            O: Send + 'static,
        {
            self.update_state_prime_and_init_properties(
                move |state| {
                    let (state, output) = f(state)?;
                    Ok((state, output, InitPropertiesMap::new()))
                },
                "",
            )
            .await
        }
    }
}

/// Methods related to zome function scheduling
mod scheduler_impls {
    use super::*;

    impl Conductor {
        pub(super) fn set_scheduler(&self, join_handle: tokio::task::JoinHandle<()>) {
            let mut scheduler = self.scheduler.lock();
            if let Some(existing_join_handle) = &*scheduler {
                existing_join_handle.abort();
            }
            *scheduler = Some(join_handle);
        }

        /// Start the scheduler. None is not an option.
        /// Calling this will:
        /// - Delete/unschedule all ephemeral scheduled functions GLOBALLY
        /// - Add an interval that runs IN ADDITION to previous invocations
        ///
        /// So ideally this would be called ONCE per conductor lifecycle ONLY.
        #[cfg_attr(feature = "instrument", tracing::instrument(skip(self)))]
        pub(crate) async fn start_scheduler(
            self: Arc<Self>,
            interval_period: std::time::Duration,
        ) -> StateMutationResult<()> {
            // Clear all ephemeral cruft in all spaces before starting a
            // scheduler. One call per space clears every author.
            let tasks = self.spaces.get_from_spaces(|space| {
                let dht_store = space.dht_store.clone();
                async move {
                    if let Err(e) = dht_store.delete_all_ephemeral_scheduled_functions().await {
                        error!("error clearing ephemeral scheduled functions: {:?}", e);
                    }
                }
            });

            futures::future::join_all(tasks).await;

            let scheduler_handle = self.clone();
            self.set_scheduler(tokio::task::spawn(async move {
                let mut interval = tokio::time::interval(interval_period);
                loop {
                    interval.tick().await;
                    scheduler_handle
                        .clone()
                        .dispatch_scheduled_fns(Timestamp::now())
                        .await;
                }
            }));

            Ok(())
        }

        /// The scheduler wants to dispatch any functions that are due.
        pub(crate) async fn dispatch_scheduled_fns(self: Arc<Self>, now: Timestamp) {
            let cell_arcs = {
                let mut cell_arcs = vec![];
                for cell_id in self.running_cell_ids() {
                    if let Ok(cell_arc) = self.cell_by_id(&cell_id).await {
                        cell_arcs.push(cell_arc);
                    }
                }
                cell_arcs
            };

            let tasks = cell_arcs
                .into_iter()
                .map(|cell_arc| cell_arc.dispatch_scheduled_fns(now));
            futures::future::join_all(tasks).await;
        }
    }
}

/// Miscellaneous methods
mod misc_impls {
    use super::{state_dump_helpers::peer_store_dump, *};
    use holochain_conductor_api::{CellInfo, JsonDump};
    use holochain_keystore::AgentPubKeyExt;
    use holochain_zome_types::prelude::Entry;
    use kitsune2_api::SpaceId;
    use std::sync::atomic::Ordering;

    impl Conductor {
        /// Grant a zome call capability for a cell
        pub async fn grant_zome_call_capability(
            self: &Arc<Self>,
            payload: GrantZomeCallCapabilityPayload,
        ) -> ConductorApiResult<ActionHash> {
            let GrantZomeCallCapabilityPayload { cell_id, cap_grant } = payload;

            self.commit_cap_grant(cell_id, cap_grant.into()).await
        }

        /// Grants the capability to send direct signals to a cell.
        ///
        /// # Errors
        ///
        /// Returns an error if the cell cannot initialize or the grant cannot be committed.
        pub async fn grant_direct_signal_capability(
            self: &Arc<Self>,
            cell_id: CellId,
            tag: String,
            constraint: GrantConstraint,
        ) -> ConductorApiResult<ActionHash> {
            self.commit_cap_grant(cell_id, CapGrant::new_direct_signal_grant(tag, constraint))
                .await
        }

        /// Grants the capability to send direct signals to a cell of the given app.
        ///
        /// Fails without committing anything when the cell does not belong to the app.
        ///
        /// # Errors
        ///
        /// Returns an error if the app or cell is unavailable, the cell does not belong to the
        /// app, initialization fails, or the grant cannot be committed.
        pub async fn grant_direct_signal_capability_for_app(
            self: &Arc<Self>,
            installed_app_id: &InstalledAppId,
            cell_id: CellId,
            tag: String,
            constraint: GrantConstraint,
        ) -> ConductorApiResult<ActionHash> {
            let state = self.get_state().await?;
            let installed_app = state.get_app(installed_app_id)?;
            // `all_cells()` borrows from `state`; binding the result forces the
            // iterator to drop before `state` does (E0597).
            let belongs_to_app = installed_app.all_cells().any(|id| id == cell_id);
            if !belongs_to_app {
                return Err(ConductorApiError::Other("Cell not found in app".into()));
            }

            self.grant_direct_signal_capability(cell_id, tag, constraint)
                .await
        }

        /// Commit a capability grant to the source chain of a cell, returning its action hash.
        async fn commit_cap_grant(
            self: &Arc<Self>,
            cell_id: CellId,
            cap_grant: CapGrant,
        ) -> ConductorApiResult<ActionHash> {
            // Must init before committing a grant
            let cell = self.cell_by_id(&cell_id).await?;
            cell.check_or_run_zome_init().await?;

            let workspace = SourceChainWorkspace::new(
                self.get_or_create_dht_store(cell_id.dna_hash())?,
                self.keystore.clone(),
                cell_id.agent_pubkey().clone(),
            )
            .await?;

            let cap_grant_entry = Entry::CapGrant(cap_grant);
            let entry_hash = EntryHash::with_data_sync(&cap_grant_entry);
            let action_data = ActionData::Create(CreateData {
                entry_type: EntryType::CapGrant,
                entry_hash,
            });

            let action_hash = workspace
                .source_chain()
                .put(
                    action_data,
                    Some(cap_grant_entry),
                    ChainTopOrdering::default(),
                )
                .await?;

            self.self_validate_commit(&cell_id, workspace.clone())
                .await?;

            workspace
                .source_chain()
                .flush(
                    cell.holochain_p2p_dna()
                        .target_arcs()
                        .await
                        .map_err(ConductorApiError::other)?,
                )
                .await?;

            self.cell_by_id(&cell_id)
                .await?
                .notify_authored_ops_moved_to_limbo();

            Ok(action_hash)
        }

        /// Run inline validation on the scratch content of the given workspace, the same way
        /// zome call commits are self-validated.
        ///
        /// Honors the `disable_self_validation` tuning param, like the call zome workflow does.
        async fn self_validate_commit(
            self: &Arc<Self>,
            cell_id: &CellId,
            workspace: SourceChainWorkspace,
        ) -> ConductorApiResult<()> {
            let disable_self_validation = self
                .config
                .tuning_params
                .as_ref()
                .is_some_and(|p| p.disable_self_validation);
            if disable_self_validation {
                tracing::warn!("Self validation is disabled, skipping validation of local commits");
                return Ok(());
            }

            let ribosome = self.get_ribosome(cell_id)?;
            let network: holochain_p2p::DynHolochainP2pDna =
                Arc::new(self.cell_by_id(cell_id).await?.holochain_p2p_dna().clone());
            crate::core::workflow::inline_validation(
                workspace,
                network,
                Arc::clone(self),
                ribosome,
            )
            .await?;
            Ok(())
        }

        /// Revoke a zome call capability for a cell identified by the [`ActionHash`] of the grant.
        pub async fn revoke_zome_call_capability(
            self: &Arc<Self>,
            cell_id: CellId,
            action_hash: ActionHash,
        ) -> ConductorApiResult<ActionHash> {
            // Must init before committing a grant
            let cell = self.cell_by_id(&cell_id).await?;
            cell.check_or_run_zome_init().await?;

            let workspace = SourceChainWorkspace::new(
                self.get_or_create_dht_store(cell_id.dna_hash())?,
                self.keystore.clone(),
                cell_id.agent_pubkey().clone(),
            )
            .await?;

            // Find the grant's Create/Update action on this chain by action
            // hash, then read the grant itself through the private-only query.
            let grant_query = ChainQueryFilter::new()
                .include_entries(false)
                .entry_type(EntryType::CapGrant);

            let grant_entry_hash = workspace
                .source_chain()
                .query(grant_query)
                .await?
                .into_iter()
                .find(|record| record.action_address() == &action_hash)
                .and_then(|record| record.action().entry_hash().cloned())
                .ok_or_else(|| ConductorApiError::other("No cap grant found for action hash"))?;

            let entry_hash = match workspace
                .source_chain()
                .get_cap_grant(&grant_entry_hash)
                .await?
            {
                Some(_) => grant_entry_hash,
                None => {
                    return Err(ConductorApiError::other(
                        "No cap grant found for action hash",
                    ))
                }
            };

            let action_data = ActionData::Delete(DeleteData {
                deletes_address: action_hash,
                deletes_entry_address: entry_hash,
            });
            let action_hash = workspace
                .source_chain()
                .put(action_data, None, ChainTopOrdering::default())
                .await?;

            self.self_validate_commit(&cell_id, workspace.clone())
                .await?;

            workspace
                .source_chain()
                .flush(
                    cell.holochain_p2p_dna()
                        .target_arcs()
                        .await
                        .map_err(ConductorApiError::other)?,
                )
                .await?;

            self.cell_by_id(&cell_id)
                .await?
                .notify_authored_ops_moved_to_limbo();

            Ok(action_hash)
        }

        /// Get capability grant info for a set of App cells including revoked capabality grants
        pub async fn capability_grant_info(
            &self,
            cell_set: &HashSet<CellId>,
            include_revoked: bool,
        ) -> ConductorApiResult<AppCapGrantInfo> {
            let mut grant_info: Vec<(CellId, Vec<CapGrantInfo>)> = Vec::new();
            let grant_query = ChainQueryFilter::new()
                .include_entries(false)
                .entry_type(EntryType::CapGrant);
            let delete_query: ChainQueryFilter = ChainQueryFilter::new()
                .include_entries(true)
                .action_type(ActionType::Delete);

            for cell_id in cell_set.iter() {
                // create a source chain read to query for the cap grant
                let chain = SourceChain::new(
                    self.get_or_create_dht_store(cell_id.dna_hash())?,
                    self.keystore().clone(),
                    cell_id.agent_pubkey().clone(),
                )
                .await?
                .as_read();

                // query for the cap grant and delete actions (capability revokes)
                let grant_list = chain.query(grant_query.clone()).await?;
                // No cap grants for this cell
                if grant_list.is_empty() {
                    continue;
                }
                let delete_action_hash_map: HashMap<ActionHash, Timestamp> = chain
                    .query(delete_query.clone())
                    .await?
                    .iter()
                    .filter_map(|record| {
                        if let ActionData::Delete(DeleteData {
                            deletes_address, ..
                        }) = &record.action().data
                        {
                            Some((deletes_address.clone(), record.action().timestamp()))
                        } else {
                            None
                        }
                    })
                    .collect::<HashMap<ActionHash, Timestamp>>();

                tracing::info!("cap grant revocation list: {:?}", delete_action_hash_map);

                // create a list of CapGrantInfo structs for each cell
                let mut cap_grants: Vec<CapGrantInfo> = vec![];
                for grant_record in grant_list {
                    let cap_action_hash = grant_record.action_address().clone();
                    let mut revoke_time: Option<Timestamp> = None;

                    if delete_action_hash_map.contains_key(&cap_action_hash) {
                        // skip grant info if include_revoked is false
                        if !include_revoked {
                            continue;
                        }

                        // set revoke time because a corresponding delete action exists
                        revoke_time = delete_action_hash_map
                            .get(&cap_action_hash)
                            .map(|time| time.to_owned())
                    }

                    // Read the grant through the private-only query; a grant
                    // action whose private entry is missing is skipped, as an
                    // absent entry was before.
                    let Some(grant_entry_hash) = grant_record.action().entry_hash() else {
                        continue;
                    };
                    let zome_cap_grant = match chain.get_cap_grant(grant_entry_hash).await? {
                        Some(grant) => DesensitizedCapGrant::from(grant),
                        None => continue,
                    };

                    let zome_grant_info = CapGrantInfo {
                        cap_grant: zome_cap_grant,
                        action_hash: cap_action_hash,
                        created_at: grant_record.action().timestamp(),
                        revoked_at: revoke_time,
                    };
                    cap_grants.push(zome_grant_info);
                }
                grant_info.push((cell_id.clone(), cap_grants));
            }
            Ok(AppCapGrantInfo(grant_info))
        }

        /// Create a paginated JSON dump of the cell's state.
        ///
        /// # Errors
        ///
        /// Returns an error if the cell cannot be read or pagination is invalid.
        pub async fn dump_cell_state(
            &self,
            cell_id: &CellId,
            source_chain_cursor: Option<&SourceChainCursor>,
            limit: Option<u32>,
        ) -> ConductorApiResult<String> {
            let dht_store = self.get_or_create_dht_store(cell_id.dna_hash())?;
            let agent_pub_key = cell_id.agent_pubkey().clone();
            let peer_dump = peer_store_dump(self, cell_id).await?;
            let source_chain_dump = source_chain::dump_state_paginated(
                &dht_store.as_read(),
                agent_pub_key,
                source_chain_cursor,
                limit,
            )
            .await?;

            let out = JsonDump {
                peer_dump,
                source_chain_dump,
                integration_dump: integration_dump(&dht_store.as_read()).await?,
            };
            // Add summary
            let summary = out.to_string();
            let out = (out, summary);
            Ok(serde_json::to_string(&out)?)
        }

        /// Create a JSON dump of the conductor's state
        pub async fn dump_conductor_state(&self) -> ConductorApiResult<String> {
            #[derive(Serialize, Debug)]
            pub struct ConductorSerialized {
                running_cells: Vec<(DnaHashB64, AgentPubKeyB64)>,
                shutting_down: bool,
                admin_websocket_ports: Vec<u16>,
                app_interfaces: Vec<AppInterfaceId>,
            }

            #[derive(Serialize, Debug)]
            struct ConductorDump {
                conductor: ConductorSerialized,
                state: ConductorState,
            }

            let conductor_state = self.get_state().await?;

            let conductor = ConductorSerialized {
                running_cells: self.running_cells.share_ref(|c| {
                    c.clone()
                        .into_keys()
                        .map(|id| {
                            let (dna, agent) = id.into_dna_and_agent();
                            (dna.into(), agent.into())
                        })
                        .collect()
                }),
                shutting_down: self.shutting_down.load(Ordering::SeqCst),
                admin_websocket_ports: self.admin_websocket_ports.share_ref(|p| p.clone()),
                app_interfaces: conductor_state.app_interfaces.keys().cloned().collect(),
            };

            let dump = ConductorDump {
                conductor,
                state: conductor_state,
            };

            let out = serde_json::to_string(&dump)?;

            Ok(out)
        }

        /// Create one paginated comprehensive dump of a cell's state.
        ///
        /// # Errors
        ///
        /// Returns an error if the cell cannot be read or the limit is zero.
        pub async fn dump_full_cell_state(
            &self,
            cell_id: &CellId,
            dht_ops_cursor: Option<DhtOpsCursor>,
            limit: Option<u32>,
        ) -> ConductorApiResult<FullStateDump> {
            let dht_store = self.get_or_create_dht_store(cell_id.dna_hash())?;
            let source_chain_dump =
                source_chain::dump_state(&dht_store.as_read(), cell_id.agent_pubkey().clone())
                    .await?;
            let peer_dump = peer_store_dump(self, cell_id).await?;

            let out = FullStateDump {
                peer_dump,
                source_chain_dump,
                integration_dump: full_integration_dump_paginated(
                    &dht_store.as_read(),
                    dht_ops_cursor,
                    limit,
                )
                .await?,
            };
            Ok(out)
        }

        /// Dump one page of DHT-op lifecycle timings for a DNA.
        ///
        /// Ops are ordered by `(when_received, op_hash)` across both
        /// validation limbos and the integrated set, so a page can mix
        /// in-flight and integrated ops.
        ///
        /// # Errors
        ///
        /// Returns an error if the DNA's DHT store cannot be read or the
        /// limit is zero.
        pub async fn dump_op_timings(
            &self,
            dna_hash: &DnaHash,
            cursor: Option<OpTimingsCursor>,
            limit: Option<u32>,
        ) -> ConductorApiResult<OpTimingsDump> {
            let dht_store = self.get_or_create_dht_store(dna_hash)?;
            Ok(dht_store
                .as_read()
                .op_timings_page_for_dump(cursor.as_ref(), limit)
                .await?)
        }

        /// Dump one page of DHT-op lifecycle timings for a DNA of `installed_app_id`.
        ///
        /// This is the app-interface entry point: `dna_hash` must be the DNA of
        /// one of the calling app's cells, so an app cannot inspect the DHT of
        /// a DNA it does not run.
        ///
        /// # Errors
        ///
        /// Returns an error if the app is unknown, the app runs no cell of
        /// `dna_hash`, the DHT store cannot be read, or the limit is zero.
        pub async fn dump_op_timings_for_app(
            &self,
            installed_app_id: &InstalledAppId,
            dna_hash: &DnaHash,
            cursor: Option<OpTimingsCursor>,
            limit: Option<u32>,
        ) -> ConductorApiResult<OpTimingsDump> {
            let belongs_to_app = {
                let state = self.get_state().await?;
                let installed_app = state.get_app(installed_app_id)?;
                // `all_cells()` borrows from `state`, and as the block's tail
                // expression its temporary would outlive `state` (E0597). The
                // binding forces the iterator to drop before the block ends,
                // so do not collapse it into the tail expression.
                let belongs = installed_app
                    .all_cells()
                    .any(|id| id.dna_hash() == dna_hash);
                belongs
            };
            if !belongs_to_app {
                return Err(ConductorApiError::Other("DNA hash not found in app".into()));
            }

            self.dump_op_timings(dna_hash, cursor, limit).await
        }

        /// Dump of network metrics from Kitsune2.
        pub async fn dump_network_metrics(
            &self,
            request: Kitsune2NetworkMetricsRequest,
        ) -> ConductorApiResult<HashMap<DnaHash, Kitsune2NetworkMetrics>> {
            Ok(self.holochain_p2p.dump_network_metrics(request).await?)
        }

        /// Dump of network metrics from Kitsune2.
        ///
        /// This version of the function filters the metrics to only include connections
        /// relevant to the specified app.
        pub async fn dump_network_metrics_for_app(
            &self,
            installed_app_id: &InstalledAppId,
            request: Kitsune2NetworkMetricsRequest,
        ) -> ConductorApiResult<HashMap<DnaHash, Kitsune2NetworkMetrics>> {
            let all_dna_hashes = {
                let state = self.get_state().await?;
                let installed_app = state.get_app(installed_app_id)?;

                installed_app
                    .role_assignments
                    .values()
                    .flat_map(|r| match r {
                        AppRoleAssignment::Primary(p) if p.is_provisioned => {
                            let mut hashes = vec![p.base_dna_hash.clone()];
                            hashes.extend(p.clones.values().cloned().collect::<Vec<_>>());
                            hashes
                        }
                        AppRoleAssignment::Primary(p) => {
                            p.clones.values().cloned().collect::<Vec<_>>()
                        }
                        AppRoleAssignment::Dependency(d) => vec![d.cell_id.dna_hash().clone()],
                    })
                    .collect::<Vec<_>>()
            };

            Ok(if let Some(ref dna_hash) = request.dna_hash {
                if !all_dna_hashes.contains(dna_hash) {
                    return Err(ConductorApiError::Other("DNA hash not found in app".into()));
                }

                self.holochain_p2p.dump_network_metrics(request).await?
            } else {
                let mut out = HashMap::new();
                for dna_hash in all_dna_hashes {
                    match self
                        .holochain_p2p
                        .dump_network_metrics(Kitsune2NetworkMetricsRequest {
                            dna_hash: Some(dna_hash.clone()),
                            ..request.clone()
                        })
                        .await
                    {
                        Ok(metrics) => {
                            out.extend(metrics);
                        }
                        Err(e) => {
                            tracing::error!(
                                "Failed to get network metrics for dna_hash: {:?}, error: {:?}",
                                dna_hash,
                                e
                            );
                        }
                    }
                }

                out
            })
        }

        /// Dump of backend network stats from the Kitsune2 network transport.
        pub async fn dump_network_stats(&self) -> ConductorApiResult<HolochainTransportStats> {
            let transport_stats = self.holochain_p2p.dump_network_stats().await?;
            Ok(HolochainTransportStats {
                transport_stats: transport_stats.transport_stats.into(),
                blocked_message_counts: transport_stats
                    .blocked_message_counts
                    .into_iter()
                    .map(|(k, v)| {
                        (
                            k.as_str().to_string(),
                            v.into_iter()
                                .map(|(space, count)| {
                                    (DnaHash::from_k2_space(&space), count.into())
                                })
                                .collect(),
                        )
                    })
                    .collect(),
            })
        }

        /// Dump of backend network stats from the Kitsune2 network transport.
        ///
        /// This version of the function filters the stats to only include connections
        /// relevant to the specified app.
        pub async fn dump_network_stats_for_app(
            &self,
            installed_app_id: &InstalledAppId,
        ) -> ConductorApiResult<HolochainTransportStats> {
            let all_dna_hashes = {
                let state = self.get_state().await?;
                let installed_app = state.get_app(installed_app_id)?;

                installed_app
                    .role_assignments
                    .values()
                    .flat_map(|r| match r {
                        AppRoleAssignment::Primary(p) if p.is_provisioned => {
                            let mut hashes = vec![p.base_dna_hash.clone()];
                            hashes.extend(p.clones.values().cloned().collect::<Vec<_>>());
                            hashes
                        }
                        AppRoleAssignment::Primary(p) => {
                            p.clones.values().cloned().collect::<Vec<_>>()
                        }
                        AppRoleAssignment::Dependency(d) => vec![d.cell_id.dna_hash().clone()],
                    })
                    .collect::<Vec<_>>()
            };

            let mut keep_peer_ids = HashSet::new();
            for dna_hash in &all_dna_hashes {
                let peer_store = self.holochain_p2p.peer_store(dna_hash.clone()).await?;
                keep_peer_ids.extend(peer_store.get_all().await?.into_iter().filter_map(|p| {
                    p.url
                        .as_ref()
                        .and_then(|u| u.peer_id())
                        .map(|id| id.to_string())
                }));
            }

            let stats = self.holochain_p2p.dump_network_stats().await?;
            Ok(HolochainTransportStats {
                transport_stats: TransportStats {
                    // Common information, fine to return
                    backend: stats.transport_stats.backend,
                    // These are our peer URLs, always give this back
                    peer_urls: stats
                        .transport_stats
                        .peer_urls
                        .into_iter()
                        .map(|u| u.as_str().to_string())
                        .collect(),
                    // This contains connections for the whole conductor, filter it down
                    // to only the connections that are relevant to the current app
                    connections: stats
                        .transport_stats
                        .connections
                        .into_iter()
                        .filter(|s| keep_peer_ids.contains(&s.pub_key))
                        .map(Into::into)
                        .collect(),
                },
                blocked_message_counts: stats
                    .blocked_message_counts
                    .into_iter()
                    .filter_map(|(url, space_counts)| {
                        if url.peer_id().is_some_and(|id| keep_peer_ids.contains(id)) {
                            let filtered: HashMap<DnaHash, MessageBlockCount> = space_counts
                                .into_iter()
                                .filter_map(|(space, count)| {
                                    let hash = DnaHash::from_k2_space(&space);

                                    if all_dna_hashes.contains(&hash) {
                                        Some((hash, count.into()))
                                    } else {
                                        None
                                    }
                                })
                                .collect();

                            if !filtered.is_empty() {
                                Some((url.as_str().to_string(), filtered))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    })
                    .collect(),
            })
        }

        /// Add signed agent info to the conductor.
        ///
        /// If `allowed_dna_hashes` is `Some`, every agent info must belong to one of
        /// those DNAs; otherwise the whole request is rejected and no peer store is
        /// modified. `None` allows agent info for any DNA and is used by the admin
        /// interface.
        pub async fn add_agent_infos(
            &self,
            agent_infos: Vec<String>,
            allowed_dna_hashes: Option<Vec<DnaHash>>,
        ) -> ConductorApiResult<()> {
            let mut parsed_by_space: HashMap<SpaceId, Vec<Arc<AgentInfoSigned>>> = HashMap::new();
            let allowed_dna_hashes = allowed_dna_hashes.as_ref();
            // Parse agent infos and add them to a map indexed by space id.
            for info in agent_infos {
                let parsed_info = kitsune2_api::AgentInfoSigned::decode(
                    &kitsune2_core::Ed25519Verifier,
                    info.as_bytes(),
                )?;
                let dna_hash = DnaHash::from_k2_space(&parsed_info.space);
                if let Some(allowed_dna_hashes) = allowed_dna_hashes {
                    if !allowed_dna_hashes.contains(&dna_hash) {
                        return Err(ConductorApiError::other(format!(
                            "Agent info space {dna_hash} is not part of app"
                        )));
                    }
                }
                let space_id = parsed_info.space.clone();
                parsed_by_space
                    .entry(space_id)
                    .or_default()
                    .push(parsed_info);
            }

            // Add agent infos of a space to the space's peer store.
            for (space_id, agent_infos) in parsed_by_space {
                self.holochain_p2p
                    .peer_store(DnaHash::from_k2_space(&space_id))
                    .await
                    .map_err(|err| ConductorApiError::CellError(err.into()))?
                    .insert(agent_infos)
                    .await?;
            }
            Ok(())
        }

        /// Update coordinator zomes on an existing dna.
        pub async fn update_coordinators(
            &self,
            cell_id: CellId,
            coordinator_zomes: CoordinatorZomes,
            wasms: Vec<DnaWasmHashed>,
        ) -> ConductorResult<()> {
            let _resource_guard = self.dna_resource_lock.read().await;

            // Check if any WASMs are missing, that needs to block proceeding
            let required_wasms: HashSet<ZomeHash> = coordinator_zomes
                .iter()
                .map(|(_, c)| c.zome_hash())
                .collect();
            let provided_wasms: HashSet<ZomeHash> =
                wasms.iter().map(|w| w.hash.clone().into()).collect();
            let missing_wasms = required_wasms
                .difference(&provided_wasms)
                .collect::<Vec<_>>();
            if !missing_wasms.is_empty() {
                tracing::info!("A coordinator update for {:?} cannot proceed due to missing WASM code for {:?}", cell_id, missing_wasms);
                return Err(ConductorError::WasmMissing);
            }

            // Note this isn't really concurrent safe. It would be a race condition to update the
            // same dna concurrently.
            let mut ribosome =
                self.ribosome_store()
                    .share_ref(|d| match d.get_ribosome(&cell_id) {
                        Some(dna) => Ok(dna),
                        None => Err(ConductorError::CellMissing(cell_id.clone())),
                    })?;
            ribosome.update_dna_def(|dna_def| {
                dna_def.content.replace_coordinators(coordinator_zomes)
            })?;

            // TODO some WASMs may have been orphaned here. Delegate to store to clean up
            //      unreferenced WASMs? Also see below.
            for wasm in wasms {
                if !self
                    .spaces
                    .wasm_store
                    .as_read()
                    .contains(&wasm.hash)
                    .await?
                {
                    self.spaces.wasm_store.put(wasm).await?;
                }
            }

            // Write the new dna def into the database.
            self.put_defs_in_databases(
                cell_id.clone(),
                ribosome.dna_def().clone(),
                // No new entry defs to store because the integrity zomes haven't changed.
                Vec::with_capacity(0),
            )
            .await?;

            // Update RibosomeStore.
            self.ribosome_store()
                .share_mut(|d| d.add_ribosome(cell_id, ribosome));

            // TODO: Remove old wasm code? (Maybe this needs to be done on restart as it could be in use).

            Ok(())
        }

        /// Send a signal directly to the specified agents, bypassing WASM execution
        ///
        /// `cap_secret` is offered to every recipient; each one checks it against their own
        /// `Capability::DirectSignal` grants and drops the signal if none match.
        pub async fn send_direct_signal(
            &self,
            installed_app_id: InstalledAppId,
            dna_hash: DnaHash,
            agents: Vec<AgentPubKey>,
            signal: Vec<u8>,
            cap_secret: Option<CapSecret>,
        ) -> ConductorResult<()> {
            if agents.is_empty() {
                return Err(ConductorError::Other("No agents to signal".into()));
            }

            if signal.len() > DIRECT_SIGNAL_MAX_SIZE {
                return Err(ConductorError::Other(
                    format!(
                        "Signal payload larger than {} bytes",
                        DIRECT_SIGNAL_MAX_SIZE
                    )
                    .into(),
                ));
            }

            let app_info = self.get_app_info(&installed_app_id).await?.ok_or_else(|| {
                ConductorError::other(format!("App not installed: {installed_app_id}"))
            })?;

            let dna_belongs_to_app = app_info
                .cell_info
                .values()
                .flatten()
                .find(|c| match c {
                    CellInfo::Provisioned(cell) => cell.cell_id.dna_hash() == &dna_hash,
                    CellInfo::Cloned(cell) => cell.cell_id.dna_hash() == &dna_hash,
                    CellInfo::Stem(cell) => cell.original_dna_hash == dna_hash,
                })
                .is_some();
            if !dna_belongs_to_app {
                return Err(ConductorError::Other(format!("Attempted to send to DNA hash {dna_hash:?} but it was not found in app {installed_app_id}").into()));
            }

            let signal_bytes =
                holochain_serialized_bytes::encode(&DirectSignal { signal, cap_secret })?;

            // Sign the hash, not the bytes: lair signing frames are capped at 8 KiB while
            // payloads go up to `DIRECT_SIGNAL_MAX_SIZE`. Signing the encoded struct is what
            // binds the secret to the payload. The receiver verifies through
            // `is_valid_signature`, which hashes the received bytes the same way.
            let hash = holo_hash::sha2_512(&signal_bytes);
            let sig = app_info
                .agent_pub_key
                .sign_raw(self.keystore(), hash.into())
                .await?;

            self.holochain_p2p()
                .send_remote_signal_direct(
                    dna_hash,
                    agents,
                    signal_bytes,
                    app_info.agent_pub_key,
                    sig,
                )
                .await?;

            Ok(())
        }
    }
}

/// Pure accessor methods
mod accessor_impls {
    use super::*;
    use crate::core::ribosome::Ribosome;
    use tokio::sync::broadcast;

    impl Conductor {
        pub(crate) fn ribosome_store(&self) -> &RwShare<RibosomeStore> {
            &self.ribosome_store
        }

        pub(crate) fn get_queue_consumer_workflows(&self) -> QueueConsumerMap {
            self.spaces.queue_consumer_map.clone()
        }

        /// Get a signal broadcast sender for a cell.
        pub async fn get_signal_tx(
            &self,
            cell_id: &CellId,
        ) -> ConductorResult<broadcast::Sender<Signal>> {
            let app = self
                .find_app_containing_cell(cell_id)
                .await?
                .ok_or_else(|| ConductorError::CellMissing(cell_id.clone()))?;

            Ok(self.app_broadcast.create_send_handle(app.id().clone()))
        }

        /// Get the Ribosome for a given CellId from the RibosomeStore
        pub(crate) fn get_ribosome(&self, cell_id: &CellId) -> ConductorResult<Ribosome> {
            self.ribosome_store
                .share_ref(|d| match d.get_ribosome(cell_id) {
                    Some(r) => Ok(r),
                    None => Err(ConductorError::CellMissing(cell_id.to_owned())),
                })
        }

        /// Get any Ribosome associated to a CellId matching the given DnaHash from the RibosomeStore.
        pub(crate) fn get_any_ribosome_for_dna_hash(
            &self,
            dna_hash: &DnaHash,
        ) -> ConductorResult<Ribosome> {
            self.ribosome_store
                .share_ref(|d| match d.get_any_ribosome_for_dna_hash(dna_hash) {
                    Some(r) => Ok(r),
                    None => Err(DnaError::DnaMissing(dna_hash.to_owned()).into()),
                })
        }

        /// Get a dna space or create it if one doesn't exist.
        pub(crate) fn get_or_create_space(&self, dna_hash: &DnaHash) -> ConductorResult<Space> {
            self.spaces.get_or_create_space(dna_hash)
        }

        pub(crate) fn get_or_create_dht_store(
            &self,
            dna_hash: &DnaHash,
        ) -> ConductorResult<DhtStore> {
            self.spaces.dht_store(dna_hash)
        }

        /// Get the post commit sender.
        pub async fn post_commit_permit(
            &self,
        ) -> Result<tokio::sync::mpsc::OwnedPermit<PostCommitArgs>, SendError<()>> {
            self.post_commit.clone().reserve_owned().await
        }

        /// Get the conductor config
        pub fn get_config(&self) -> &ConductorConfig {
            &self.config
        }

        /// Get a TaskManagerClient
        pub fn task_manager(&self) -> TaskManagerClient {
            self.task_manager.clone()
        }

        /// Find the app which contains the given cell by its [CellId].
        #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
        pub async fn find_app_containing_cell(
            &self,
            cell_id: &CellId,
        ) -> ConductorResult<Option<InstalledApp>> {
            Ok(self
                .get_state()
                .await?
                .find_app_containing_cell(cell_id)
                .cloned())
        }

        /// The key under which a cell's init properties are stored.
        ///
        /// This is the role name of a provisioned cell, or the clone id of a clone cell,
        /// enabled or disabled. Role names cannot contain the clone id delimiter, so the
        /// two never collide.
        fn init_properties_key_for_cell(app: &InstalledApp, cell_id: &CellId) -> Option<String> {
            if let Some((role_name, _)) = app
                .provisioned_cells()
                .find(|(_, provisioned_cell_id)| provisioned_cell_id == cell_id)
            {
                return Some(role_name.clone());
            }
            app.clone_cells()
                .chain(app.disabled_clone_cells())
                .find(|(_, clone_cell_id)| clone_cell_id == cell_id)
                .map(|(clone_id, _)| clone_id.to_string())
        }

        /// Read the init properties supplied for the role that the given cell is
        /// provisioned for, or for the clone id of a clone cell, enabled or disabled.
        ///
        /// Returns `None` if no app contains the cell, the cell is neither a
        /// provisioned cell nor a clone cell, or no init properties were
        /// supplied for it.
        pub async fn get_init_properties_for_cell(
            &self,
            cell_id: &CellId,
        ) -> ConductorResult<Option<InitProperties>> {
            let state = self.get_state().await?;
            let Some(app) = state.find_app_containing_cell(cell_id) else {
                return Ok(None);
            };
            let Some(key) = Self::init_properties_key_for_cell(app, cell_id) else {
                return Ok(None);
            };
            let app_id = app.id().clone();
            Ok(self
                .spaces
                .conductor_store
                .as_read()
                .get_init_properties(&app_id, &key)
                .await?)
        }

        /// Remove the init properties for the role that the given cell is provisioned for,
        /// or for the clone id of a clone cell, enabled or disabled.
        /// Called after a successful `init` so the seed material does not remain past its use.
        pub async fn delete_init_properties_for_cell(
            &self,
            cell_id: &CellId,
        ) -> ConductorResult<()> {
            let state = self.get_state().await?;
            let Some(app) = state.find_app_containing_cell(cell_id) else {
                return Ok(());
            };
            let Some(key) = Self::init_properties_key_for_cell(app, cell_id) else {
                return Ok(());
            };
            let app_id = app.id().clone();
            self.spaces
                .conductor_store
                .delete_init_properties(&app_id, &key)
                .await?;
            Ok(())
        }
    }
}

/// Methods related to app authentication tokens
mod authenticate_token_impls {
    use super::*;
    use holochain_conductor_api::{
        AppAuthenticationToken, AppAuthenticationTokenIssued, IssueAppAuthenticationTokenPayload,
    };

    impl Conductor {
        /// Issue a new app interface authentication token for the given `installed_app_id`.
        pub fn issue_app_authentication_token(
            &self,
            payload: IssueAppAuthenticationTokenPayload,
        ) -> ConductorResult<AppAuthenticationTokenIssued> {
            let (token, expires_at) = self.app_auth_token_store.share_mut(|app_connection_auth| {
                app_connection_auth.issue_token(
                    payload.installed_app_id,
                    payload.expiry_seconds,
                    payload.single_use,
                )
            });

            Ok(AppAuthenticationTokenIssued {
                token,
                expires_at: expires_at
                    .and_then(|i| i.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| Timestamp::saturating_from_dur(&d)),
            })
        }

        /// Revoke an app interface authentication token.
        pub fn revoke_app_authentication_token(
            &self,
            token: AppAuthenticationToken,
        ) -> ConductorResult<()> {
            self.app_auth_token_store
                .share_mut(|app_connection_auth| app_connection_auth.revoke_token(token));

            Ok(())
        }

        /// Authenticate the app interface authentication `token`, optionally requiring the token to
        /// have been issued for a specific `app_id`.
        ///
        /// Returns the [InstalledAppId] that the token was issued for.
        pub fn authenticate_app_token(
            &self,
            token: Vec<u8>,
            app_id: Option<InstalledAppId>,
        ) -> ConductorResult<InstalledAppId> {
            self.app_auth_token_store.share_mut(|app_connection_auth| {
                app_connection_auth.authenticate_token(token, app_id)
            })
        }
    }
}

/// Methods for bridging from host calls to workflows for countersigning
#[cfg(feature = "unstable-countersigning")]
mod countersigning_impls {
    use super::*;
    use crate::core::workflow::{self, countersigning_workflow::CountersigningWorkspace};

    impl Conductor {
        /// Accept a countersigning session
        pub(crate) async fn accept_countersigning_session(
            &self,
            cell_id: CellId,
            request: PreflightRequest,
        ) -> ConductorResult<PreflightRequestAcceptance> {
            let countersigning_trigger = self.cell_by_id(&cell_id).await?.countersigning_trigger();

            Ok(
                workflow::countersigning_workflow::accept_countersigning_request(
                    self.spaces.get_or_create_space(cell_id.dna_hash())?,
                    self.keystore.clone(),
                    cell_id.agent_pubkey().clone(),
                    request,
                    countersigning_trigger,
                )
                .await?,
            )
        }

        /// Get in-memory state of an ongoing countersigning session.
        pub async fn get_countersigning_session_state(
            &self,
            cell_id: &CellId,
        ) -> ConductorResult<Option<CountersigningSessionState>> {
            let space = self.get_or_create_space(cell_id.dna_hash())?;
            let maybe_countersigning_workspace =
                space.countersigning_workspaces.lock().get(cell_id).cloned();
            match maybe_countersigning_workspace {
                None => Err(ConductorError::CountersigningError(
                    CountersigningError::WorkspaceDoesNotExist(cell_id.clone()),
                )),
                Some(workspace) => Ok(workspace.get_countersigning_session_state()),
            }
        }

        /// Abandon an ongoing countersigning session when it can not be automatically resolved.
        pub async fn abandon_countersigning_session(
            &self,
            cell_id: &CellId,
        ) -> ConductorResult<()> {
            let space = self.get_or_create_space(cell_id.dna_hash())?;
            let countersigning_workspace = self
                .get_workspace_of_unresolved_session(&space, cell_id)
                .await?;
            let cell = self.cell_by_id(cell_id).await?;
            countersigning_workspace.mark_countersigning_session_for_force_abandon(cell_id)?;
            cell.countersigning_trigger()
                .trigger(&"force_abandon_session");
            Ok(())
        }

        /// Publish an ongoing countersigning session when it has not be automatically resolved.
        pub async fn publish_countersigning_session(
            &self,
            cell_id: &CellId,
        ) -> ConductorResult<()> {
            let space = self.get_or_create_space(cell_id.dna_hash())?;
            let countersigning_workspace = self
                .get_workspace_of_unresolved_session(&space, cell_id)
                .await?;
            let cell = self.cell_by_id(cell_id).await?;
            countersigning_workspace.mark_countersigning_session_for_force_publish(cell_id)?;
            cell.countersigning_trigger()
                .trigger(&"force_publish_session");
            Ok(())
        }

        async fn get_workspace_of_unresolved_session(
            &self,
            space: &Space,
            cell_id: &CellId,
        ) -> ConductorResult<Arc<CountersigningWorkspace>> {
            let maybe_countersigning_workspace =
                space.countersigning_workspaces.lock().get(cell_id).cloned();
            match maybe_countersigning_workspace {
                None => Err(ConductorError::CountersigningError(
                    CountersigningError::WorkspaceDoesNotExist(cell_id.clone()),
                )),
                Some(countersigning_workspace) => {
                    match countersigning_workspace.get_countersigning_session_state() {
                        None => Err(ConductorError::CountersigningError(
                            CountersigningError::SessionNotFound(cell_id.clone()),
                        )),
                        Some(CountersigningSessionState::Unknown { resolution, .. }) => {
                            if resolution.attempts >= 1 {
                                Ok(countersigning_workspace)
                            } else {
                                Err(ConductorError::CountersigningError(
                                    CountersigningError::SessionNotUnresolved(cell_id.clone()),
                                ))
                            }
                        }
                        _ => Err(ConductorError::CountersigningError(
                            CountersigningError::SessionNotUnresolved(cell_id.clone()),
                        )),
                    }
                }
            }
        }
    }
}

/// Run two cleanups in order, running the second even when the first fails.
///
/// Returns the first error, or the second cleanup's error if only that one failed.
async fn run_both_cleanups<F, S>(first: F, second: S) -> ConductorResult<()>
where
    F: std::future::Future<Output = ConductorResult<()>>,
    S: std::future::Future<Output = ConductorResult<()>>,
{
    let first = first.await;
    let second = second.await;
    first.and(second)
}

/// Remove a SQLite database file together with its `-shm` and `-wal` files.
///
/// Returns the error of the main file if it cannot be removed; failures on
/// the support files are only logged, since they may legitimately not exist.
async fn remove_database_files(path: &Path) -> Result<(), ffs::IoError> {
    ffs::remove_file(path).await?;
    tracing::info!("Deleted DB file {path}", path = path.display());
    let stem = path.to_string_lossy();
    for ext in ["shm", "wal"] {
        let support_path = PathBuf::from(format!("{stem}-{ext}"));
        if let Err(err) = ffs::remove_file(&support_path).await {
            let err = err.remove_backtrace();
            tracing::warn!(?err, "Failed to remove DB support file");
        } else {
            tracing::info!("Deleted file {path}", path = support_path.display());
        }
    }
    Ok(())
}

/// Private methods, only used within the Conductor, never called from outside.
impl Conductor {
    fn add_admin_port(&self, port: u16) {
        self.admin_websocket_ports.share_mut(|p| p.push(port));
    }

    /// Delete cell databases.
    ///
    /// For every DNA no longer used by any installed app, delete its DHT and
    /// peer-meta databases, its DNA definition, and the entry definitions and
    /// WASM code no other stored DNA definition references.
    #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
    async fn delete_cell_databases(&self, cell_ids: Vec<CellId>) -> ConductorResult<()> {
        let _resource_guard = self.dna_resource_lock.write().await;

        // The removed cells are already absent from state. Count every
        // remaining app, including a concurrent reinstall with the same ID.
        let remaining_dnas = self
            .get_state()
            .await?
            .installed_apps()
            .values()
            .flat_map(|app| app.all_cells().map(|cell_id| cell_id.dna_hash().clone()))
            .collect::<Vec<_>>();
        // One hash per DNA to purge; every agent-specific definition is read
        // to learn which zomes belong to the DNA.
        let mut dnas_to_purge = HashSet::new();
        for cell_id in &cell_ids {
            if !remaining_dnas.contains(cell_id.dna_hash()) {
                dnas_to_purge.insert(cell_id.dna_hash().clone());
            }
        }

        if !dnas_to_purge.is_empty() {
            let dnas = dnas_to_purge.iter().collect::<Vec<_>>();
            tracing::info!(?dnas, "Purging DNAs");
        }

        // Purge each DNA independently: the cells are already gone from
        // state, so a DNA skipped here could not be cleaned up later.
        let mut first_err = None;
        for dna_hash in &dnas_to_purge {
            if let Err(err) = self.purge_dna_resources(dna_hash).await {
                tracing::error!(?err, ?dna_hash, "Failed to purge DNA resources");
                first_err.get_or_insert(err);
            }
        }

        first_err.map_or(Ok(()), Err)
    }

    /// Delete the databases, definitions and ribosomes of a single DNA.
    ///
    /// The caller must hold the `dna_resource_lock` write guard.
    async fn purge_dna_resources(&self, dna_hash: &DnaHash) -> ConductorResult<()> {
        let dht_store = self.spaces.dht_store(dna_hash)?;
        let peer_meta_store = self.spaces.peer_meta_store(dna_hash)?;

        // Drop the cached space so a reinstall of this DNA opens fresh,
        // migrated databases, then close the pools still held by the store
        // handles. Platforms that cannot unlink open files, such as Windows,
        // need every connection closed before the files can be removed.
        self.spaces.remove_space(dna_hash);
        dht_store.close().await;
        peer_meta_store.close().await;

        let db_dir: &Path = self.spaces.db_dir.as_ref().as_ref();
        let dna_hash_arc = Arc::new(dna_hash.clone());

        let dht_store_path = db_dir.join(holochain_state::data::DatabaseIdentifier::database_id(
            &holochain_state::data::Dht::new(dna_hash_arc.clone()),
        ));
        if let Err(err) = remove_database_files(&dht_store_path).await {
            tracing::warn!(
                ?err,
                "Could not remove DhtStore DB file, probably because it is still in use. Purging all data instead."
            );
            // The closed pool cannot run queries; reopen the database to purge it.
            self.spaces
                .dht_store(dna_hash)?
                .purge_all()
                .await
                .map_err(ConductorError::other)?;
        }

        let peer_meta_store_path =
            db_dir.join(holochain_state::data::DatabaseIdentifier::database_id(
                &holochain_state::data::PeerMetaStore::new(dna_hash_arc),
            ));
        if let Err(err) = remove_database_files(&peer_meta_store_path).await {
            tracing::warn!(
                ?err,
                "Could not remove PeerMetaStore DB file, probably because it is still in use. Purging all data instead."
            );
            self.spaces.peer_meta_store(dna_hash)?.purge_all().await?;
        }

        self.delete_dna_definitions(dna_hash).await?;
        self.ribosome_store
            .share_mut(|store| store.remove_ribosomes_for_dna(dna_hash));

        Ok(())
    }

    /// Delete a DNA's definition and whatever it alone referenced.
    ///
    /// Removes the `DnaDef` rows of the DNA for every agent, then the entry
    /// definitions of its integrity zomes and the WASM code of all its zomes,
    /// skipping any zome hash another stored DNA definition still uses.
    #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
    async fn delete_dna_definitions(&self, dna_hash: &DnaHash) -> ConductorResult<()> {
        self.spaces
            .dna_def_store
            .delete_with_resources(dna_hash)
            .await?;

        Ok(())
    }

    /// Entirely remove an app from the database, returning the removed app.
    #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
    async fn remove_app_from_db(&self, app_id: &InstalledAppId) -> ConductorResult<InstalledApp> {
        let (_state, app) = self
            .update_state_prime({
                let app_id = app_id.clone();
                move |mut state| {
                    let app = state.remove_app(&app_id)?;
                    Ok((state, app))
                }
            })
            .await?;
        Ok(app)
    }

    /// Create the DNA of a new clone cell from the DNA of its base cell and register it in the
    /// ribosome store. The conductor state does not change.
    #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
    async fn register_clone_cell_dna(
        &self,
        app_id: &InstalledAppId,
        agent_key: AgentPubKey,
        role_name: &RoleName,
        dna_modifiers: DnaModifiersOpt,
        name: Option<String>,
    ) -> ConductorResult<(CellId, DnaHash, String, DnaModifiers)> {
        // retrieve base cell DNA hash from conductor
        let state = self.get_state().await?;
        let app_role = state.get_app(app_id)?.primary_role(role_name)?;
        if app_role.is_clone_limit_reached() {
            return Err(ConductorError::AppError(AppError::CloneLimitExceeded(
                app_role.clone_limit(),
                Box::new(app_role.clone()),
            )));
        }
        let original_dna_hash = app_role.dna_hash().clone();

        // clone cell from base cell DNA
        let clone_dna = self.ribosome_store.share_ref(|rs| {
            let base_cell_id = CellId::new(original_dna_hash.clone(), agent_key.clone());
            let mut dna_file = rs
                .get_dna_def(&base_cell_id)
                .ok_or(ConductorError::CellMissing(base_cell_id))?
                .update_modifiers(dna_modifiers);
            if let Some(name) = name {
                dna_file = dna_file.set_name(name);
            }
            Ok::<_, ConductorError>(dna_file)
        })?;
        let name = clone_dna.name.clone();
        let dna_modifiers = clone_dna.modifiers.clone();
        let clone_dna_hash = clone_dna.to_hash().to_owned();
        let clone_cell_id = CellId::new(clone_dna_hash, agent_key);

        // if cell id of new clone cell already exists, reject as duplicate
        if state
            .installed_apps()
            .iter()
            .flat_map(|(_, app)| app.all_cells())
            .any(|cell_id| cell_id == clone_cell_id)
        {
            return Err(ConductorError::AppError(AppError::DuplicateCellId(
                clone_cell_id,
            )));
        }

        #[cfg(feature = "test_utils")]
        self.inline_zome_store
            .handle_clone_created(&original_dna_hash, clone_cell_id.dna_hash());

        // register clone cell dna in ribosome store
        // Note: No WASMs provided in the DnaFile because they should already have been stored
        //       when the cell being cloned was installed.
        self.register_dna_file_inner(clone_cell_id.clone(), DnaFile::new(clone_dna, []).await)
            .await?;

        Ok((clone_cell_id, original_dna_hash, name, dna_modifiers))
    }

    /// Associate a new clone cell with an existing app.
    #[cfg_attr(feature = "instrument", tracing::instrument(skip_all))]
    #[allow(clippy::too_many_arguments)]
    async fn add_clone_cell_to_app(
        &self,
        app_id: InstalledAppId,
        role_name: RoleName,
        clone_cell_id: CellId,
        original_dna_hash: DnaHash,
        name: String,
        dna_modifiers: DnaModifiers,
        init_properties: Option<InitProperties>,
    ) -> ConductorResult<ClonedCell> {
        let app_id_move = app_id.clone();
        // add clone cell to app and instantiate resulting clone cell
        let (_, installed_clone_cell) = self
            .update_state_prime_and_init_properties(
                move |mut state| {
                    let state_copy = state.clone();
                    let app = state.get_app_mut(&app_id_move)?;

                    // if cell id of new clone cell already exists, reject as duplicate
                    if state_copy
                        .installed_apps()
                        .iter()
                        .flat_map(|(_, app)| app.all_cells())
                        .any(|cell_id| cell_id == clone_cell_id)
                    {
                        return Err(ConductorError::AppError(AppError::DuplicateCellId(
                            clone_cell_id,
                        )));
                    }

                    let clone_id = app.add_clone(&role_name, clone_cell_id.dna_hash())?;
                    let init_properties = init_properties
                        .map(|p| InitPropertiesMap::from([(clone_id.to_string(), p)]))
                        .unwrap_or_default();
                    let installed_clone_cell = ClonedCell {
                        cell_id: clone_cell_id,
                        clone_id,
                        original_dna_hash,
                        dna_modifiers,
                        name,
                        enabled: true,
                    };
                    Ok((state, installed_clone_cell, init_properties))
                },
                &app_id,
            )
            .await?;

        Ok(installed_clone_cell)
    }

    /// Print the current setup in a machine-readable way
    fn print_setup(&self) {
        use std::fmt::Write;
        let mut out = String::new();
        self.admin_websocket_ports
            .share_ref(|admin_websocket_ports| {
                for port in admin_websocket_ports {
                    writeln!(&mut out, "###ADMIN_PORT:{port}###")
                        .expect("Can't write setup to std out");
                }
            });
        println!("\n###HOLOCHAIN_SETUP###\n{out}###HOLOCHAIN_SETUP_END###");
    }
}

/// Methods only available with feature "test_utils"
#[cfg(any(test, feature = "test_utils"))]
#[allow(missing_docs)]
mod test_utils_impls {
    use super::*;
    use crate::core::ribosome::Ribosome;
    use tokio::sync::broadcast;

    impl Conductor {
        pub async fn get_state_from_handle(&self) -> ConductorResult<ConductorState> {
            self.get_state().await
        }

        pub fn subscribe_to_app_signals(
            &self,
            installed_app_id: InstalledAppId,
        ) -> broadcast::Receiver<Signal> {
            self.app_broadcast.subscribe(installed_app_id)
        }

        pub fn get_dht_store(&self, dna_hash: &DnaHash) -> ConductorApiResult<DhtStore> {
            Ok(self.get_or_create_dht_store(dna_hash)?)
        }

        pub fn get_spaces(&self) -> Spaces {
            self.spaces.clone()
        }

        pub async fn get_cell_triggers(
            &self,
            cell_id: &CellId,
        ) -> ConductorApiResult<QueueTriggers> {
            let cell = self.cell_by_id(cell_id).await?;
            Ok(cell.triggers().clone())
        }

        pub fn test_get_ribosome(&self, cell_id: &CellId) -> ConductorResult<Ribosome> {
            self.get_ribosome(cell_id)
        }

        pub async fn load_wasms_into_ribosome_for_installed_app(
            &self,
            installed_app_id: &InstalledAppId,
        ) -> ConductorResult<()> {
            let state = self.get_state().await?;
            let app = state.get_app(installed_app_id)?;
            self.load_wasms_into_ribosome_for_app(app).await
        }
    }
}

/// Perform Genesis on the source chains for each of the specified CellIds.
///
/// If genesis fails for any cell, this entire function fails, and all other
/// partial or complete successes are rolled back.
/// Note this function takes read locks so should not be called from within a read lock.
pub(crate) async fn genesis_cells(
    conductor: ConductorHandle,
    cell_ids_with_proofs: Vec<(CellId, Option<MembraneProof>)>,
) -> ConductorResult<()> {
    let cells_tasks = cell_ids_with_proofs.into_iter().map(|(cell_id, proof)| {
        let conductor = conductor.clone();
        let cell_id_inner = cell_id.clone();
        tokio::spawn(async move {
            let space = conductor
                .get_or_create_space(cell_id_inner.dna_hash())
                .map_err(|e| CellError::FailedToCreateDnaSpace(e.into()))?;

            let dht_store = space.dht_store;
            let ribosome = conductor.get_ribosome(&cell_id_inner).map_err(Box::new)?;

            Cell::genesis(cell_id_inner.clone(), conductor, dht_store, ribosome, proof).await
        })
        .map_err(CellError::from)
        .map(|genesis_result| (cell_id, genesis_result.and_then(|r| r)))
    });
    let (_success, errors): (Vec<CellId>, Vec<(CellId, CellError)>) =
        futures::future::join_all(cells_tasks)
            .await
            .into_iter()
            .partition_map(|(cell_id, r)| match r {
                Ok(()) => either::Either::Left(cell_id),
                Err(err) => either::Either::Right((cell_id, err)),
            });

    // TODO: Reference count the databases successfully created here and clean them up on error.

    // If there were errors, cleanup and return the errors
    if !errors.is_empty() {
        Err(ConductorError::GenesisFailed { errors })
    } else {
        Ok(())
    }
}

/// Get a "standard" AppBundle from a single DNA, with Create provisioning,
/// with no modifiers, and arbitrary role names.
/// Allows setting the clone_limit for every DNA.
pub fn app_manifest_from_dnas(
    dnas_with_roles: &[impl DnaWithRole],
    clone_limit: u32,
    memproofs_deferred: bool,
    network_seed: Option<String>,
) -> AppManifest {
    let roles: Vec<_> = dnas_with_roles
        .iter()
        .map(|dr| {
            let dna = dr.dna();
            let mut modifiers = DnaModifiersOpt::none();
            modifiers.network_seed.clone_from(&network_seed);
            AppRoleManifest {
                name: dr.role(),
                dna: AppRoleDnaManifest {
                    path: Some(format!("{}", dna.dna_hash())),
                    modifiers,
                    installed_hash: Some(dr.dna().dna_hash().clone().into()),
                    clone_limit,
                },
                provisioning: Some(CellProvisioning::Create { deferred: false }),
            }
        })
        .collect();

    AppManifestCurrentBuilder::default()
        .name("[generated]".into())
        .description(None)
        .roles(roles)
        .allow_deferred_memproofs(memproofs_deferred)
        .build()
        .unwrap()
        .into()
}

/// Build [`DhtOp`]s from wire rows for the
/// integration dump. Rows that fail to build are dropped (the same lenient
/// behaviour the wire path uses), so the result is a best-effort view.
pub fn wire_rows_to_ops(
    chain: Vec<holochain_state::dht_store::K2ChainOpForWireRow>,
    warrants: Vec<holochain_state::dht_store::K2WarrantForWireRow>,
) -> Vec<holochain_types::op::DhtOp> {
    chain
        .into_iter()
        .filter_map(|r| holochain_p2p::build_chain_dht_op(r).ok())
        .chain(
            warrants
                .into_iter()
                .filter_map(|r| holochain_p2p::build_warrant_dht_op(r).ok()),
        )
        .collect()
}

/// Dump the integration json state.
pub async fn integration_dump(
    dht_store: &DhtStoreRead,
) -> ConductorApiResult<IntegrationStateDump> {
    let (validation_limbo, integration_limbo, integrated) = dht_store.limbo_state_counts().await?;
    Ok(IntegrationStateDump {
        validation_limbo,
        integration_limbo,
        integrated,
    })
}

/// Dump the full integration json state.
/// Careful! This will return a lot of data.
pub async fn full_integration_dump(
    dht_store: &DhtStoreRead,
    dht_ops_cursor: Option<DhtOpsCursor>,
) -> ConductorApiResult<FullIntegrationStateDump> {
    full_integration_dump_paginated(dht_store, dht_ops_cursor, None).await
}

/// Dump one page of the full integration JSON state.
pub(crate) async fn full_integration_dump_paginated(
    dht_store: &DhtStoreRead,
    dht_ops_cursor: Option<DhtOpsCursor>,
    limit: Option<u32>,
) -> ConductorApiResult<FullIntegrationStateDump> {
    let after = dht_ops_cursor
        .as_ref()
        .map(|cursor| (cursor.when_received, &cursor.hash));
    let page = dht_store.dht_ops_page_for_dump(after, limit).await?;
    let dht_ops_cursor = page.cursor.map(|cursor| DhtOpsCursor {
        when_received: cursor.when_received,
        hash: cursor.hash,
    });
    let mut validation_limbo = Vec::new();
    let mut integration_limbo = Vec::new();
    let mut integrated = Vec::new();
    for row in page.rows {
        let op = match row.wire {
            holochain_state::dht_store::DumpOpWireRow::Chain(row) => {
                holochain_p2p::build_chain_dht_op(row).ok()
            }
            holochain_state::dht_store::DumpOpWireRow::Warrant(row) => {
                holochain_p2p::build_warrant_dht_op(row).ok()
            }
        };
        let Some(op) = op else {
            continue;
        };
        match row.state {
            holochain_state::dht_store::DumpOpState::ValidationLimbo => {
                validation_limbo.push(op);
            }
            holochain_state::dht_store::DumpOpState::IntegrationLimbo => {
                integration_limbo.push(op);
            }
            holochain_state::dht_store::DumpOpState::Integrated => integrated.push(op),
        }
    }

    Ok(FullIntegrationStateDump {
        validation_limbo,
        integration_limbo,
        integrated,
        dht_ops_cursor,
    })
}

/// Extract the modifiers from the RoleSettingsMap into their own HashMap
fn get_modifiers_map_from_role_settings(roles_settings: &Option<RoleSettingsMap>) -> ModifiersMap {
    match roles_settings {
        Some(role_settings_map) => role_settings_map
            .iter()
            .filter_map(|(role_name, role_settings)| {
                role_settings
                    .modifiers()
                    .map(|modifiers| (role_name.clone(), modifiers.clone()))
            })
            .collect(),
        None => HashMap::new(),
    }
}

/// Extract the memproofs from the RoleSettingsMap into their own HashMap
fn get_memproof_map_from_role_settings(role_settings: &Option<RoleSettingsMap>) -> MemproofMap {
    match role_settings {
        Some(role_settings_map) => role_settings_map
            .iter()
            .filter_map(|(role_name, role_settings)| match role_settings {
                #[allow(deprecated)]
                RoleSettings::UseExisting { .. } => None,
                RoleSettings::Provisioned { membrane_proof, .. } => membrane_proof
                    .as_ref()
                    .map(|m| (role_name.clone(), m.clone())),
            })
            .collect(),
        None => HashMap::new(),
    }
}

/// Extract the init properties from the RoleSettingsMap into their own HashMap
fn get_init_properties_map_from_role_settings(
    roles_settings: &Option<RoleSettingsMap>,
) -> InitPropertiesMap {
    match roles_settings {
        Some(role_settings_map) => role_settings_map
            .iter()
            .filter_map(|(role_name, role_settings)| match role_settings {
                #[allow(deprecated)]
                RoleSettings::UseExisting { .. } => None,
                RoleSettings::Provisioned {
                    init_properties, ..
                } => init_properties
                    .as_ref()
                    .map(|p| (role_name.clone(), p.clone())),
            })
            .collect(),
        None => HashMap::new(),
    }
}

/// Extract the existing cells ids from the RoleSettingsMap into their own HashMap
fn get_existing_cells_map_from_role_settings(
    roles_settings: &Option<RoleSettingsMap>,
) -> ExistingCellsMap {
    match roles_settings {
        Some(role_settings_map) => role_settings_map
            .iter()
            .filter_map(|(role_name, role_settings)| match role_settings {
                #[allow(deprecated)]
                RoleSettings::UseExisting { cell_id } => Some((role_name.clone(), cell_id.clone())),
                _ => None,
            })
            .collect(),
        None => HashMap::new(),
    }
}
