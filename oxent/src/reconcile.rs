use crate::hot::HostState;
use crate::ui::{self, Arena, Buffers, Erased, ItemFn, Lift, Model, Val, walk};
use crate::{App, Backdrop, Theme, Ui, Value, Window, ffi};
use core::any::Any;
use core::cell::{Cell, RefCell};
use core::ffi::{c_char, c_void};
use core::ptr::null_mut;
use oxent_sys as sys;
use std::collections::{HashMap, VecDeque};
use std::ffi::CString;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::sync::{LazyLock, Mutex};

const ZERO_STAMP: sys::XtkChangeStamp = sys::XtkChangeStamp { source: 0, revision: 0 };

static REGIONS: LazyLock<Mutex<HashMap<u64, u64>>> = LazyLock::new(Default::default);
static INVALID: AtomicBool = AtomicBool::new(false);
static APP: AtomicPtr<sys::FluxApp> = AtomicPtr::new(null_mut());

pub(crate) fn live_app() -> *mut sys::FluxApp {
    APP.load(Ordering::Acquire)
}

unsafe extern "C" fn redraw(ctx: *mut c_void) {
    unsafe { sys::flux_app_redraw(ctx as *mut sys::FluxApp) };
}

pub fn invalidate<K: core::hash::Hash>(key: K) -> bool {
    if let Ok(mut regions) = REGIONS.lock() {
        *regions.entry(ui::hash(key)).or_insert(0) += 1;
    }
    INVALID.store(true, Ordering::Release);
    let app = APP.load(Ordering::Acquire);
    !app.is_null() && unsafe { sys::flux_app_invoke(app, Some(redraw), app as *mut c_void) }
}

fn region_rev(key: u64) -> u64 {
    REGIONS.lock().map(|m| m.get(&key).copied().unwrap_or(0)).unwrap_or(0)
}

struct Shared<A: App> {
    queue: RefCell<VecDeque<A::Msg>>,
    app: Cell<*mut sys::FluxApp>,
    dirty: Cell<bool>,
}

impl<A: App> Shared<A> {
    fn wake(&self) {
        let app = self.app.get();
        if !app.is_null() {
            unsafe { sys::flux_app_redraw(app) };
        }
    }
}

struct NodeState<A: App> {
    ty: u32,
    shared: Cell<*const Shared<A>>,
    handlers: RefCell<Vec<(u32, Erased)>>,
    window: Cell<Option<(i32, i32, i32)>>,
    echo: Cell<sys::XtkChangeStamp>,
    user_events: Cell<u64>,
    stale: Cell<bool>,
    owner: Option<Weak<NodeState<A>>>,
}

fn mark_stale<A: App>(state: &NodeState<A>) {
    state.stale.set(true);
    let mut owner = state.owner.as_ref().and_then(Weak::upgrade);
    while let Some(s) = owner {
        s.stale.set(true);
        owner = s.owner.as_ref().and_then(Weak::upgrade);
    }
}

enum Sub {
    Pending(sys::XtkSubRef),
    Live(sys::XtkSubId),
}

struct Node<A: App> {
    ctrl: sys::XtkCtrl,
    local: Option<sys::XtkLocalId>,
    ty: u32,
    key: Option<u64>,
    props: Vec<(u32, Value)>,
    state: Rc<NodeState<A>>,
    subs: Vec<(u32, Sub)>,
    kids: Vec<Node<A>>,
    memo: Option<(u64, u64)>,
    model: Option<Model>,
    focus: Option<u64>,
}

impl<A: App> Node<A> {
    fn target(&self) -> sys::XtkNodeRef {
        match self.local {
            Some(id) => ffi::local(id),
            None => ffi::existing(self.ctrl),
        }
    }
}

unsafe extern "C" fn trampoline<A: App>(arg: *mut c_void, event: *const sys::XtkEvent) -> u32 {
    let state = unsafe { &*(arg as *const NodeState<A>) };
    let event = unsafe { &*event };
    let shared = unsafe { &*state.shared.get() };
    if event.id == sys::XTK_EVENT_REALIZE && state.ty != sys::XTK_CTRL_CALENDAR {
        let w = unsafe { event.payload.u.window };
        state.window.set(Some((w.first, w.last, w.lanes)));
        mark_stale(state);
        shared.dirty.set(true);
        shared.wake();
        return sys::XTK_EVENT_HANDLED;
    }
    if event.change.revision > state.echo.get().revision {
        state.echo.set(event.change);
    }
    if event.cause == sys::XTK_EVENT_CAUSE_USER && event.id < 64 {
        state.user_events.set(state.user_events.get() | (1u64 << event.id));
    }
    let handler = match state.handlers.try_borrow() {
        Ok(hs) => hs.iter().find(|(id, _)| *id == event.id).map(|(_, h)| h.clone()),
        Err(_) => None,
    };
    let Some(handler) = handler else { return sys::XTK_EVENT_CONTINUE };
    let Some((raw_msg, disp)) = handler(&event.payload) else { return sys::XTK_EVENT_CONTINUE };
    let Ok(msg) = raw_msg.downcast::<A::Msg>() else { return sys::XTK_EVENT_CONTINUE };
    shared.queue.borrow_mut().push_back(*msg);
    shared.wake();
    disp
}

