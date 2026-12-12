#![deny(missing_docs)]
//! This module is used to configure the conductor.
//!
//! #### Example minimum conductor config:
//!
//! ```rust
//! let yaml = r#"---
//!
//! ## Configure the keystore to be used.
//! keystore:
//!
//!   ## Use an in-process keystore with default database location.
//!   type: lair_server_in_proc
//!
//! ## Configure an admin WebSocket interface at a specific port.
//! admin_interfaces:
//!   - driver:
//!       type: websocket
//!       port: 1234
//!       allowed_origins: "*"
//!
//! ## Configure the network.
//! network:
//!
//!   ## Use the Holochain-provided dev-test bootstrap server.
//!   bootstrap_url: https://dev-test-bootstrap2.holochain.org
//!
//!   ## Use the iroh relay server.
//!   relay_url: https://use1-1.relay.n0.iroh-canary.iroh.link./
//!
//! "#;
//!
//!use holochain_conductor_api::conductor::ConductorConfig;
//!
//!let _: ConductorConfig = yaml_serde::from_str(yaml).unwrap();
//! ```

use crate::conductor::process::ERROR_CODE;
use crate::config::conductor::paths::DataRootPath;
use schemars::JsonSchema;
#[cfg(feature = "schema")]
use schemars::Schema;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;

mod admin_interface_config;
#[allow(missing_docs)]
mod error;
mod keystore_config;
/// Defines subdirectories of the config directory.
pub mod paths;
pub mod process;

pub use super::*;
pub use error::*;
pub use keystore_config::KeystoreConfig;

/// All the config information for the conductor
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConductorConfig {
    /// Override the environment specified tracing config.
    #[serde(default)]
    pub tracing_override: Option<String>,

    /// The WASM backend to use.
    ///
    /// Only needs to be set if multiple WASM backends are available to Holochain, otherwise it
    /// will default to the enabled backend.
    pub wasm_backend: Option<WasmBackend>,

    /// The path to the data root for this conductor;
    /// This can be `None` while building up the config programatically but MUST
    /// be set by the time the config is used to build a conductor.
    /// The database and compiled wasm directories are derived from this path.
    pub data_root_path: Option<DataRootPath>,

    /// Define how Holochain conductor will connect to a keystore.
    #[serde(default)]
    pub keystore: KeystoreConfig,

    /// Setup admin interfaces to control this conductor through a websocket connection.
    pub admin_interfaces: Option<Vec<AdminInterfaceConfig>>,

    /// Optional config for the network module.
    #[serde(default)]
    pub network: NetworkConfig,

    /// Override the default database synchronous strategy.
    ///
    /// See [sqlite documentation](https://www.sqlite.org/pragma.html#pragma_synchronous) for information about database sync levels.
    /// See [`DbSyncLevel`] for details.
    /// This is best left at its default value unless you know what you
    /// are doing.
    ///
    /// [sqlite documentation]: https://www.sqlite.org/pragma.html#pragma_synchronous
    #[serde(default)]
    pub db_sync_level: DbSyncLevel,

    /// Override the default number of read connections available per database.
    ///
    /// The value defaults to twice the number of CPUs, or 8, whichever is greater.
    ///
    /// Note that this configuration is related to the value of `incoming_request_concurrency_limit`.
    /// If one of these is modified, you may want to modify the other to reflect it.
    ///
    /// This is best left at its default value unless you know what you are doing.
    #[serde(default = "default_db_max_readers")]
    pub db_max_readers: u16,

    /// Maximum number of authority responses that can be served in parallel.
    ///
    /// These are responses to requests from other agents of
    /// `get`, `get_links`, `count_links`, `get_agent_activity`, and `must_get_agent_activity`.
    ///
    /// Any additional requests for authority responses beyond this limit are ignored.
    ///
    /// The default value is either 1 or the following calculated value, whichever is greater:
    /// - The default value of `db_max_readers` minus 3, for readers allocated to concurrently running workflows.
    ///
    /// Note that this configuration is related to the value of `db_max_readers`.
    /// If one of these is modified, you may want to modify the other to reflect it.
    ///
    /// This is best left at its default value unless you know what you are doing.
    #[serde(default = "default_incoming_request_concurrency_limit")]
    pub incoming_request_concurrency_limit: u16,

    /// Number of peers that must agree on the chain head during source-chain restore.
    ///
    /// Increasing this value raises the cost of feeding a restoring agent a fabricated history
    /// but also raises the chance that restore fails on small or poorly-connected DHTs.
    #[serde(
        default = "default_restore_chain_quorum",
        deserialize_with = "deserialize_restore_chain_quorum"
    )]
    pub restore_chain_quorum: u8,

    /// Tuning parameters to adjust the behaviour of the conductor.
    #[serde(default)]
    pub tuning_params: Option<ConductorTuningParams>,

    /// Tracing scope.
    pub tracing_scope: Option<String>,
}

/// Database synchronous level configuration.
///
/// Corresponds to the `PRAGMA synchronous` pragma.
/// See [sqlite documentation](https://www.sqlite.org/pragma.html#pragma_synchronous).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
pub enum DbSyncLevel {
    /// Use xSync for all writes. Not needed for WAL mode.
    Full,
    /// Sync at critical moments. Default.
    #[default]
    Normal,
    /// Syncing is left to the operating system and power loss could result in corrupted database.
    Off,
}

/// Default value is either 8, or the number of CPU cores multiplied by 2, whichever is greater.
fn default_db_max_readers() -> u16 {
    calculate_default_db_max_readers(num_cpus::get())
}

fn calculate_default_db_max_readers(num_cpus_count: usize) -> u16 {
    let num_cpus_count = u16::try_from(num_cpus_count).unwrap_or(u16::MAX);
    let cpus_x2 = num_cpus_count.saturating_mul(2);
    std::cmp::max(cpus_x2, 8)
}

/// Default value is either 1 or the following calculated value, whichever is greater:
/// - The default value of `db_max_readers` minus 3, for readers allocated to concurrently running workflows.
fn default_incoming_request_concurrency_limit() -> u16 {
    std::cmp::max(default_db_max_readers() - 3, 1)
}

fn default_restore_chain_quorum() -> u8 {
    2
}

