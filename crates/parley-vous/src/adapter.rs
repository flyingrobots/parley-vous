//! The native calling convention. The core owns every protocol decision.
use crate::bridge::{
    AbortOutcome, Bridge, CaptureRequest, CloseOutcome, EmitOutcome, EmitRequest, EndOutcome,
    HookAction, HookReply, HookRequest, Host, Identity, InputOutcome, InputRequest, ReadAnswer,
    ReadRequest, StartConfiguration, StartOutcome, ToolDeclaration, UncaughtRequest,
};
use crate::{
    NativeClock, NativeEnvironment, NativeFilesystem, NativeRandomness, NativeStreams, read,
};
use serde::de::DeserializeOwned;
use std::fmt;

/// The five native ports borrowed for one core operation.
pub type NativeHost<'a> =
    Host<'a, NativeFilesystem, NativeEnvironment, NativeClock, NativeRandomness, NativeStreams>;

/// One bridge and its native host. Handles belong to the instance that starts them.
pub struct Adapter {
    bridge: Bridge,
    fs: NativeFilesystem,
    env: NativeEnvironment,
    clock: NativeClock,
    randomness: NativeRandomness,
    streams: NativeStreams,
}

/// Failures of the Rust calling convention. Protocol refusals remain typed core outcomes.
#[derive(Debug)]
pub enum AdapterError {
    /// A typed bridge payload could not be encoded or decoded.
    Json(serde_json::Error),
    /// The linked core version or one of its schema-set digests differs from the adapter’s
    /// independent package pins (ADR 0001).
    SchemaSetMismatch,
    /// The core reported a handle outside the bridge's integer range.
    Handle(std::num::TryFromIntError),
    /// A handler returned an error. Its handle remains available for explicit recovery.
    Handler {
        /// The handle issued for the run passed to the handler.
        run: u32,
        /// The error the handler returned.
        source: Box<Self>,
    },
}

impl fmt::Display for AdapterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(e) => write!(f, "bridge payload: {e}"),
            Self::SchemaSetMismatch => f.write_str("bridge.schema_set_mismatch"),
            Self::Handle(e) => write!(f, "bridge handle: {e}"),
            Self::Handler { run, source } => write!(f, "handler for run {run}: {source}"),
        }
    }
}
impl std::error::Error for AdapterError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(e) => Some(e),
            Self::SchemaSetMismatch => None,
            Self::Handle(e) => Some(e),
            Self::Handler { source, .. } => Some(source.as_ref()),
        }
    }
}
impl From<serde_json::Error> for AdapterError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}

fn decoded<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, AdapterError> {
    // These bytes are produced by the linked core. User-supplied bytes go through its parser.
    Ok(serde_json::from_slice(bytes)?)
}

/// The successive outcomes of running a handler. A startup refusal or discovery has no
/// handler or end; a refused end leaves the run open and has no close outcome.
#[derive(Debug)]
pub struct HandledRun {
    /// The outcome of starting the tool.
    pub start: StartOutcome,
    /// The result of ending a started run after the handler returns.
    pub end: Option<EndOutcome>,
    /// The result of releasing the handle after the run ended.
    pub close: Option<CloseOutcome>,
}

impl Adapter {
    /// Check the directly linked core against the identities compiled into this adapter
    /// package, before constructing a host or allowing any operation.
    ///
    /// # Errors
    /// A mismatch in the core version, protocol schema set or bridge schema set returns
    /// [`AdapterError::SchemaSetMismatch`]. An unreadable identity returns a payload error.
    pub fn new() -> Result<Self, AdapterError> {
        let required: Identity = decoded(include_bytes!("../core-identity.json"))?;
        if Self::identity()? != required {
            return Err(AdapterError::SchemaSetMismatch);
        }
        Ok(Self {
            bridge: Bridge::new(),
            fs: NativeFilesystem::default(),
            env: NativeEnvironment,
            clock: NativeClock::default(),
            randomness: NativeRandomness,
            streams: NativeStreams,
        })
    }

