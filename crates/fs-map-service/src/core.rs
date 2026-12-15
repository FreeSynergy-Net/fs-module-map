//! The map module as a `ModuleCore` for `fs_rpc::Guarded`: the forms `rows` and `single-record`, and the commands
//! `map.list`, `map.get`, `map.create`, `map.update`, `layer.add`, `layer.remove`, `layer.move`, and nothing else.
//!
//! Pattern: Adapter - binds `FormSource` (`page`, `invoke`) to the port `Maps` (generic, so the memory store runs the very same
//! core). The order check -> change -> report stands once in `Guarded<MapCore>`. Deviation: nothing can be taken back yet (delete
//! and restore come with the trash over the activity log): `changes` is empty and `command_of` names nothing, so the door answers
//! `unknown-change` to every revert. Rights are asked by `Guarded` and, once more before any read of the store, by `page`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`
#![allow(clippy::unused_async_trait_impl)] // the trait is async, some methods have nothing to await

use fs_kernel_interfaces::module::{
    Applied, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, Context, Declaration,
    ModuleCore, ModuleRead, Page, PageQuery, Refusal, RightsRules, StepRef,
};
use fs_kernel_interfaces::object::Stamped;
use fs_kernel_module::{CommandKind, declaration, read_commands};
use fs_kernel_types::PersonRef;
use fs_kernel_types::Utc;
use fs_map_module::{LayerKinds, Maps, PageRequest, Regions, StatByRef};

use crate::catalog::COMMANDS;
use crate::errors::refusal_of;
use crate::forms::{
    COMMAND_CREATE, COMMAND_GET, COMMAND_LAYER_ADD, COMMAND_LAYER_MOVE, COMMAND_LAYER_REMOVE,
    COMMAND_LIST, COMMAND_REGION_CANCEL, COMMAND_REGION_CREATE, COMMAND_REGION_DOWNLOAD,
    COMMAND_REGION_FAILED, COMMAND_REGION_FINISHED, COMMAND_REGION_GET, COMMAND_REGION_LIST,
    COMMAND_REGION_PLAN, COMMAND_REGION_PROGRESS, COMMAND_REGION_REMOVE, COMMAND_REGION_RETRY,
    COMMAND_UPDATE, LEVEL, PROVIDER, Served, refuse, served,
};
use crate::limits::Limits;
use crate::rows::{row, whole};
use fs_kernel_interfaces::module::kinds;

/// The map module over one store of maps, the limits it keeps and the rules that say who may.
pub struct MapCore<D> {
    pub(crate) maps: D,
    pub(crate) regions: Box<dyn Regions>,
    pub(crate) files: Box<dyn StatByRef>,
    pub(crate) owner: PersonRef,
    pub(crate) kinds: LayerKinds,
    pub(crate) limits: Limits,
    rules: Box<dyn RightsRules>,
    declared: Declaration,
}

/// What `catalog/commands.json` declares.
fn declared() -> Declaration {
    // The list and the new map are about the set, a look-up and every change about one record.
    let commands = read_commands(COMMANDS, |key| match key {
        COMMAND_LIST
        | COMMAND_CREATE
        | COMMAND_REGION_LIST
        | COMMAND_REGION_CREATE
        | COMMAND_REGION_PLAN => CommandKind::Set,
        _ => CommandKind::Record,
    })
    .expect("the embedded commands.json reads");
    declaration(&commands).expect("the embedded commands.json declares every command completely")
}

impl<D: Maps + 'static> MapCore<D> {
    /// The module over `maps` and the offline `regions` of the same person, the `files` seam (what the files store knows), the
    /// `owner` (whose files may be named) and with these `limits`; `rules` say who may.
    #[must_use]
    pub fn new(
        maps: D,
        regions: Box<dyn Regions>,
        files: Box<dyn StatByRef>,
        owner: PersonRef,
        kinds: LayerKinds,
        limits: Limits,
        rules: Box<dyn RightsRules>,
    ) -> Self {
        Self {
            maps,
            regions,
            files,
            owner,
            kinds,
            limits,
            rules,
            declared: declared(),
        }
    }

    /// What this module offers on a page of the list: a new map on the set.
    fn offer(page: &mut Page) {
        page.may = vec![COMMAND_CREATE.to_owned()];
    }

    async fn rows_page(&self, q: &PageQuery) -> Result<Page, Refusal> {
        if !q.scope.is_empty() && q.scope != "all" {
            return Err(refuse(
                kinds::UNKNOWN_SCOPE,
                "the rows of this module have the scope \"all\" (or none)",
            ));
        }
        let skip = match q.cursor.trim() {
            "" => 0,
            c => c.parse::<usize>().map_err(|_| {
                refuse(
                    kinds::BAD_ARGUMENTS,
                    "cursor: is the cursor of a page before",
                )
            })?,
        };
        let listed = self
            .maps
            .list(PageRequest {
                skip,
                take: self.limits.page.of(q.limit),
            })
            .await
            .map_err(|e| refusal_of(&e))?;
        let next = skip + listed.items.len();
        let mut page = Page::default();
        page.records = listed.items.iter().map(row).collect();
        page.total = Some(listed.total as u64);
        if next < listed.total {
            page.next = next.to_string();
        }
        Self::offer(&mut page);
        Ok(page)
    }

    async fn record_page(&self, scope: &str) -> Result<Page, Refusal> {
        // A scope that is no id names no map: the same answer as an unknown id.
        let id = fs_map_module::MapId::parse(scope)
            .map_err(|_| refuse(kinds::UNKNOWN_RECORD, "no such map"))?;
        let found = self.maps.get(&id).await.map_err(|e| refusal_of(&e))?;
        let mut page = Page::default();
        page.records = vec![whole(&found)];
        page.total = Some(1);
        Ok(page)
    }
}