fn deserialize_restore_chain_quorum<'de, D>(deserializer: D) -> Result<u8, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = u8::deserialize(deserializer)?;
    if value == 0 {
        return Err(serde::de::Error::custom(
            "restore_chain_quorum must be greater than 0",
        ));
    }
    Ok(value)
}

impl Default for ConductorConfig {
    fn default() -> Self {
        Self {
            tracing_override: None,
            wasm_backend: None,
            data_root_path: None,
            keystore: KeystoreConfig::default(),
            admin_interfaces: None,
            network: NetworkConfig::default(),
            db_sync_level: DbSyncLevel::default(),
            db_max_readers: default_db_max_readers(),
            incoming_request_concurrency_limit: default_incoming_request_concurrency_limit(),
            restore_chain_quorum: default_restore_chain_quorum(),
            tuning_params: None,
            tracing_scope: None,
        }
    }
}

/// Helper function to load a config from a YAML string.
fn config_from_yaml<T>(yaml: &str) -> ConductorConfigResult<T>
where
    T: DeserializeOwned,
{
    yaml_serde::from_str(yaml).map_err(ConductorConfigError::SerializationError)
}

impl ConductorConfig {
    /// Create a conductor config from a YAML file path.
    pub fn load_yaml(path: &Path) -> ConductorConfigResult<ConductorConfig> {
        let config_yaml = std::fs::read_to_string(path).map_err(|err| match err {
            e @ std::io::Error { .. } if e.kind() == std::io::ErrorKind::NotFound => {
                ConductorConfigError::ConfigMissing(path.into())
            }
            _ => err.into(),
        })?;
        config_from_yaml(&config_yaml)
    }

    /// Get the tracing scope from the conductor config.
    pub fn tracing_scope(&self) -> Option<String> {
        self.tracing_scope.clone()
    }

    /// Get the data directory for this config or say something nice and die.
    pub fn data_root_path_or_die(&self) -> DataRootPath {
        match &self.data_root_path {
            Some(path) => path.clone(),
            None => {
                println!(
                    "
                    The conductor config does not contain a data_root_path. Please check and fix the
                    config file. Details:

                        Missing field `data_root_path`",
                );
                std::process::exit(ERROR_CODE);
            }
        }
    }

    /// Get the reports directory for this config.
    pub fn reports_path(&self) -> std::path::PathBuf {
        crate::conductor::paths::ReportsRootPath::try_from(self.data_root_path_or_die())
            .expect("can get reports path")
            .0
    }

    /// Get the conductor tuning params for this config (default if not set)
    pub fn conductor_tuning_params(&self) -> ConductorTuningParams {
        self.tuning_params.clone().unwrap_or_default()
    }
}

/// The WASM backend to use.
///
/// Note that the backend must be available in the Holochain binary, otherwise it will reject the
/// configuration at startup.
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq, JsonSchema)]
#[serde(deny_unknown_fields)]
pub enum WasmBackend {
    /// Use the cranelift WASM compiler.
    ///
    /// Recommended as the default for users.
    #[serde(rename = "cranelift")]
    Cranelift,

    /// Use the LLVM WASM compiler.
    ///
    /// Recommended for service conductors, where the LLVM toolchain can be provided and improved
    /// WASM execution time is wanted.
    #[serde(rename = "LLVM")]
    Llvm,

    /// Use the wasmi WASM compiler.
    ///
    /// Recommended where neither cranelift nor LLVM can be used. This is known to be the case on
    /// iOS where compilation on the fly is not permitted.
    #[serde(rename = "wasmi")]
    Wasmi,
}

/// Configure Kitsune2 Reporting.
#[derive(Clone, Default, Deserialize, Serialize, Debug, PartialEq, JsonSchema)]
#[serde(
    rename_all = "snake_case",
    rename_all_fields = "snake_case",
    deny_unknown_fields
)]
pub enum ReportConfig {
    /// Default to no reporting.
    #[default]
    None,

    /// Enable JsonL(ines) reporting.
    JsonLines {
        /// How many days worth of report files to retain.
        days_retained: u32,

        /// How often to report Fetched-Op aggregated data in seconds.
        fetched_op_interval_s: u32,
    },
}

/// Custom schemars representation for `Option<Url2>`.
///
/// `holochain_util` 0.9.0-dev.10 only provides [`url2_schema`] for a required
/// `Url2`. This stays in the conductor crate so an optional URL can be
/// described without a dependency bump.
///
/// [`url2_schema`]: holochain_util::jsonschema::url2_schema
fn optional_url2_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({
        "anyOf": [
            { "type": "string", "format": "uri" },
            { "type": "null" }
        ]
    })
}

/// Per-space network configuration overrides, keyed by DNA hash (base64).
///
/// These override the default bootstrap_url, relay_url, and auth material
/// for specific spaces/DNAs.
#[derive(Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct SpaceNetworkOverride {
    /// Override the bootstrap server URL for this space.
    #[serde(default)]
    #[schemars(schema_with = "optional_url2_schema")]
    pub bootstrap_url: Option<url2::Url2>,
    /// Override the relay server URL for this space. When set, this relay will
    /// be dynamically added to the iroh endpoint when the space is created.
    #[serde(default)]
    #[schemars(schema_with = "optional_url2_schema")]
    pub relay_url: Option<url2::Url2>,
    /// Override the base64-encoded authentication material for the bootstrap
    /// service for this space. Required when the space's bootstrap server
    /// uses a different auth credential than the conductor default.
    #[serde(default)]
    pub base64_auth_material: Option<String>,

    /// Standard base64 authentication material for this space's relay.
    ///
    /// Copied onto the cell override when the app does not set it. Holochain's
    /// field name is `base64_relay_auth_material`; the p2p actor writes it to
    /// Kitsune2's `auth_material_relay_base64` for `configure_for_space`.
    /// Kitsune reads that key only from a per-space override, not from the
    /// global module config. The conductor-wide `base64_auth_material_relay`
    /// stays on the transport builder.
    ///
    /// It is used only together with a relay URL for the space, from
    /// [`Self::relay_url`] or the app manifest; without one it is ignored
    /// (the conductor logs a warning), and the conductor-wide relay never
    /// receives it.
    ///
    /// When this is `None`, [`Self::base64_auth_material`] is used instead
    /// (one login for a bootstrap and relay pair). URLs are not compared:
    /// whatever relay is in effect for the space, from the app manifest or
    /// from this override, receives it.
    #[serde(default)]
    pub base64_relay_auth_material: Option<String>,
}