struct Recon<'r, 'a, 'ui, A: App> {
    arena: &'a Arena<'ui>,
    txn: &'r mut sys::XtkTxn,
    shared: *const Shared<A>,
    graveyard: Vec<Node<A>>,
    resub: bool,
    owner: Option<Weak<NodeState<A>>>,
    focus: Option<sys::XtkNodeRef>,
    pool: Vec<Vec<u32>>,
    patches: Vec<sys::XtkPropPatch>,
}

fn prop_f32(buf: &Buffers, el: u32, id: u32, fallback: f32) -> f32 {
    match walk(&buf.props, buf.els[el as usize].props).find(|(p, _)| *p == id) {
        Some((_, Val::F32(v))) if *v > 0.0 => *v,
        _ => fallback,
    }
}

fn group_row(counts: &[i32], row: i32) -> (i32, i32) {
    let (mut row, mut item) = (row, 0);
    for (g, size) in counts.iter().enumerate() {
        if row == 0 {
            return (g as i32, -1);
        }
        if row <= *size {
            return (g as i32, item + row - 1);
        }
        row -= 1 + size;
        item += size;
    }
    (-1, row + item)
}

fn clamp_window(first: i32, last: i32, lanes: i32, count: i32) -> (i32, i32) {
    if last < count {
        return (first, last);
    }
    let span = last - first;
    let last = count - 1;
    let first = (last - span).max(0);
    (first - first % lanes.max(1), last)
}

fn with_cstrs<R>(items: &[Option<&str>], f: impl FnOnce(&[*const c_char]) -> R) -> R {
    let owned: Vec<Option<CString>> =
        items.iter().map(|s| s.map(|s| CString::new(s.replace('\0', "")).unwrap_or_default())).collect();
    let ptrs: Vec<*const c_char> = owned.iter().map(|c| c.as_ref().map_or(core::ptr::null(), |c| c.as_ptr())).collect();
    f(&ptrs)
}

unsafe fn apply_model(txn: &mut sys::XtkTxn, target: sys::XtkNodeRef, model: &Model) -> bool {
    match model {
        Model::Strings(xs) => {
            let items: Vec<Option<&str>> = xs.iter().map(|s| Some(s.as_str())).collect();
            with_cstrs(&items, |p| unsafe { sys::xtk_txn_setitems(txn, target, p.as_ptr(), p.len() as i32) })
        }
        Model::Tabs(xs) => {
            let mut keep = Keep::default();
            let tabs: Vec<sys::XtkTabDesc> = xs
                .iter()
                .map(|t| sys::XtkTabDesc {
                    icon: keep_opt(&mut keep, t.icon.as_deref()),
                    label: keep_text(&mut keep, &t.label),
                    not_closable: !t.closable,
                })
                .collect();
            unsafe { sys::xtk_txn_settabs(txn, target, tabs.as_ptr(), tabs.len() as i32) }
        }
        Model::Segments(xs) => {
            let mut keep = Keep::default();
            let items: Vec<sys::XtkSegmentedItem> = xs
                .iter()
                .map(|s| sys::XtkSegmentedItem {
                    text: keep_opt(&mut keep, s.text.as_deref()),
                    icon: keep_opt(&mut keep, s.icon.as_deref()),
                    tip: keep_opt(&mut keep, s.tip.as_deref()),
                    disabled: s.disabled,
                })
                .collect();
            unsafe { sys::xtk_txn_setsegitems(txn, target, items.as_ptr(), items.len() as i32) }
        }
        Model::Selector(xs) => {
            let icons: Vec<Option<&str>> = xs.iter().map(|(i, _, _)| i.as_deref()).collect();
            let texts: Vec<Option<&str>> = xs.iter().map(|(_, t, _)| Some(t.as_str())).collect();
            with_cstrs(&icons, |i| {
                with_cstrs(&texts, |t| {
                    let items: Vec<sys::XtkSelectorItem> = xs
                        .iter()
                        .enumerate()
                        .map(|(n, (_, _, d))| sys::XtkSelectorItem { text: t[n], icon: i[n], disabled: *d })
                        .collect();
                    unsafe { sys::xtk_txn_setselitems(txn, target, items.as_ptr(), items.len() as i32) }
                })
            })
        }
        Model::Nav(xs, titlebar, title) => unsafe { apply_nav(txn, target, xs, *titlebar, title.as_deref()) },
        Model::Tree(roots) => {
            let mut keep = Keep::default();
            let descs = tree_descs(roots, &mut keep);
            let mut desc: sys::XtkTreeDesc = unsafe { core::mem::zeroed() };
            desc.roots = descs.as_ptr();
            desc.nroot = descs.len() as i32;
            unsafe { sys::xtk_txn_settree(txn, target, &desc) }
        }
    }
}

#[derive(Default)]
struct Keep {
    text: Vec<CString>,
    nodes: Vec<Box<[sys::XtkTreeNodeDesc]>>,
}