    /// Dispatch typed package callbacks by slot. Returning an error follows the core's callback
    /// failure policy. A callback must complete synchronously and must not re-enter this adapter.
    ///
    /// # Errors
    /// Returns the same package identity errors as [`Self::new`].
    pub fn with_callbacks<E>(
        dispatch: impl Fn(u32, HookRequest) -> Result<HookReply, E> + Send + Sync + 'static,
    ) -> Result<Self, AdapterError> {
        let adapter = Self::new()?;
        let bridge = Bridge::with_callbacks(move |slot, bytes| {
            let Ok(request) = serde_json::from_slice::<HookRequest>(bytes) else {
                return Vec::new();
            };
            let contract = request.contract;
            let reply = dispatch(slot, request).unwrap_or(HookReply {
                contract,
                action: HookAction::Failed,
                text: None,
                record: None,
                diagnostic: None,
            });
            serde_json::to_vec(&reply).unwrap_or_default()
        });
        Ok(Self { bridge, ..adapter })
    }

    /// Record text captured by the package as a receipt-only step.
    ///
    /// # Errors
    /// Returns a payload conversion error. Protocol refusals are ordinary outcomes.
    pub fn capture(
        &mut self,
        run: u32,
        request: &CaptureRequest,
    ) -> Result<EmitOutcome, AdapterError> {
        let (bridge, mut host) = self.wire();
        decoded(&bridge.capture(&mut host, run, &serde_json::to_vec(request)?))
    }

    /// Report a tool handler exception with the writer's fixed diagnostic identity.
    ///
    /// # Errors
    /// Returns a payload conversion error. Protocol refusals are ordinary outcomes.
    pub fn uncaught(
        &mut self,
        run: u32,
        request: &UncaughtRequest,
    ) -> Result<EmitOutcome, AdapterError> {
        let (bridge, mut host) = self.wire();
        decoded(&bridge.uncaught(&mut host, run, &serde_json::to_vec(request)?))
    }

    /// Borrow the linked bridge and its native ports to submit original payload bytes.
    pub fn wire(&mut self) -> (&mut Bridge, NativeHost<'_>) {
        (
            &mut self.bridge,
            Host {
                fs: &mut self.fs,
                env: &self.env,
                clock: &mut self.clock,
                randomness: &mut self.randomness,
                streams: &mut self.streams,
            },
        )
    }

    /// Identify the linked core and both schema sets.
    ///
    /// # Errors
    /// Returns a payload decoding error if the linked core's response is unreadable.
    pub fn identity() -> Result<Identity, AdapterError> {
        decoded(&Bridge::identity())
    }

    /// Start the declared tool with the provided arguments.
    ///
    /// # Errors
    /// Returns a payload conversion error. A startup refusal is an ordinary outcome.
    pub fn start(
        &mut self,
        tool: &ToolDeclaration,
        config: &StartConfiguration,
    ) -> Result<StartOutcome, AdapterError> {
        let (bridge, mut host) = self.wire();
        decoded(&bridge.start(
            &mut host,
            &serde_json::to_vec(tool)?,
            &serde_json::to_vec(config)?,
        ))
    }

    /// Emit a record on a run from this instance.
    ///
    /// # Errors
    /// Returns a payload conversion error. A write refusal is an ordinary outcome.
    pub fn emit(&mut self, run: u32, request: &EmitRequest) -> Result<EmitOutcome, AdapterError> {
        let (bridge, mut host) = self.wire();
        decoded(&bridge.emit(&mut host, run, &serde_json::to_vec(request)?))
    }

    /// Observe or settle a declared input through the core.
    ///
    /// # Errors
    /// Returns a payload conversion error. Input refusals are ordinary outcomes.
    pub fn input(
        &mut self,
        run: u32,
        request: &InputRequest,
    ) -> Result<InputOutcome, AdapterError> {
        let (bridge, mut host) = self.wire();
        decoded(&bridge.input(&mut host, run, &serde_json::to_vec(request)?))
    }