impl std::fmt::Debug for SpaceNetworkOverride {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpaceNetworkOverride")
            .field("bootstrap_url", &self.bootstrap_url)
            .field("relay_url", &self.relay_url)
            .field(
                "base64_auth_material",
                &redacted_auth(&self.base64_auth_material),
            )
            .field(
                "base64_relay_auth_material",
                &redacted_auth(&self.base64_relay_auth_material),
            )
            .finish()
    }
}

fn redacted_auth(secret: &Option<String>) -> Option<&'static str> {
    secret.as_ref().map(|_| "<redacted>")
}

impl SpaceNetworkOverride {
    /// Fill any unset cell override from this conductor space override.
    ///
    /// Values already present on `merged` (from the app manifest) win and are
    /// taken as they are. Auth fields are not on the app manifest, so they
    /// arrive only through this path. When no relay credential is set here,
    /// the bootstrap credential is used as the relay credential.
    pub fn fill_cell_overrides(
        &self,
        merged: &mut holochain_types::cell_config_overrides::CellConfigOverrides,
    ) {
        if merged.bootstrap_url.is_none() {
            merged.bootstrap_url = self.bootstrap_url.as_ref().map(|u| u.to_string());
        }
        if merged.relay_url.is_none() {
            merged.relay_url = self.relay_url.as_ref().map(|u| u.to_string());
        }
        if merged.base64_auth_material.is_none() {
            merged.base64_auth_material = self.base64_auth_material.clone();
        }
        if merged.base64_relay_auth_material.is_none() {
            merged.base64_relay_auth_material = self
                .base64_relay_auth_material
                .clone()
                .or_else(|| self.base64_auth_material.clone());
        }
    }
}

/// All the network config information for the conductor.
#[derive(Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct NetworkConfig {
    /// Authentication material if required by the bootstrap service.
    ///
    /// This material should be specified as a base64 url-safe, with no padding, string.
    #[serde(default)]
    pub base64_auth_material_bootstrap: Option<String>,

    /// Authentication material if required by the relay service.
    ///
    /// This material should be specified as a base64 url-safe, with no padding, string.
    #[serde(default)]
    pub base64_auth_material_relay: Option<String>,

    /// The Kitsune2 bootstrap server to use for WAN discovery.
    #[schemars(schema_with = "holochain_util::jsonschema::url2_schema")]
    pub bootstrap_url: url2::Url2,

    /// The iroh relay server address used with the iroh transport.
    #[schemars(schema_with = "holochain_util::jsonschema::url2_schema")]
    pub relay_url: url2::Url2,

    /// The amount of time, in seconds, to elapse before a request-response roundtrip times out.
    ///
    /// This value defaults to 60 seconds.
    ///
    /// This additionally sets two related timestamps:
    /// - The time to elapse before a single transport message times out (i.e. a request or response). Set to the floor of 1/2 of this value, so defaults to 30 seconds.
    /// - The time to elapse while attempting to establish a webrtc connection, before falling back to a relay connection. Set to the floor of 3/8 of this value, so defaults to 22 seconds.
    #[serde(default = "default_request_timeout_s")]
    pub request_timeout_s: u64,

    /// The target arc factor to apply when receiving hints from kitsune2.
    /// In normal operation, leave this as the default 1.
    /// For leacher nodes that do not contribute to gossip, set to zero.
    #[serde(default = "default_target_arc_factor")]
    pub target_arc_factor: u32,

    /// Configure Kitsune2 Reporting.
    #[serde(default)]
    pub report: ReportConfig,

    /// Per-space network configuration overrides, keyed by DNA hash (base64).
    ///
    /// Allows configuring different bootstrap and relay servers, and per-space
    /// bootstrap and relay auth material, for specific DNA spaces. Overrides specified
    /// here take effect as a fallback when the app manifest does not provide
    /// its own override.
    ///
    /// Example:
    /// ```yaml
    /// space_overrides:
    ///   "uhC0k...base64DnaHash...":
    ///     bootstrap_url: https://special-bootstrap.example.com
    ///   "uhC0k...anotherDnaHash...":
    ///     bootstrap_url: https://other-bootstrap.example.com
    ///     relay_url: https://other-relay.example.com
    ///     base64_auth_material: dGVzdA==
    ///     base64_relay_auth_material: cmVsYXk=
    /// ```
    #[serde(default)]
    pub space_overrides: HashMap<String, SpaceNetworkOverride>,

    /// Use this advanced field to directly configure kitsune2.
    ///
    /// The above options actually just set specific values in this config.
    /// Use only if you know what you are doing!
    #[cfg_attr(feature = "schema", schemars(schema_with = "kitsune2_config_schema"))]
    pub advanced: Option<serde_json::Value>,

    /// Disable the bootstrap module.
    #[cfg(feature = "test-utils")]
    #[serde(default)]
    pub disable_bootstrap: bool,

    /// Disable Kitsune publish.
    #[cfg(feature = "test-utils")]
    #[serde(default)]
    pub disable_publish: bool,

    /// Disable Kitsune gossip.
    #[cfg(feature = "test-utils")]
    #[serde(default)]
    pub disable_gossip: bool,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            base64_auth_material_bootstrap: None,
            base64_auth_material_relay: None,
            bootstrap_url: url2::Url2::parse("https://dev-test-bootstrap2.holochain.org"),
            relay_url: url2::Url2::parse("https://use1-1.relay.n0.iroh-canary.iroh.link./"),
            request_timeout_s: default_request_timeout_s(),
            target_arc_factor: default_target_arc_factor(),
            report: Default::default(),
            space_overrides: HashMap::new(),
            advanced: None,
            #[cfg(feature = "test-utils")]
            disable_bootstrap: false,
            #[cfg(feature = "test-utils")]
            disable_publish: false,
            #[cfg(feature = "test-utils")]
            disable_gossip: false,
        }
    }
}

const fn default_request_timeout_s() -> u64 {
    60
}

const fn default_target_arc_factor() -> u32 {
    1
}