fn keep_text(keep: &mut Keep, s: &str) -> *const c_char {
    let owned = CString::new(s.replace('\0', "")).unwrap_or_default();
    let ptr = owned.as_ptr();
    keep.text.push(owned);
    ptr
}

fn keep_opt(keep: &mut Keep, s: Option<&str>) -> *const c_char {
    s.map_or(core::ptr::null(), |s| keep_text(keep, s))
}

fn tree_descs(nodes: &[crate::TreeNode], keep: &mut Keep) -> Box<[sys::XtkTreeNodeDesc]> {
    let descs: Vec<sys::XtkTreeNodeDesc> = nodes
        .iter()
        .map(|node| {
            let kids = tree_descs(&node.children, keep);
            let mut desc: sys::XtkTreeNodeDesc = unsafe { core::mem::zeroed() };
            desc.text = keep_text(keep, &node.text);
            desc.icon = keep_opt(keep, node.icon.as_deref());
            desc.expanded = node.expanded;
            desc.disabled = node.disabled;
            desc.checked = node.checked;
            desc.unrealized = node.unrealized;
            desc.child_count = kids.len() as i32;
            desc.children = if kids.is_empty() { core::ptr::null() } else { kids.as_ptr() };
            keep.nodes.push(kids);
            desc
        })
        .collect();
    descs.into_boxed_slice()
}

unsafe fn apply_nav(
    txn: &mut sys::XtkTxn,
    target: sys::XtkNodeRef,
    xs: &[crate::NavItem],
    titlebar: u8,
    title: Option<&str>,
) -> bool {
    let mut keep = Keep::default();
    let items: Vec<sys::XtkNavItemDesc> = xs
        .iter()
        .map(|item| {
            let mut desc: sys::XtkNavItemDesc = unsafe { core::mem::zeroed() };
            desc.kind = item.kind as _;
            desc.icon = keep_opt(&mut keep, item.icon.as_deref());
            desc.label = keep_opt(&mut keep, item.label.as_deref());
            desc.expanded = item.expanded;
            desc.unrealized = item.unrealized;
            if let Some(badge) = &item.badge {
                desc.has_badge = true;
                desc.badge_mode = badge.mode as _;
                desc.badge_value = badge.value;
                desc.badge_icon = keep_opt(&mut keep, badge.icon.as_deref());
            }
            desc
        })
        .collect();
    let mut desc: sys::XtkNavDesc = unsafe { core::mem::zeroed() };
    desc.items = items.as_ptr();
    desc.nitem = items.len() as i32;
    desc.window_title_bar = titlebar;
    desc.app_title = keep_opt(&mut keep, title);
    unsafe { sys::xtk_txn_setnav(txn, target, &desc) }
}

fn tree_flat_count(nodes: &[crate::TreeNode]) -> i32 {
    let mut n: i32 = 0;
    for node in nodes {
        n = n.saturating_add(1);
        if node.expanded && !node.children.is_empty() {
            n = n.saturating_add(tree_flat_count(&node.children));
        }
    }
    n
}

impl<'r, 'a, 'ui, A: App> Recon<'r, 'a, 'ui, A> {
    fn ty(&self, id: u32) -> u32 {
        self.arena.with(id, |d| d.ty)
    }

    fn kid_ids(&mut self, id: u32) -> Vec<u32> {
        let mut ids = self.pool.pop().unwrap_or_default();
        let buf = self.arena.buf.borrow();
        ids.extend(walk(&buf.kids, buf.els[id as usize].kids).copied());
        ids
    }

    fn realize_item(&mut self, id: u32, row_ty: u32, item: &ItemFn<'ui>, row_index: i32, item_index: i32, span: usize) {
        let row = self.arena.push(row_ty);
        self.arena.with(row, |d| d.key = Some((row_index as usize % span) as u64));
        let kid = item(item_index as usize);
        self.arena.kid(row, kid);
        self.arena.kid(id, row);
    }

    fn realize_header(&mut self, id: u32, header: &ItemFn<'ui>, group: usize) {
        unsafe { sys::flux_controls_use(&raw const sys::flux_ctrl_groupheader) };
        let head = self.arena.push(sys::XTK_CTRL_GROUPHEADER);
        self.arena.with(head, |d| d.key = Some((1u64 << 62) | group as u64));
        let kid = header(group);
        self.arena.kid(head, kid);
        self.arena.kid(id, head);
    }