    /// End the run with its handler's status.
    ///
    /// # Errors
    /// Returns a payload decoding error.
    pub fn end(&mut self, run: u32, status: u8) -> Result<EndOutcome, AdapterError> {
        let (bridge, mut host) = self.wire();
        decoded(&bridge.end(&mut host, run, status))
    }

    /// Ask the core to discard an open run and report its remaining files.
    ///
    /// # Errors
    /// Returns a payload decoding error.
    pub fn abort(&mut self, run: u32) -> Result<AbortOutcome, AdapterError> {
        decoded(&self.bridge.abort(&mut self.fs, run))
    }

    /// Release a completed handle.
    ///
    /// # Errors
    /// Returns a payload decoding error.
    pub fn close(&mut self, run: u32) -> Result<CloseOutcome, AdapterError> {
        decoded(&self.bridge.close(run))
    }

    /// Record a bridge query and return its answer.
    ///
    /// # Errors
    /// Returns a payload conversion error. A query refusal is an ordinary outcome.
    pub fn read(&mut self, request: &ReadRequest) -> Result<ReadAnswer, AdapterError> {
        let (bridge, mut host) = self.wire();
        decoded(&bridge.read_with_callbacks(&mut host, &serde_json::to_vec(request)?))
    }

    /// Run a handler only when startup returns a handle, end it, then close the ended handle.
    ///
    /// # Errors
    /// Returns conversion errors and handler errors. A handler error retains the handle in
    /// [`AdapterError::Handler`]; a refused end is returned for the caller to retry or abort.
    pub fn run(
        &mut self,
        tool: &ToolDeclaration,
        config: &StartConfiguration,
        handler: impl FnOnce(&mut Self, u32) -> Result<u8, AdapterError>,
    ) -> Result<HandledRun, AdapterError> {
        let start = self.start(tool, config)?;
        let mut outcome = HandledRun {
            start,
            end: None,
            close: None,
        };
        if let Some(handle) = outcome.start.run {
            let run = u32::try_from(handle).map_err(AdapterError::Handle)?;
            let status = handler(self, run).map_err(|e| AdapterError::Handler {
                run,
                source: Box::new(e),
            })?;
            let end = self.end(run, status)?;
            if end.status.is_some() {
                outcome.close = Some(self.close(run)?);
            }
            outcome.end = Some(end);
        }
        Ok(outcome)
    }

    /// Use the core reader's query options and return its digest or decline.
    ///
    /// # Errors
    /// Returns an authority refusal before starting any run or touching the filesystem, or the
    /// core's query error unchanged.
    pub fn query(
        &mut self,
        request: &read::QueryRequest,
        options: &read::QueryOptions,
        selection: &read::AuthoritySelection,
        host_state: &read::HostAuthorityState,
        sources: &read::SourceSelection,
    ) -> Result<Result<read::QueryOutcome, read::QueryError>, read::AuthorityRefusal> {
        let (_, host) = self.wire();
        read::query_receipts_authorized(
            host.fs,
            host.env,
            host.clock,
            host.randomness,
            host.streams,
            request,
            options,
            selection,
            host_state,
            sources,
        )
    }

    /// Open the specified records in order, using the core's drill-down operation.
    ///
    /// # Errors
    /// Returns an authority refusal before starting any run or touching the filesystem, or the
    /// core's query error unchanged.
    pub fn open(
        &mut self,
        request: &read::OpenRequest,
        options: &read::QueryOptions,
        selection: &read::AuthoritySelection,
        host_state: &read::HostAuthorityState,
        sources: &read::SourceSelection,
    ) -> Result<Result<read::OpenOutcome, read::QueryError>, read::AuthorityRefusal> {
        let (_, host) = self.wire();
        read::open_records_authorized(
            host.fs,
            host.env,
            host.clock,
            host.randomness,
            host.streams,
            request,
            options,
            selection,
            host_state,
            sources,
        )
    }
}