impl std::fmt::Debug for NetworkConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = f.debug_struct("NetworkConfig");
        s.field(
            "base64_auth_material_bootstrap",
            &self
                .base64_auth_material_bootstrap
                .as_ref()
                .map(|_| "<redacted>"),
        );
        s.field(
            "base64_auth_material_relay",
            &self
                .base64_auth_material_relay
                .as_ref()
                .map(|_| "<redacted>"),
        );
        s.field("bootstrap_url", &self.bootstrap_url);
        s.field("relay_url", &self.relay_url);
        s.field("request_timeout_s", &self.request_timeout_s);
        s.field("target_arc_factor", &self.target_arc_factor);
        s.field("report", &self.report);
        s.field("space_overrides", &self.space_overrides);
        s.field("advanced", &self.advanced);
        #[cfg(feature = "test-utils")]
        {
            s.field("disable_bootstrap", &self.disable_bootstrap);
            s.field("disable_publish", &self.disable_publish);
            s.field("disable_gossip", &self.disable_gossip);
        }
        s.finish()
    }
}

impl NetworkConfig {
    /// Set the gossip interval.
    #[cfg(feature = "test-utils")]
    pub fn with_gossip_initiate_interval_ms(mut self, initiate_interval_ms: u32) -> Self {
        self.insert_into_config(|module_config| {
            Self::insert_module_config(
                module_config,
                "k2Gossip",
                "initiateIntervalMs",
                serde_json::Value::Number(serde_json::Number::from(initiate_interval_ms)),
            )?;

            Ok(())
        })
        .unwrap();

        self
    }

    /// Set the gossip initiate jitter.
    #[cfg(feature = "test-utils")]
    pub fn with_gossip_initiate_jitter_ms(mut self, initiate_jitter_ms: u32) -> Self {
        self.insert_into_config(|module_config| {
            Self::insert_module_config(
                module_config,
                "k2Gossip",
                "initiateJitterMs",
                serde_json::Value::Number(serde_json::Number::from(initiate_jitter_ms)),
            )?;

            Ok(())
        })
        .unwrap();

        self
    }

    /// Set the gossip min initiate interval.
    #[cfg(feature = "test-utils")]
    pub fn with_gossip_min_initiate_interval_ms(mut self, min_initiate_interval_ms: u32) -> Self {
        self.insert_into_config(|module_config| {
            Self::insert_module_config(
                module_config,
                "k2Gossip",
                "minInitiateIntervalMs",
                serde_json::Value::Number(serde_json::Number::from(min_initiate_interval_ms)),
            )?;

            Ok(())
        })
        .unwrap();

        self
    }

    /// Set the gossip round timeout.
    #[cfg(feature = "test-utils")]
    pub fn with_gossip_round_timeout_ms(mut self, round_timeout_ms: u32) -> Self {
        self.insert_into_config(|module_config| {
            Self::insert_module_config(
                module_config,
                "k2Gossip",
                "roundTimeoutMs",
                serde_json::Value::Number(serde_json::Number::from(round_timeout_ms)),
            )?;

            Ok(())
        })
        .unwrap();

        self
    }

    /// Convert the network config to a K2 config object.
    ///
    /// Values that are set directly on the network config are merged into the [`NetworkConfig::advanced`] field.
    pub fn to_k2_config(&self) -> ConductorConfigResult<serde_json::Value> {
        let mut working = self
            .advanced
            .clone()
            .unwrap_or_else(|| serde_json::Value::Object(Default::default()));

        if let Some(module_config) = working.as_object_mut() {
            Self::insert_module_config(
                module_config,
                "coreBootstrap",
                "serverUrl",
                serde_json::Value::String(self.bootstrap_url.as_str().into()),
            )?;

            // connectTimeoutS is set to the floor of 3/8 of the request_timeout_s.
            let connect_timeout_s: serde_json::Number = ((self.request_timeout_s * 3) / 8).into();
            Self::insert_module_config(
                module_config,
                "irohTransport",
                "connectTimeoutS",
                serde_json::Value::Number(connect_timeout_s),
            )?;

            Self::insert_module_config(
                module_config,
                "irohTransport",
                "relayUrl",
                serde_json::Value::String(self.relay_url.as_str().into()),
            )?;
        } else {
            return Err(ConductorConfigError::InvalidNetworkConfig(
                "advanced field must be an object".to_string(),
            ));
        }

        Ok(working)
    }

    #[cfg(feature = "test-utils")]
    fn insert_into_config(
        &mut self,
        mutator: impl Fn(&mut serde_json::Map<String, serde_json::Value>) -> ConductorConfigResult<()>,
    ) -> ConductorConfigResult<()> {
        if self.advanced.is_none() {
            self.advanced = Some(serde_json::Value::Object(Default::default()));
        }

        if let Some(module_config) = self
            .advanced
            .as_mut()
            .expect("Just checked")
            .as_object_mut()
        {
            mutator(module_config)?;
        }

        Ok(())
    }

    // Helper function for injecting a key-value pair into a module's configuration
    fn insert_module_config(
        module_config: &mut serde_json::Map<String, serde_json::Value>,
        module: &str,
        key: &str,
        value: serde_json::Value,
    ) -> ConductorConfigResult<()> {
        if let Some(module_config) = module_config.get_mut(module) {
            if let Some(module_config) = module_config.as_object_mut() {
                if module_config.contains_key(key) {
                    tracing::warn!("The {} module configuration contains a '{}' field, which is being overwritten", module, key);
                }

                // The config for this module exists and is an object, insert the key-value pair
                module_config.insert(key.into(), value);
            } else {
                // The configuration for this module exists, but isn't an object
                return Err(ConductorConfigError::InvalidNetworkConfig(format!(
                    "advanced.{module} field must be an object"
                )));
            }
        } else {
            // The config for this module isn't set at all, so we need to insert it
            module_config.insert(
                module.into(),
                serde_json::json!({
                    key: value,
                }),
            );
        }

        Ok(())
    }
}