    fn realize(&mut self, id: u32, window: Option<(i32, i32, i32)>) {
        let Some((count, idx)) = self.arena.with(id, |d| d.items) else { return };
        let is_tree = self.ty(id) == sys::XTK_CTRL_TREE;
        let groups = if is_tree { None } else { self.arena.with(id, |d| d.groups.clone()) };
        let total = if is_tree {
            self.arena.with(id, |d| match d.model.as_deref() {
                Some(Model::Tree(nodes)) => tree_flat_count(nodes),
                _ => 0,
            })
        } else {
            let items = count.min(i32::MAX as usize) as i32;
            groups.as_ref().map_or(items, |(counts, _)| counts.iter().sum())
        };
        let count = groups.as_ref().map_or(total, |(counts, _)| total + counts.len() as i32);
        if count <= 0 {
            self.arena.set(id, sys::XTK_PROP_REALIZED_FIRST, Val::I32(0));
            return;
        }
        let (first, last, lanes) = window.unwrap_or_else(|| {
            let buf = self.arena.buf.borrow();
            let rows = (prop_f32(&buf, id, sys::XTK_PROP_HEIGHT, 600.0)
                / prop_f32(&buf, id, sys::XTK_PROP_ITEM_HEIGHT, 40.0))
            .ceil() as i32;
            (0, rows + 3, 1)
        });
        let (first, last) = clamp_window(first, last, if groups.is_some() { 1 } else { lanes }, count);
        self.arena.set(id, sys::XTK_PROP_REALIZED_FIRST, Val::I32(first.max(0)));
        let item = self.arena.item_fn(idx);
        let span = (last - first + 1).max(1) as usize;
        let row_ty = if is_tree {
            unsafe { sys::flux_controls_use(&raw const sys::flux_ctrl_treeitem) };
            sys::XTK_CTRL_TREEITEM
        } else {
            unsafe { sys::flux_controls_use(&raw const sys::flux_ctrl_listitem) };
            sys::XTK_CTRL_LISTITEM
        };
        let Some((counts, header_idx)) = groups else {
            for i in first.max(0)..=last {
                self.realize_item(id, row_ty, &item, i, i, span);
            }
            return;
        };
        let header = self.arena.item_fn(header_idx);
        let (group, at) = group_row(&counts, first.max(0));
        if at >= 0 {
            self.realize_header(id, &header, group as usize);
        }
        for i in first.max(0)..=last {
            let (group, at) = group_row(&counts, i);
            if at < 0 {
                self.realize_header(id, &header, group as usize);
            } else {
                self.realize_item(id, row_ty, &item, i, at, span);
            }
        }
    }

    fn hooks(&self, id: u32) -> (Vec<(u32, Erased)>, Vec<u32>) {
        let buf = self.arena.buf.borrow();
        let d = &buf.els[id as usize];
        let hooks: Vec<(u32, Erased)> = walk(&buf.hooks, d.hooks).cloned().collect();
        let mut wanted: Vec<u32> = hooks.iter().map(|(e, _)| *e).collect();
        if d.items.is_some() {
            wanted.push(sys::XTK_EVENT_REALIZE);
        }
        (hooks, wanted)
    }

    fn subscribe(&mut self, target: sys::XtkNodeRef, event: u32, state: &Rc<NodeState<A>>) -> Sub {
        let arg = Rc::as_ptr(state) as *mut c_void;
        let phases = if event == sys::XTK_EVENT_KEY_DOWN || event == sys::XTK_EVENT_KEY_UP {
            sys::XTK_EVENT_PHASE_MASK_TARGET | sys::XTK_EVENT_PHASE_MASK_BUBBLE
        } else {
            sys::XTK_EVENT_PHASE_MASK_TARGET
        };
        let token = unsafe { sys::xtk_txn_on(self.txn, target, event, phases, Some(trampoline::<A>), arg) };
        assert_ne!(token, u32::MAX, "subscribe event {event} on control");
        Sub::Pending(token)
    }

    fn insert(
        &mut self,
        id: u32,
        ty: u32,
        parent: sys::XtkNodeRef,
        before: sys::XtkNodeRef,
    ) -> (u32, Vec<(u32, Value)>) {
        let arena = self.arena;
        let buf = arena.buf.borrow();
        let props = buf.els[id as usize].props;
        self.patches.clear();
        let mut owned = Vec::new();
        for (pid, v) in walk(&buf.props, props) {
            self.patches.push(sys::XtkPropPatch { id: *pid, value: ffi::val(*v, &buf), change: ZERO_STAMP });
            owned.push((*pid, ffi::owned(*v, &buf)));
        }
        let local = unsafe {
            sys::xtk_txn_create(self.txn, ty, parent, before, self.patches.as_ptr(), self.patches.len() as u32)
        };
        assert_ne!(local, u32::MAX, "create control type {ty}");
        (local, owned)
    }