impl<D: Maps + 'static> ModuleRead for MapCore<D> {
    fn level(&self) -> u32 {
        LEVEL
    }

    fn provider(&self) -> &str {
        PROVIDER
    }

    fn rules(&self) -> &dyn RightsRules {
        self.rules.as_ref()
    }

    fn declared(&self) -> &Declaration {
        &self.declared
    }

    async fn page(&self, cx: &Context, q: PageQuery) -> Result<Page, Refusal> {
        let Some(form) = served(&q.form) else {
            return Err(refuse(
                kinds::UNKNOWN_FORM,
                "this module draws rows@1.0.0 and single-record@1.2.0",
            ));
        };
        if self.rules.hidden(cx, "", "").is_some() {
            return Ok(Page::default());
        }
        match form {
            Served::Rows => self.rows_page(&q).await,
            Served::Record => self.record_page(&q.scope).await,
        }
    }

    async fn blob(&self, _cx: &Context, _record: &str, _field: &str) -> Result<Blob, Refusal> {
        Err(refuse(
            kinds::UNSUPPORTED,
            "this module has no image or file field",
        ))
    }

    async fn changes(&self, _cx: &Context, _q: ChangesQuery) -> Result<ChangePage, Refusal> {
        Ok(ChangePage::default())
    }

    fn feed(&self, _sink: ChangeFeed) {
        // No change feed yet: the answer of a command tells the new record.
    }
}

impl<D: Maps + 'static> ModuleCore for MapCore<D> {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        let c = &sent.command().what;
        match c.command.as_str() {
            COMMAND_LIST => self.list(c).await,
            COMMAND_GET => self.get(c).await,
            COMMAND_CREATE => self.create(c).await,
            COMMAND_UPDATE => self.update(c).await,
            COMMAND_LAYER_ADD => self.layer_add(c).await,
            COMMAND_LAYER_REMOVE => self.layer_remove(c).await,
            COMMAND_LAYER_MOVE => self.layer_move(c).await,
            COMMAND_REGION_LIST => self.region_list(c).await,
            COMMAND_REGION_GET => self.region_get(c).await,
            COMMAND_REGION_PLAN => self.region_plan(c),
            COMMAND_REGION_CREATE => self.region_create(c).await,
            COMMAND_REGION_DOWNLOAD => self.region_start(c).await,
            COMMAND_REGION_CANCEL => self.region_cancel(c).await,
            COMMAND_REGION_RETRY => self.region_retry(c).await,
            COMMAND_REGION_REMOVE => self.region_remove(c).await,
            COMMAND_REGION_PROGRESS => self.region_progress(c).await,
            COMMAND_REGION_FINISHED => self.region_finished(c).await,
            COMMAND_REGION_FAILED => self.region_failed(c).await,
            other => Err(refuse(
                kinds::UNKNOWN_COMMAND,
                format!("no command {other:?}"),
            )),
        }
    }

    /// No command of this module can be taken back yet. The door gets no further than `command_of`, which names nothing.
    async fn revert(
        &self,
        _cleared: ClearedRevert<'_>,
        _step: StepRef,
        _at: Utc,
    ) -> Result<Applied, Refusal> {
        Err(refuse(
            kinds::NOT_REVERTIBLE,
            "taking back comes with the trash over the activity log",
        ))
    }

    /// No change is recorded with its command (`changes` is empty): `None` for every change and every caller.
    async fn command_of(&self, _cx: &Context, _change: &str) -> Result<Option<String>, Refusal> {
        Ok(None)
    }
}