/// Tuning parameters to adjust the behaviour of the conductor.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConductorTuningParams {
    /// The delay between retries of sys validation when there are missing dependencies waiting to be found on the DHT.
    ///
    /// Default: 10 seconds
    pub sys_validation_retry_delay: Option<std::time::Duration>,
    /// The delay between retries attempts at resolving failed countersigning sessions.
    ///
    /// This is potentially a very heavy operation because it has to gather information from the network,
    /// so it is recommended not to set this too low.
    ///
    /// Default: 5 minutes
    pub countersigning_resolution_retry_delay: Option<std::time::Duration>,
    /// The maximum number of times that Holochain should attempt to resolve a failed countersigning session.
    ///
    /// Note that this *only* applies to sessions that fail through a timeout. Sessions that fail because
    /// of a conductor crash or otherwise will not be limited by this value. This is a safety measure to
    /// make it less likely that timeout leads to a wrong decision because of a temporary network issue.
    ///
    /// Holochain will always try once, whatever value you set. The possible values for this setting are:
    /// - `None`: Not set, then Holochain will just make a single attempt and then consider the session failed
    ///   if it can't make a decision.
    /// - `Some(0)`: Holochain will treat this the same as a session that failed after a crash. It will retry
    ///   until it can make a decision or until the user forces a decision.
    /// - `Some(n)`, n > 0: Holochain will retry `n` times, including the required first attempt. If
    ///   it can't make a decision after `n` retries, it will consider the session failed.
    pub countersigning_resolution_retry_limit: Option<usize>,
    /// Only publish a DhtOp once during this interval. This allows for triggering the publish workflow
    /// frequently without flooding the network with spurious publishes.
    ///
    /// Default: 5 minutes
    pub min_publish_interval: Option<std::time::Duration>,
    /// How often the publish workflow should be triggered.
    ///
    /// This should only be set in tests and will not be respected in production.
    ///
    /// Default: None
    pub publish_trigger_interval: Option<std::time::Duration>,
    /// Disable self-validation of authored ops.
    ///
    /// This is intended *ONLY* for testing. Disabling self-validation means that you lose the
    /// protection of checking your own ops before publishing them to the DHT. This is useful
    /// when testing warrants, where you want to intentionally author invalid ops.
    pub disable_self_validation: bool,
    /// Prevent issuance of warrants. Useful for testing whether warrants are gossiped
    /// and published.
    ///
    /// Default: false
    #[cfg(feature = "test-utils")]
    pub disable_warrant_issuance: bool,
}

impl ConductorTuningParams {
    /// Create a new [`ConductorTuningParams`] with all values missing, which will cause the defaults to be used.
    pub fn new() -> Self {
        Self {
            sys_validation_retry_delay: None,
            countersigning_resolution_retry_delay: None,
            countersigning_resolution_retry_limit: None,
            min_publish_interval: None,
            publish_trigger_interval: None,
            disable_self_validation: false,
            #[cfg(feature = "test-utils")]
            disable_warrant_issuance: false,
        }
    }

    /// Get the current value of `sys_validation_retry_delay` or its default value.
    pub fn sys_validation_retry_delay(&self) -> std::time::Duration {
        self.sys_validation_retry_delay
            .unwrap_or_else(|| std::time::Duration::from_secs(10))
    }

    /// Get the current value of `countersigning_resolution_retry_delay` or its default value.
    pub fn countersigning_resolution_retry_delay(&self) -> std::time::Duration {
        self.countersigning_resolution_retry_delay
            .unwrap_or_else(|| std::time::Duration::from_secs(60 * 5))
    }

    /// Get the current value of `min_publish_interval` or its default value.
    pub fn min_publish_interval(&self) -> std::time::Duration {
        self.min_publish_interval
            .unwrap_or_else(|| std::time::Duration::from_secs(60 * 5))
    }
}

impl Default for ConductorTuningParams {
    fn default() -> Self {
        let empty = Self::new();
        Self {
            sys_validation_retry_delay: Some(empty.sys_validation_retry_delay()),
            countersigning_resolution_retry_delay: Some(
                empty.countersigning_resolution_retry_delay(),
            ),
            countersigning_resolution_retry_limit: None,
            publish_trigger_interval: None,
            min_publish_interval: None,
            disable_self_validation: false,
            #[cfg(feature = "test-utils")]
            disable_warrant_issuance: false,
        }
    }
}

#[cfg(feature = "schema")]
fn kitsune2_config_schema(generator: &mut schemars::SchemaGenerator) -> Schema {
    #[allow(dead_code)]
    #[derive(JsonSchema)]
    #[schemars(rename_all = "camelCase")]
    struct K2Config {
        #[serde(flatten)]
        core_bootstrap: Option<kitsune2_core::factories::CoreBootstrapModConfig>,
        #[serde(flatten)]
        core_fetch: Option<kitsune2_core::factories::CoreFetchModConfig>,
        #[serde(flatten)]
        core_publish: Option<kitsune2_core::factories::CorePublishModConfig>,
        #[serde(flatten)]
        core_space: Option<kitsune2_core::factories::CoreSpaceModConfig>,
        #[serde(flatten)]
        mem_peer_store: Option<kitsune2_core::factories::MemPeerStoreModConfig>,
        #[serde(flatten)]
        k2_gossip: Option<kitsune2_gossip::K2GossipModConfig>,
        #[cfg(feature = "kitsune2_transport_iroh")]
        #[serde(flatten)]
        iroh_transport: Option<kitsune2_transport_iroh::IrohTransportModConfig>,
    }

    let schema = schemars::schema_for!(Option<K2Config>);

    for (k, v) in schema
        .get("$defs")
        .and_then(|d| d.as_object())
        .expect("No definitions")
    {
        if generator
            .definitions_mut()
            .insert(k.clone(), v.clone())
            .is_some()
        {
            tracing::warn!("Conflicting definition for {k} in K2Config");
        }
    }

    schema
}

#[cfg(test)]
mod tests {
    use super::*;
    use holochain_types::websocket::AllowedOrigins;
    use matches::assert_matches;
    use std::path::Path;
    use std::path::PathBuf;

    #[test]
    fn config_load_yaml() {
        let bad_path = Path::new("fake");
        let result = ConductorConfig::load_yaml(bad_path);
        assert_eq!(
            "Err(ConfigMissing(\"fake\"))".to_string(),
            format!("{result:?}")
        );

        // successful load test in conductor/interactive
    }

    #[test]
    fn config_bad_yaml() {
        let result: ConductorConfigResult<ConductorConfig> = config_from_yaml("this isn't yaml");
        assert_matches!(result, Err(ConductorConfigError::SerializationError(_)));
    }