    fn create(
        &mut self,
        id: u32,
        parent: sys::XtkNodeRef,
        before: sys::XtkNodeRef,
        memo: Option<(u64, u64)>,
    ) -> Node<A> {
        self.realize(id, None);
        let (ty, key, focus, model) = self.arena.with(id, |d| (d.ty, d.key, d.focus, d.model.take().map(|m| *m)));
        let (local, props) = self.insert(id, ty, parent, before);
        let me = ffi::local(local);
        if let Some(m) = &model {
            assert!(unsafe { apply_model(self.txn, me, m) }, "set items on control type {ty}");
        }
        if focus.is_some() {
            self.focus = Some(me);
        }
        let (hooks, wanted) = self.hooks(id);
        let state = Rc::new(NodeState {
            ty,
            shared: Cell::new(self.shared),
            handlers: RefCell::new(hooks),
            window: Cell::new(None),
            echo: Cell::new(ZERO_STAMP),
            user_events: Cell::new(0),
            stale: Cell::new(false),
            owner: self.owner.clone(),
        });
        let subs = wanted.into_iter().map(|e| (e, self.subscribe(me, e, &state))).collect();
        let saved = self.owner.clone();
        if memo.is_some() {
            self.owner = Some(Rc::downgrade(&state));
        }
        let ids = self.kid_ids(id);
        let kids = ids.iter().map(|&k| self.place(None, k, me, ffi::none()).0).collect();
        self.recycle(ids);
        self.owner = saved;
        Node { ctrl: 0, local: Some(local), ty, key, props, state, subs, kids, memo, model, focus }
    }

    fn recycle(&mut self, mut ids: Vec<u32>) {
        ids.clear();
        self.pool.push(ids);
    }

    fn forced(node: &Node<A>) -> Vec<u32> {
        let mask = node.state.user_events.replace(0);
        let mut ids = Vec::new();
        for event in 1..sys::XTK_EVENT_STANDARD_COUNT {
            if event >= 64 || mask & (1u64 << event) == 0 {
                continue;
            }
            let mut out = [0u32; sys::XTK_MIRROR_MAX as usize];
            let n = unsafe { sys::xtk_catalog_mirrors(node.ty, event, out.as_mut_ptr()) };
            ids.extend_from_slice(&out[..n as usize]);
        }
        ids
    }

    fn diff_props(&mut self, node: &Node<A>, id: u32) -> bool {
        let echo = node.state.echo.get();
        let forced = Self::forced(node);
        let arena = self.arena;
        let buf = arena.buf.borrow();
        let props = buf.els[id as usize].props;
        let mut changed = false;
        let mut count = 0;
        for (pid, v) in walk(&buf.props, props) {
            count += 1;
            let same = node.props.iter().find(|(p, _)| p == pid).is_some_and(|(_, old)| ffi::same(old, *v, &buf));
            changed |= !same;
            if same && !forced.contains(pid) {
                continue;
            }
            self.set(node.ctrl, *pid, ffi::val(*v, &buf), echo);
        }
        for (pid, old) in &node.props {
            if walk(&buf.props, props).all(|(p, _)| p != pid) {
                self.set(node.ctrl, *pid, ffi::value(&old.reset(*pid, node.ty)), ZERO_STAMP);
                changed = true;
            }
        }
        changed || count != node.props.len()
    }

    fn store_props(&self, old: &mut [(u32, Value)], id: u32) -> Vec<(u32, Value)> {
        let buf = self.arena.buf.borrow();
        let mut next = Vec::new();
        for (pid, v) in walk(&buf.props, buf.els[id as usize].props) {
            let reused = old
                .iter_mut()
                .find(|(p, o)| p == pid && ffi::same(o, *v, &buf))
                .map(|(_, o)| core::mem::replace(o, Value::Bool(false)));
            next.push((*pid, reused.unwrap_or_else(|| ffi::owned(*v, &buf))));
        }
        next
    }

    fn set(&mut self, ctrl: sys::XtkCtrl, id: u32, v: sys::XtkValue, stamp: sys::XtkChangeStamp) {
        let ok = unsafe { sys::xtk_txn_set(self.txn, ffi::existing(ctrl), id, v, stamp) };
        assert!(ok, "set property {id}");
    }

    fn diff_subs(&mut self, node: &mut Node<A>, wanted: Vec<u32>) {
        let txn = &mut *self.txn;
        let resub = self.resub;
        node.subs.retain(|(event, sub)| {
            let keep = !resub && wanted.contains(event);
            if let (false, Sub::Live(id)) = (keep, sub) {
                unsafe { sys::xtk_txn_off(txn, *id) };
            }
            keep
        });
        for event in wanted {
            if node.subs.iter().all(|(e, _)| *e != event) {
                let sub = self.subscribe(ffi::existing(node.ctrl), event, &node.state);
                node.subs.push((event, sub));
            }
        }
    }

    fn diff_model(&mut self, node: &mut Node<A>, id: u32) {
        let model = self.arena.with(id, |d| d.model.take().map(|m| *m));
        if model == node.model {
            return;
        }
        let next = model.clone().or_else(|| node.model.as_ref().map(Model::empty));
        if let Some(m) = &next {
            assert!(
                unsafe { apply_model(self.txn, ffi::existing(node.ctrl), m) },
                "set items on control type {}",
                node.ty
            );
        }
        node.model = model;
    }

    fn update(&mut self, mut node: Node<A>, id: u32, memo: Option<(u64, u64)>) -> Node<A> {
        self.realize(id, node.state.window.get());
        if memo.is_some() {
            node.state.stale.set(false);
        }
        if self.diff_props(&node, id) {
            node.props = self.store_props(&mut node.props, id);
        }
        self.diff_model(&mut node, id);
        let (key, focus) = self.arena.with(id, |d| (d.key, d.focus));
        if focus.is_some() && focus != node.focus {
            self.focus = Some(ffi::existing(node.ctrl));
        }
        let (hooks, wanted) = self.hooks(id);
        node.state.handlers.replace(hooks);
        self.diff_subs(&mut node, wanted);
        let saved = self.owner.clone();
        if memo.is_some() {
            self.owner = Some(Rc::downgrade(&node.state));
        }
        let ids = self.kid_ids(id);
        let old = core::mem::take(&mut node.kids);
        node.kids = self.kids(old, &ids, ffi::existing(node.ctrl));
        self.recycle(ids);
        self.owner = saved;
        node.key = key;
        node.focus = focus;
        node.memo = memo;
        node
    }

    fn matches(&self, old: &[Node<A>], new: &[u32]) -> Vec<Option<usize>> {
        let mut keyed: HashMap<(bool, u64, u32), usize> = HashMap::new();
        for (i, n) in old.iter().enumerate() {
            match (n.memo, n.key) {
                (Some((k, _)), _) => keyed.insert((true, k, 0), i),
                (None, Some(k)) => keyed.insert((false, k, n.ty), i),
                _ => None,
            };
        }
        let mut unkeyed = old.iter().enumerate().filter(|(_, n)| n.memo.is_none() && n.key.is_none()).map(|(i, _)| i);
        let buf = self.arena.buf.borrow();
        new.iter()
            .map(|&id| {
                let d = &buf.els[id as usize];
                match (&d.memo, d.key) {
                    (Some(m), _) => keyed.remove(&(true, m.key, 0)),
                    (None, Some(k)) => keyed.remove(&(false, k, d.ty)),
                    _ => unkeyed.next().filter(|&i| old[i].ty == d.ty),
                }
            })
            .collect()
    }

    fn adopt(
        &mut self,
        prev: Option<Node<A>>,
        id: u32,
        parent: sys::XtkNodeRef,
        before: sys::XtkNodeRef,
        memo: Option<(u64, u64)>,
    ) -> (Node<A>, bool, Option<Node<A>>) {
        let ty = self.ty(id);
        match prev {
            Some(n) if n.ty == ty => (self.update(n, id, memo), true, None),
            other => (self.create(id, parent, before, memo), false, other),
        }
    }

    fn unwrap_memo(&self, mut id: u32) -> u32 {
        while let Some(build) = self.arena.with(id, |d| d.memo.as_ref().map(|m| m.build)) {
            match self.arena.take_memo(build) {
                Some(f) => id = f(),
                None => break,
            }
        }
        id
    }

    fn place(
        &mut self,
        prev: Option<Node<A>>,
        id: u32,
        parent: sys::XtkNodeRef,
        before: sys::XtkNodeRef,
    ) -> (Node<A>, bool, Option<Node<A>>) {
        let Some((key, rev)) = self.arena.with(id, |d| d.memo.as_ref().map(|m| (m.key, m.rev))) else {
            return self.adopt(prev, id, parent, before, None);
        };
        let memo = Some((key, rev.unwrap_or_else(|| region_rev(key))));
        if let Some(n) = prev {
            if n.memo == memo && !n.state.stale.get() && !self.resub {
                return (n, true, None);
            }
            let built = self.unwrap_memo(id);
            return self.adopt(Some(n), built, parent, before, memo);
        }
        let built = self.unwrap_memo(id);
        self.adopt(None, built, parent, before, memo)
    }

    fn kids(&mut self, old: Vec<Node<A>>, new: &[u32], parent: sys::XtkNodeRef) -> Vec<Node<A>> {
        let assign = self.matches(&old, new);
        let stay = stays(&assign);
        let mut slots: Vec<Option<Node<A>>> = old.into_iter().map(Some).collect();
        let mut out = Vec::with_capacity(new.len());
        let mut next = ffi::none();
        for (i, &id) in new.iter().enumerate().rev() {
            let prev = assign[i].and_then(|oi| slots[oi].take());
            let (node, reused, leftover) = self.place(prev, id, parent, next);
            if reused && !stay[i] {
                unsafe { sys::xtk_txn_move(self.txn, parent, node.target(), next) };
            }
            if let Some(n) = leftover {
                self.discard(n);
            }
            next = node.target();
            out.push(node);
        }
        for node in slots.into_iter().flatten() {
            self.discard(node);
        }
        out.reverse();
        out
    }

    fn discard(&mut self, node: Node<A>) {
        unsafe { sys::xtk_txn_drop(self.txn, ffi::existing(node.ctrl)) };
        self.graveyard.push(node);
    }
}

fn increasing(seq: &[usize]) -> Vec<bool> {
    let mut tails: Vec<usize> = Vec::new();
    let mut prev = vec![usize::MAX; seq.len()];
    for (i, &v) in seq.iter().enumerate() {
        let pos = tails.partition_point(|&t| seq[t] < v);
        if pos > 0 {
            prev[i] = tails[pos - 1];
        }
        if pos == tails.len() {
            tails.push(i);
        } else {
            tails[pos] = i;
        }
    }
    let mut keep = vec![false; seq.len()];
    let mut cur = tails.last().copied().unwrap_or(usize::MAX);
    while cur != usize::MAX {
        keep[cur] = true;
        cur = prev[cur];
    }
    keep
}