    #[test]
    fn config_complete_minimal_config() {
        let yaml = r#"---
    data_root_path: /path/to/env
    keystore:
      type: danger_test_keystore
    "#;
        let result: ConductorConfig = config_from_yaml(yaml).unwrap();
        pretty_assertions::assert_eq!(
            result,
            ConductorConfig {
                tracing_override: None,
                wasm_backend: None,
                data_root_path: Some(PathBuf::from("/path/to/env").into()),
                network: NetworkConfig::default(),
                keystore: KeystoreConfig::DangerTestKeystore,
                admin_interfaces: None,
                db_sync_level: DbSyncLevel::default(),
                db_max_readers: default_db_max_readers(),
                tuning_params: None,
                tracing_scope: None,
                incoming_request_concurrency_limit: default_incoming_request_concurrency_limit(),
                restore_chain_quorum: default_restore_chain_quorum(),
            }
        );
    }

    #[test]
    fn config_rejects_unrecognized_fields() {
        // Test unrecognized field at top level
        let yaml = r#"---
data_root_path: /path/to/env
keystore:
  type: danger_test_keystore
unknown_field: some_value
   "#;
        let result: ConductorConfigResult<ConductorConfig> = config_from_yaml(yaml);
        assert_matches!(result, Err(ConductorConfigError::SerializationError(_)));
        if let Err(ConductorConfigError::SerializationError(e)) = result {
            let error_msg = e.to_string();
            assert!(
                error_msg.contains("unknown_field"),
                "Error message should mention the unknown field name: {}",
                error_msg
            );
        }

        // Test unrecognized field in keystore config
        let yaml = r#"---
data_root_path: /path/to/env
keystore:
  type: lair_server
  unknown_keystore_field: true
   "#;
        let result: ConductorConfigResult<ConductorConfig> = config_from_yaml(yaml);
        assert_matches!(result, Err(ConductorConfigError::SerializationError(_)));
        if let Err(ConductorConfigError::SerializationError(e)) = result {
            let error_msg = e.to_string();
            assert!(
                error_msg.contains("unknown_keystore_field"),
                "Error message should mention the unknown field name: {}",
                error_msg
            );
        }
    }

    #[test]
    fn admin_interface_rejects_unrecognized_fields() {
        // Test unrecognized field in admin interface
        let yaml = r#"---
data_root_path: /path/to/env
keystore:
  type: danger_test_keystore
admin_interfaces:
  - driver:
      type: websocket
      port: 12345
      allowed_origins: "*"
      unknown_driver_field: test
   "#;
        let result: ConductorConfigResult<ConductorConfig> = config_from_yaml(yaml);
        assert_matches!(result, Err(ConductorConfigError::SerializationError(_)));
        if let Err(ConductorConfigError::SerializationError(e)) = result {
            let error_msg = e.to_string();
            assert!(
                error_msg.contains("unknown_driver_field"),
                "Error message should mention the unknown field name: {}",
                error_msg
            );
        }

        // Test unrecognized field at admin interface level
        let yaml = r#"---
data_root_path: /path/to/env
keystore:
  type: danger_test_keystore
admin_interfaces:
  - driver:
      type: websocket
      port: 12345
      allowed_origins: "*"
    unknown_admin_field: value
   "#;
        let result: ConductorConfigResult<ConductorConfig> = config_from_yaml(yaml);
        assert_matches!(result, Err(ConductorConfigError::SerializationError(_)));
        if let Err(ConductorConfigError::SerializationError(e)) = result {
            let error_msg = e.to_string();
            assert!(
                error_msg.contains("unknown_admin_field"),
                "Error message should mention the unknown field name: {}",
                error_msg
            );
        }
    }