fn stays(assign: &[Option<usize>]) -> Vec<bool> {
    let matched: Vec<usize> = (0..assign.len()).filter(|&i| assign[i].is_some()).collect();
    let seq: Vec<usize> = matched.iter().filter_map(|&i| assign[i]).collect();
    let mut out = vec![false; assign.len()];
    for (k, keep) in increasing(&seq).into_iter().enumerate() {
        out[matched[k]] = keep;
    }
    out
}

fn resolve<A: App>(node: &mut Node<A>, result: &sys::XtkBatchResult) {
    if let Some(local) = node.local.take() {
        node.ctrl = unsafe { (*result.controls.add(local as usize)).control };
    }
    for (_, sub) in node.subs.iter_mut() {
        if let Sub::Pending(token) = *sub {
            *sub = Sub::Live(unsafe { (*result.subscriptions.add(token as usize)).id });
        }
    }
    for kid in node.kids.iter_mut() {
        resolve(kid, result);
    }
}

fn root_lift<M: 'static>() -> Lift<M> {
    Rc::new(|m: M| Box::new(m) as Box<dyn Any>)
}

struct Runtime<A: App> {
    app: *mut A,
    shared: Box<Shared<A>>,
    scene: sys::XtkScene,
    root: sys::XtkCtrl,
    tree: Option<Node<A>>,
    resub: bool,
    buffers: Buffers,
}

impl<A: App> Runtime<A> {
    fn drain(&mut self) -> bool {
        let mut any = false;
        loop {
            let msg = self.shared.queue.borrow_mut().pop_front();
            let Some(msg) = msg else { return any };
            unsafe { (*self.app).update(msg) };
            any = true;
        }
    }

    fn focus_after(&self, target: Option<sys::XtkNodeRef>, result: &sys::XtkBatchResult) {
        let Some(target) = target else { return };
        let ctrl = unsafe {
            if target.kind == sys::XTK_REF_LOCAL {
                (*result.controls.add(target.u.local as usize)).control
            } else {
                target.u.existing
            }
        };
        let app = self.shared.app.get();
        if !app.is_null() {
            unsafe { sys::flux_app_setfocus(app, ctrl) };
        }
    }

    fn frame(&mut self) {
        let drained = self.drain();
        let invalid = INVALID.swap(false, Ordering::AcqRel);
        let dirty = self.shared.dirty.replace(false);
        if !drained && !dirty && !invalid && self.tree.is_some() {
            return;
        }
        let arena = Arena::new(core::mem::take(&mut self.buffers));
        let app = unsafe { &*self.app };
        let top = app.view(&Ui::new(&arena, root_lift::<A::Msg>())).into().id;
        let mut txn = sys::XtkTxn { scene: null_mut(), batch: null_mut(), borrowed: false };
        assert!(unsafe { sys::xtk_txn_begin(&mut self.scene, &mut txn) }, "begin transaction");
        let old = self.tree.take().map(|n| vec![n]).unwrap_or_default();
        let mut recon = Recon {
            arena: &arena,
            txn: &mut txn,
            shared: &*self.shared,
            graveyard: Vec::new(),
            resub: self.resub,
            owner: None,
            focus: None,
            pool: Vec::new(),
            patches: Vec::new(),
        };
        let mut next = recon.kids(old, &[top], ffi::existing(self.root));
        let (graveyard, focus) = (core::mem::take(&mut recon.graveyard), recon.focus);
        drop(recon);
        let mut diag = sys::XtkBatchDiag { error: 0, failed_op: 0, stage: 0 };
        let result = unsafe { sys::xtk_txn_commit(&mut txn, &mut diag) };
        assert!(!result.is_null(), "commit failed: stage {} error {} op {}", diag.stage, diag.error, diag.failed_op);
        let mut node = next.pop().expect("view produced a root");
        resolve(&mut node, unsafe { &*result });
        self.focus_after(focus, unsafe { &*result });
        unsafe { sys::xtk_batchresult_destroy(result) };
        self.tree = Some(node);
        self.resub = false;
        drop(graveyard);
        let mut buffers = arena.into_buffers();
        buffers.clear();
        self.buffers = buffers;
    }

    fn new(app: *mut A, flux: *mut sys::FluxApp, host: *mut sys::XtkHost) -> Box<Self> {
        let shared =
            Box::new(Shared { queue: RefCell::new(VecDeque::new()), app: Cell::new(flux), dirty: Cell::new(true) });
        let scene = unsafe { sys::xtk_scene_fromhost(host) };
        APP.store(flux, Ordering::Release);
        let mut rt =
            Box::new(Runtime { app, shared, scene, root: 0, tree: None, resub: false, buffers: Buffers::default() });
        rt.root = unsafe { sys::xtk_scene_root(&rt.scene) };
        rt
    }

    fn drop_tree(&mut self, tree: &Node<A>) {
        let mut txn = sys::XtkTxn { scene: null_mut(), batch: null_mut(), borrowed: false };
        if !unsafe { sys::xtk_txn_begin(&mut self.scene, &mut txn) } {
            return;
        }
        let result = unsafe {
            if !sys::xtk_txn_drop(&mut txn, ffi::existing(tree.ctrl)) {
                sys::xtk_txn_abort(&mut txn);
                return;
            }
            sys::xtk_txn_commit(&mut txn, null_mut())
        };
        if result.is_null() {
            unsafe { sys::xtk_txn_abort(&mut txn) };
        } else {
            unsafe { sys::xtk_batchresult_destroy(result) };
        }
    }
}

fn adopt<A: App>(node: &mut Node<A>, shared: *const Shared<A>) {
    node.state.shared.set(shared);
    node.state.stale.set(true);
    core::mem::forget(node.state.handlers.take());
    for kid in node.kids.iter_mut() {
        adopt(kid, shared);
    }
}

pub(crate) fn preflight<A: App>(app: &A) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let arena = Arena::new(Buffers::default());
        let _ = app.view(&Ui::new(&arena, root_lift::<A::Msg>())).into().id;
    }))
    .is_ok()
}

pub(crate) unsafe fn hot_drain<A: App>(state: &mut HostState) {
    let rt = unsafe { &mut *(state.rt as *mut Runtime<A>) };
    rt.drain();
}

pub(crate) unsafe fn hot_attach<A: App>(state: &mut HostState) {
    let mut rt = Runtime::<A>::new(state.model as *mut A, state.flux, state.host);
    if !state.tree.is_null() {
        let mut tree = *unsafe { Box::from_raw(state.tree as *mut Node<A>) };
        adopt(&mut tree, &*rt.shared);
        rt.tree = Some(tree);
        rt.resub = true;
        state.tree = null_mut();
    }
    if state.running {
        rt.frame();
    } else {
        rt.shared.wake();
    }
    state.rt = Box::into_raw(rt) as *mut c_void;
}

pub(crate) unsafe fn hot_detach<A: App>(state: &mut HostState, keep: bool) {
    let mut rt = unsafe { Box::from_raw(state.rt as *mut Runtime<A>) };
    state.rt = null_mut();
    rt.drain();
    let Some(tree) = rt.tree.take() else { return };
    if keep {
        state.tree = Box::into_raw(Box::new(tree)) as *mut c_void;
    } else {
        rt.drop_tree(&tree);
    }
}

pub(crate) unsafe fn hot_frame<A: App>(state: &mut HostState) {
    let rt = unsafe { &mut *(state.rt as *mut Runtime<A>) };
    rt.frame();
}

unsafe extern "C" fn frame<A: App>(ctx: *mut c_void) {
    let rt = unsafe { &mut *(ctx as *mut Runtime<A>) };
    rt.frame();
}

pub(crate) fn app_cfg(window: &Window<'_>, title: &[u16]) -> sys::FluxAppCfg {
    sys::FluxAppCfg {
        title: title.as_ptr(),
        width: window.width,
        height: window.height,
        theme: match window.theme {
            Theme::System => sys::FLUX_THEME_SYSTEM,
            Theme::Light => sys::FLUX_THEME_LIGHT,
            Theme::Dark => sys::FLUX_THEME_DARK,
        },
        backdrop: match window.backdrop {
            Backdrop::None => sys::FLUX_BACKDROP_NONE,
            Backdrop::Mica => sys::FLUX_BACKDROP_MICA,
            Backdrop::MicaAlt => sys::FLUX_BACKDROP_MICA_ALT,
            Backdrop::Acrylic => sys::FLUX_BACKDROP_ACRYLIC,
        },
        on_start: None,
        on_stop: None,
        user: null_mut(),
    }
}

pub(crate) fn run<A: App>(window: Window<'_>, app: A) -> i32 {
    let title: Vec<u16> = window.title.encode_utf16().chain(Some(0)).collect();
    let cfg = app_cfg(&window, &title);
    let flux = unsafe { sys::flux_app_create(&cfg) };
    if flux.is_null() {
        return 1;
    }
    let host = unsafe { sys::flux_app_attachhost(flux) };
    if host.is_null() {
        unsafe { sys::flux_app_destroy(flux) };
        return 1;
    }
    let model = Box::into_raw(Box::new(app));
    let mut rt = Runtime::new(model, flux, host);
    let ctx = &mut *rt as *mut Runtime<A> as *mut c_void;
    let code = unsafe {
        sys::flux_app_onframe(flux, Some(frame::<A>), ctx);
        sys::flux_app_redraw(flux);
        let code = sys::flux_app_run(flux);
        sys::flux_app_onframe(flux, None, null_mut());
        code
    };
    rt.shared.app.set(null_mut());
    APP.store(null_mut(), Ordering::Release);
    unsafe {
        sys::flux_host_destroy(host);
        sys::flux_app_destroy(flux);
    }
    drop(rt);
    drop(unsafe { Box::from_raw(model) });
    code
}