    #[test]
    fn empty_config_uses_default_values() {
        let result: ConductorConfig = config_from_yaml("").unwrap();
        pretty_assertions::assert_eq!(result, ConductorConfig::default());
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn config_complete_config() {
        holochain_trace::test_run();

        let yaml = r#"---
    data_root_path: /path/to/env

    keystore:
      type: lair_server_in_proc

    admin_interfaces:
      - driver:
          type: websocket
          port: 1234
          allowed_origins: "*"

    network:
      bootstrap_url: https://test-boot.tld
      relay_url: https://relay.tld
      request_timeout_s: 70
      advanced: {
        "my": {
          "totally": {
            "random": {
              "advanced": {
                "config": true
              }
            }
          }
        }
      }

    db_sync_level: Off
    db_max_readers: 100
    incoming_request_concurrency_limit: 100
    "#;

        let result: ConductorConfigResult<ConductorConfig> = config_from_yaml(yaml);
        let mut network_config = NetworkConfig::default();
        network_config.bootstrap_url = url2::url2!("https://test-boot.tld");
        network_config.relay_url = url2::url2!("https://relay.tld");
        network_config.request_timeout_s = 70;
        network_config.advanced = Some(serde_json::json!({
            "my": {
                "totally": {
                    "random": {
                        "advanced": {
                            "config": true,
                        }
                    }
                }
            }
        }));

        pretty_assertions::assert_eq!(
            result.unwrap(),
            ConductorConfig {
                tracing_override: None,
                wasm_backend: None,
                data_root_path: Some(PathBuf::from("/path/to/env").into()),
                keystore: KeystoreConfig::LairServerInProc { lair_root: None },
                admin_interfaces: Some(vec![AdminInterfaceConfig {
                    driver: InterfaceDriver::Websocket {
                        port: 1234,
                        danger_bind_addr: None,
                        allowed_origins: AllowedOrigins::Any
                    }
                }]),
                network: network_config,
                db_sync_level: DbSyncLevel::Off,
                db_max_readers: 100,
                incoming_request_concurrency_limit: 100,
                restore_chain_quorum: default_restore_chain_quorum(),
                tuning_params: None,
                tracing_scope: None,
            }
        );
    }

    #[test]
    fn config_new_lair_keystore() {
        let yaml = r#"---
    data_root_path: /path/to/env
    keystore:
      type: lair_server
      connection_url: "unix:///var/run/lair-keystore/socket?k=EcRDnP3xDIZ9Rk_1E-egPE0mGZi5CcszeRxVkb2QXXQ"
    "#;
        let result: ConductorConfigResult<ConductorConfig> = config_from_yaml(yaml);
        pretty_assertions::assert_eq!(
            result.unwrap(),
            ConductorConfig {
                tracing_override: None,
                wasm_backend: None,
                data_root_path: Some(PathBuf::from("/path/to/env").into()),
                network: NetworkConfig::default(),
                keystore: KeystoreConfig::LairServer {
                    connection_url: url2::url2!("unix:///var/run/lair-keystore/socket?k=EcRDnP3xDIZ9Rk_1E-egPE0mGZi5CcszeRxVkb2QXXQ"),
                },
                admin_interfaces: None,
                db_sync_level: DbSyncLevel::default(),
                db_max_readers: default_db_max_readers(),
                tuning_params: None,
                tracing_scope: None,
                incoming_request_concurrency_limit: default_incoming_request_concurrency_limit(),
                restore_chain_quorum: default_restore_chain_quorum(),
            }
        );
    }

    #[test]
    fn default_network_config_accepted_by_k2() {
        let network_config = NetworkConfig::default();
        let k2_config = network_config.to_k2_config().unwrap();

        let builder = kitsune2_core::default_test_builder()
            .with_default_config()
            .unwrap();
        builder.config.set_module_config(&k2_config).unwrap();
        builder.validate_config().unwrap();
    }

    #[test]
    fn network_config_preserves_advanced_overrides() {
        let network_config = NetworkConfig {
            advanced: Some(serde_json::json!({
                "coreBootstrap": {
                    "backoffMinMs": "3500",
                },
                "irohTransport": {
                    "relayAllowPlainText": "true"
                },
                "coreSpace": {
                    "reSignFreqMs": "1000",
                }
            })),
            ..Default::default()
        };

        let k2_config = network_config.to_k2_config().unwrap();

        let builder = kitsune2_core::default_test_builder()
            .with_default_config()
            .unwrap();
        builder.config.set_module_config(&k2_config).unwrap();
        builder.validate_config().unwrap();

        assert_eq!(
            k2_config,
            serde_json::json!({
                "coreBootstrap": {
                    "serverUrl": "https://dev-test-bootstrap2.holochain.org/",
                    "backoffMinMs": "3500",
                },
                "irohTransport": {
                    "connectTimeoutS": 22,
                    "relayUrl": "https://use1-1.relay.n0.iroh-canary.iroh.link./",
                    "relayAllowPlainText": "true"
                },
                "coreSpace": {
                    "reSignFreqMs": "1000",
                }
            })
        );
    }

    #[test]
    fn network_config_overrides_conflicting_advanced_fields() {
        let network_config = NetworkConfig {
            advanced: Some(serde_json::json!({
                "coreBootstrap": {
                    "serverUrl": "https://something-else.net",
                },
                "irohTransport": {
                    "relayUrl": "https://iroh.nowhere.net",
                },
            })),
            ..Default::default()
        };

        let k2_config = network_config.to_k2_config().unwrap();

        let builder = kitsune2_core::default_test_builder()
            .with_default_config()
            .unwrap();
        builder.config.set_module_config(&k2_config).unwrap();
        builder.validate_config().unwrap();

        assert_eq!(
            k2_config,
            serde_json::json!({
                "coreBootstrap": {
                    "serverUrl": "https://dev-test-bootstrap2.holochain.org/",
                },
                "irohTransport": {
                    "connectTimeoutS": 22,
                    "relayUrl": "https://use1-1.relay.n0.iroh-canary.iroh.link./",
                },
            })
        );
    }

    #[test]
    fn tune_kitsune_params_for_testing() {
        let network_config = NetworkConfig::default()
            .with_gossip_round_timeout_ms(100)
            .with_gossip_initiate_interval_ms(200)
            .with_gossip_initiate_jitter_ms(50)
            .with_gossip_min_initiate_interval_ms(300);

        let k2_config = network_config.to_k2_config().unwrap();

        let builder = kitsune2_core::default_test_builder()
            .with_default_config()
            .unwrap();
        builder.config.set_module_config(&k2_config).unwrap();
        builder.validate_config().unwrap();

        assert_eq!(
            k2_config,
            serde_json::json!({
                "coreBootstrap": {
                    "serverUrl": "https://dev-test-bootstrap2.holochain.org/",
                },
                "irohTransport": {
                    "connectTimeoutS": 22,
                    "relayUrl": "https://use1-1.relay.n0.iroh-canary.iroh.link./",
                },
                "k2Gossip": {
                    "roundTimeoutMs": 100,
                    "initiateIntervalMs": 200,
                    "initiateJitterMs": 50,
                    "minInitiateIntervalMs": 300,
                }
            })
        );
    }

    #[test]
    fn config_space_overrides() {
        let yaml = r#"---
    data_root_path: /path/to/env
    keystore:
      type: danger_test_keystore
    network:
      bootstrap_url: https://default-boot.tld
      relay_url: https://relay.tld
      space_overrides:
        "uhC0kDnaHash1":
          bootstrap_url: https://special-boot.tld
        "uhC0kDnaHash2":
          bootstrap_url: https://other-boot.tld
          relay_url: https://other-relay.tld
        "uhC0kDnaHash3":
          bootstrap_url: https://authed-boot.tld
          base64_auth_material: dGVzdA==
          relay_url: https://authed-relay.tld/relay
          base64_relay_auth_material: cmVsYXk=
    "#;
        let result: ConductorConfig = config_from_yaml(yaml).unwrap();
        assert_eq!(result.network.space_overrides.len(), 3);

        let override1 = result.network.space_overrides.get("uhC0kDnaHash1").unwrap();
        assert_eq!(
            override1.bootstrap_url.as_ref().unwrap().as_str(),
            "https://special-boot.tld/"
        );
        assert!(override1.relay_url.is_none());
        assert!(override1.base64_auth_material.is_none());
        assert!(override1.base64_relay_auth_material.is_none());

        let override2 = result.network.space_overrides.get("uhC0kDnaHash2").unwrap();
        assert_eq!(
            override2.bootstrap_url.as_ref().unwrap().as_str(),
            "https://other-boot.tld/"
        );
        assert_eq!(
            override2.relay_url.as_ref().unwrap().as_str(),
            "https://other-relay.tld/"
        );
        assert!(override2.base64_relay_auth_material.is_none());

        let override3 = result.network.space_overrides.get("uhC0kDnaHash3").unwrap();
        assert_eq!(
            override3.bootstrap_url.as_ref().unwrap().as_str(),
            "https://authed-boot.tld/"
        );
        assert_eq!(override3.base64_auth_material.as_ref().unwrap(), "dGVzdA==");
        assert_eq!(
            override3.relay_url.as_ref().unwrap().as_str(),
            "https://authed-relay.tld/relay"
        );
        assert_eq!(
            override3.base64_relay_auth_material.as_deref(),
            Some("cmVsYXk=")
        );
    }

    #[test]
    fn space_override_fills_relay_auth_without_clobbering_app_values() {
        use holochain_types::cell_config_overrides::CellConfigOverrides;

        let conductor = SpaceNetworkOverride {
            bootstrap_url: Some(url2::url2!("https://conductor-boot.tld")),
            relay_url: Some(url2::url2!("https://conductor-relay.tld")),
            base64_auth_material: Some("Y29uZHVjdG9y".to_string()),
            base64_relay_auth_material: Some("cmVsYXk=".to_string()),
        };
        let mut merged = CellConfigOverrides {
            bootstrap_url: Some("https://app-boot.tld".to_string()),
            base64_auth_material: Some("YXBw".to_string()),
            ..Default::default()
        };
        conductor.fill_cell_overrides(&mut merged);
        assert_eq!(
            merged.bootstrap_url.as_deref(),
            Some("https://app-boot.tld")
        );
        assert_eq!(merged.base64_auth_material.as_deref(), Some("YXBw"));
        assert_eq!(
            merged.relay_url.as_deref(),
            Some("https://conductor-relay.tld/")
        );
        assert_eq!(
            merged.base64_relay_auth_material.as_deref(),
            Some("cmVsYXk=")
        );
    }

    #[test]
    fn space_override_uses_bootstrap_credential_for_relay_when_unset() {
        use holochain_types::cell_config_overrides::CellConfigOverrides;

        let conductor = SpaceNetworkOverride {
            bootstrap_url: None,
            relay_url: Some(url2::url2!("https://gated-relay.tld")),
            base64_auth_material: Some("Ym9vdA==".to_string()),
            base64_relay_auth_material: None,
        };
        let mut merged = CellConfigOverrides::default();
        conductor.fill_cell_overrides(&mut merged);
        assert_eq!(
            merged.base64_relay_auth_material.as_deref(),
            Some("Ym9vdA==")
        );
    }

    #[test]
    fn space_override_debug_redacts_auth_material() {
        let bootstrap_secret = "super-secret-bootstrap-token-9f3a";
        let relay_secret = "super-secret-relay-token-9f3a";
        let over = SpaceNetworkOverride {
            bootstrap_url: Some(url2::url2!("https://boot.example")),
            relay_url: Some(url2::url2!("https://relay.example")),
            base64_auth_material: Some(bootstrap_secret.to_string()),
            base64_relay_auth_material: Some(relay_secret.to_string()),
        };

        let rendered = format!("{over:?}");
        assert!(
            !rendered.contains(bootstrap_secret),
            "bootstrap secret leaked into Debug: {rendered}"
        );
        assert!(
            !rendered.contains(relay_secret),
            "relay secret leaked into Debug: {rendered}"
        );
        assert!(
            rendered.contains("<redacted>"),
            "Debug should mark a set secret as redacted: {rendered}"
        );
        assert!(
            rendered.contains("relay.example"),
            "relay URL is not a secret and stays visible: {rendered}"
        );
    }

    #[test]
    fn config_without_space_overrides_still_works() {
        // Existing configs without space_overrides should parse fine
        let yaml = r#"---
    data_root_path: /path/to/env
    keystore:
      type: danger_test_keystore
    network:
      bootstrap_url: https://default-boot.tld
      relay_url: https://relay.tld
    "#;
        let result: ConductorConfig = config_from_yaml(yaml).unwrap();
        assert!(result.network.space_overrides.is_empty());
    }

    #[test]
    fn default_db_max_readers_calculation() {
        let config = ConductorConfig::default();
        assert_eq!(config.db_max_readers, default_db_max_readers());

        // On systems with <= 4 CPUs, db_max_readers should default to 8.
        let cpu_count = 4;
        assert_eq!(calculate_default_db_max_readers(cpu_count), 8);

        let cpu_count = 3;
        assert_eq!(calculate_default_db_max_readers(cpu_count), 8);

        // On systems with > 4 CPUs, db_max_readers should default to 2x CPU count
        let cpu_count = 5;
        assert_eq!(calculate_default_db_max_readers(cpu_count), 10);

        // db_max_readers won't overflow
        let cpu_count = (u16::MAX as usize / 2) + 1;
        assert_eq!(calculate_default_db_max_readers(cpu_count), u16::MAX);

        let cpu_count = u32::MAX as usize;
        assert_eq!(calculate_default_db_max_readers(cpu_count), u16::MAX);
    }

    #[cfg(feature = "schema")]
    #[test]
    fn schema_generation() {
        let schema = schemars::schema_for!(ConductorConfig);
        let schema_json = serde_json::to_value(&schema).unwrap();

        let default_config = ConductorConfig::default();
        let default_config_json = serde_json::to_value(&default_config).unwrap();

        jsonschema::validate(&schema_json, &default_config_json).unwrap();
    }

    #[test]
    fn config_restore_chain_quorum_default() {
        let yaml = r#"---
    data_root_path: /path/to/env
    keystore:
      type: danger_test_keystore
    "#;
        let result: ConductorConfig = config_from_yaml(yaml).unwrap();
        assert_eq!(result.restore_chain_quorum, 2);
    }

    #[test]
    fn config_restore_chain_quorum_explicit() {
        let yaml = r#"---
    data_root_path: /path/to/env
    keystore:
      type: danger_test_keystore
    restore_chain_quorum: 5
    "#;
        let result: ConductorConfig = config_from_yaml(yaml).unwrap();
        assert_eq!(result.restore_chain_quorum, 5);
    }

    #[test]
    fn config_restore_chain_quorum_rejects_zero() {
        let yaml = r#"---
    data_root_path: /path/to/env
    keystore:
      type: danger_test_keystore
    restore_chain_quorum: 0
    "#;
        let result: ConductorConfigResult<ConductorConfig> = config_from_yaml(yaml);
        assert_matches!(result, Err(ConductorConfigError::SerializationError(_)));
    }
}
