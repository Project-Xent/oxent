use crate::{KeyEvent, ScrollPos, TreeNode, Value};
use core::any::Any;
use core::cell::RefCell;
use core::hash::{Hash, Hasher};
use core::marker::PhantomData;
use oxent_sys as sys;
use std::collections::hash_map::DefaultHasher;
use std::rc::Rc;

pub(crate) type Erased = Rc<dyn Fn(&sys::XtkEventPayload) -> Option<(Box<dyn Any>, u32)>>;
pub(crate) type Lift<M> = Rc<dyn Fn(M) -> Box<dyn Any>>;
pub(crate) type ItemFn<'ui> = Rc<dyn Fn(usize) -> u32 + 'ui>;
type MemoFn<'ui> = Box<dyn FnOnce() -> u32 + 'ui>;

pub(crate) const NIL: u32 = u32::MAX;

#[derive(Clone, Copy)]
pub(crate) enum Val {
    Bool(bool),
    I32(i32),
    F32(f32),
    F64(f64),
    Enum(u32),
    Color(u32),
    Str(u32, u32),
    Resource(u64),
    Bytes(u32, u32),
}

#[derive(Clone, PartialEq)]
pub(crate) enum Model {
    Strings(Vec<String>),
    Tabs(Vec<(Option<String>, String)>),
    Selector(Vec<(Option<String>, String, bool)>),
    Nav(Vec<(u32, Option<String>, Option<String>)>, u8, Option<String>),
    Tree(Vec<TreeNode>),
}

impl Model {
    pub(crate) fn empty(&self) -> Model {
        match self {
            Model::Strings(_) => Model::Strings(Vec::new()),
            Model::Tabs(_) => Model::Tabs(Vec::new()),
            Model::Selector(_) => Model::Selector(Vec::new()),
            Model::Nav(..) => Model::Nav(Vec::new(), 0, None),
            Model::Tree(_) => Model::Tree(Vec::new()),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Ends {
    pub head: u32,
    pub tail: u32,
}

const EMPTY: Ends = Ends { head: NIL, tail: NIL };

pub(crate) struct Link<T> {
    pub item: T,
    pub next: u32,
}

pub(crate) struct Memo {
    pub key: u64,
    pub rev: Option<u64>,
    pub build: u32,
}

pub(crate) struct ElData {
    pub ty: u32,
    pub key: Option<u64>,
    pub props: Ends,
    pub kids: Ends,
    pub hooks: Ends,
    pub items: Option<(usize, u32)>,
    pub groups: Option<(Vec<i32>, u32)>,
    pub memo: Option<Memo>,
    pub model: Option<Box<Model>>,
    pub focus: Option<u64>,
}

#[derive(Default)]
pub(crate) struct Buffers {
    pub els: Vec<ElData>,
    pub props: Vec<Link<(u32, Val)>>,
    pub kids: Vec<Link<u32>>,
    pub hooks: Vec<Link<(u32, Erased)>>,
    pub text: String,
    pub bytes: Vec<u8>,
}

impl Buffers {
    pub(crate) fn clear(&mut self) {
        self.els.clear();
        self.props.clear();
        self.kids.clear();
        self.hooks.clear();
        self.text.clear();
        self.bytes.clear();
    }

    pub(crate) fn bytes(&self, start: u32, len: u32) -> &[u8] {
        &self.bytes[start as usize..(start + len) as usize]
    }

    pub(crate) fn str(&self, start: u32, len: u32) -> &str {
        &self.text[start as usize..(start + len) as usize]
    }
}

pub(crate) fn walk<T>(list: &[Link<T>], ends: Ends) -> impl Iterator<Item = &T> {
    let mut at = ends.head;
    core::iter::from_fn(move || {
        if at == NIL {
            return None;
        }
        let link = &list[at as usize];
        at = link.next;
        Some(&link.item)
    })
}

fn append<T>(list: &mut Vec<Link<T>>, ends: &mut Ends, item: T) {
    let at = list.len() as u32;
    list.push(Link { item, next: NIL });
    if ends.head == NIL {
        ends.head = at;
    } else {
        list[ends.tail as usize].next = at;
    }
    ends.tail = at;
}

pub(crate) struct Arena<'ui> {
    pub buf: RefCell<Buffers>,
    pub items: RefCell<Vec<ItemFn<'ui>>>,
    pub memos: RefCell<Vec<Option<MemoFn<'ui>>>>,
}

impl<'ui> Arena<'ui> {
    pub(crate) fn new(buf: Buffers) -> Self {
        Arena { buf: RefCell::new(buf), items: RefCell::new(Vec::new()), memos: RefCell::new(Vec::new()) }
    }

    pub(crate) fn push(&self, ty: u32) -> u32 {
        let mut buf = self.buf.borrow_mut();
        buf.els.push(ElData {
            ty,
            key: None,
            props: EMPTY,
            kids: EMPTY,
            hooks: EMPTY,
            items: None,
            groups: None,
            memo: None,
            model: None,
            focus: None,
        });
        (buf.els.len() - 1) as u32
    }

    pub(crate) fn set(&self, el: u32, id: u32, v: Val) {
        let mut guard = self.buf.borrow_mut();
        let buf = &mut *guard;
        let mut at = buf.els[el as usize].props.head;
        while at != NIL {
            let link = &mut buf.props[at as usize];
            if link.item.0 == id {
                link.item.1 = v;
                return;
            }
            at = link.next;
        }
        append(&mut buf.props, &mut buf.els[el as usize].props, (id, v));
    }

    pub(crate) fn set_str(&self, el: u32, id: u32, s: &str) {
        let start = {
            let mut buf = self.buf.borrow_mut();
            let start = buf.text.len() as u32;
            buf.text.push_str(s);
            start
        };
        self.set(el, id, Val::Str(start, s.len() as u32));
    }

    pub(crate) fn set_bytes(&self, el: u32, id: u32, b: &[u8]) {
        let start = {
            let mut buf = self.buf.borrow_mut();
            let start = buf.bytes.len() as u32;
            buf.bytes.extend_from_slice(b);
            start
        };
        self.set(el, id, Val::Bytes(start, b.len() as u32));
    }

    pub(crate) fn hook(&self, el: u32, event: u32, h: Erased) {
        let mut guard = self.buf.borrow_mut();
        let buf = &mut *guard;
        let mut at = buf.els[el as usize].hooks.head;
        while at != NIL {
            let link = &mut buf.hooks[at as usize];
            if link.item.0 == event {
                link.item.1 = h;
                return;
            }
            at = link.next;
        }
        append(&mut buf.hooks, &mut buf.els[el as usize].hooks, (event, h));
    }

    pub(crate) fn kid(&self, el: u32, kid: u32) {
        let mut guard = self.buf.borrow_mut();
        let buf = &mut *guard;
        append(&mut buf.kids, &mut buf.els[el as usize].kids, kid);
    }

    pub(crate) fn with<R>(&self, el: u32, f: impl FnOnce(&mut ElData) -> R) -> R {
        f(&mut self.buf.borrow_mut().els[el as usize])
    }

    pub(crate) fn item_fn(&self, idx: u32) -> ItemFn<'ui> {
        self.items.borrow()[idx as usize].clone()
    }

    pub(crate) fn take_memo(&self, idx: u32) -> Option<MemoFn<'ui>> {
        self.memos.borrow_mut()[idx as usize].take()
    }

    pub(crate) fn into_buffers(self) -> Buffers {
        self.buf.into_inner()
    }
}

pub(crate) fn hash<K: Hash>(k: K) -> u64 {
    let mut h = DefaultHasher::new();
    k.hash(&mut h);
    h.finish()
}

pub struct Ui<'ui, M: 'static> {
    pub(crate) arena: *const Arena<'ui>,
    pub(crate) lift: Lift<M>,
    _ui: PhantomData<&'ui ()>,
}

impl<'ui, M: 'static> Ui<'ui, M> {
    pub(crate) fn new(arena: *const Arena<'ui>, lift: Lift<M>) -> Self {
        Ui { arena, lift, _ui: PhantomData }
    }

    fn arena(&self) -> &Arena<'ui> {
        unsafe { &*self.arena }
    }

    fn wrap<S: 'static>(&self, id: u32, lift: Lift<S>) -> El<'ui, S> {
        El { arena: self.arena, lift, id, _ui: PhantomData }
    }

    pub(crate) fn el(&self, ty: u32, module: *const sys::FluxControlModule) -> El<'ui, M> {
        unsafe { sys::flux_controls_use(module) };
        self.wrap(self.arena().push(ty), self.lift.clone())
    }

    pub fn map<S: 'static>(
        &self,
        f: impl Fn(S) -> M + 'static,
        build: impl FnOnce(&Ui<'ui, S>) -> El<'ui, S>,
    ) -> El<'ui, M> {
        let lift = self.lift.clone();
        let sub = Ui::new(self.arena, Rc::new(move |s: S| lift(f(s))) as Lift<S>);
        let id = build(&sub).id;
        self.wrap(id, self.lift.clone())
    }

    pub fn memo<K: Hash, R: Hash>(
        &self,
        key: K,
        revision: R,
        build: impl FnOnce(&Ui<'ui, M>) -> El<'ui, M> + 'ui,
    ) -> El<'ui, M> {
        self.lazy(hash(key), Some(hash(revision)), build)
    }

    pub fn region<K: Hash>(&self, key: K, build: impl FnOnce(&Ui<'ui, M>) -> El<'ui, M> + 'ui) -> El<'ui, M> {
        self.lazy(hash(key), None, build)
    }

    fn lazy(&self, key: u64, rev: Option<u64>, build: impl FnOnce(&Ui<'ui, M>) -> El<'ui, M> + 'ui) -> El<'ui, M> {
        let ui = Ui::new(self.arena, self.lift.clone());
        let idx = {
            let mut memos = self.arena().memos.borrow_mut();
            memos.push(Some(Box::new(move || build(&ui).id)));
            (memos.len() - 1) as u32
        };
        let id = self.arena().push(0);
        self.arena().with(id, |d| d.memo = Some(Memo { key, rev, build: idx }));
        self.wrap(id, self.lift.clone())
    }
}

pub struct El<'ui, M: 'static> {
    pub(crate) arena: *const Arena<'ui>,
    pub(crate) lift: Lift<M>,
    pub(crate) id: u32,
    _ui: PhantomData<&'ui ()>,
}

impl<M: 'static> Clone for El<'_, M> {
    fn clone(&self) -> Self {
        El { arena: self.arena, lift: self.lift.clone(), id: self.id, _ui: PhantomData }
    }
}

impl<'ui, M: 'static> El<'ui, M> {
    fn arena(&self) -> &Arena<'ui> {
        unsafe { &*self.arena }
    }

    pub(crate) fn fresh(&self, ty: u32, module: *const sys::FluxControlModule) -> El<'ui, M> {
        unsafe { sys::flux_controls_use(module) };
        El { arena: self.arena, lift: self.lift.clone(), id: self.arena().push(ty), _ui: PhantomData }
    }

    pub(crate) fn prop(&self, id: u32, v: Val) {
        self.arena().set(self.id, id, v);
    }

    pub(crate) fn text(&self, id: u32, s: &str) {
        self.arena().set_str(self.id, id, s);
    }

    pub(crate) fn on(&self, event: u32, f: impl Fn(&sys::XtkEventPayload) -> M + 'static) {
        let lift = self.lift.clone();
        self.arena().hook(self.id, event, Rc::new(move |p| Some((lift(f(p)), sys::XTK_EVENT_HANDLED))));
    }

    pub(crate) fn on_key(&self, event: u32, f: impl Fn(KeyEvent) -> Option<M> + 'static) {
        let lift = self.lift.clone();
        self.arena().hook(
            self.id,
            event,
            Rc::new(move |p| {
                let k = unsafe { p.u.key };
                f(KeyEvent::from_raw(k.code, k.mods)).map(|m| {
                    (lift(m), sys::XTK_EVENT_HANDLED | sys::XTK_EVENT_PREVENT_DEFAULT | sys::XTK_EVENT_STOP_PROPAGATION)
                })
            }),
        );
    }

    pub(crate) fn on_value(&self, event: u32, msg: M)
    where
        M: Clone,
    {
        self.on(event, move |_| msg.clone());
    }

    pub(crate) fn key(&self, k: u64) {
        self.arena().with(self.id, |d| d.key = Some(k));
    }

    pub(crate) fn focus(&self, token: u64) {
        self.arena().with(self.id, |d| d.focus = Some(token));
    }

    pub(crate) fn model(&self, f: impl FnOnce(Option<Box<Model>>) -> Model) {
        self.arena().with(self.id, |d| d.model = Some(Box::new(f(d.model.take()))));
    }

    pub(crate) fn a11y(&self, a: A11y) {
        for (id, v) in a.fields {
            match v {
                Value::Str(s) => self.text(id, &s),
                Value::Bool(b) => self.prop(id, Val::Bool(b)),
                Value::I32(i) => self.prop(id, Val::I32(i)),
                Value::F32(f) => self.prop(id, Val::F32(f)),
                Value::F64(f) => self.prop(id, Val::F64(f)),
                Value::Enum(e) => self.prop(id, Val::Enum(e)),
                Value::Color(c) => self.prop(id, Val::Color(c)),
                Value::Resource(r) => self.prop(id, Val::Resource(r)),
                Value::Bytes(b) => self.arena().set_bytes(self.id, id, &b),
            }
        }
    }

    pub(crate) fn groups(&self, counts: &[i32], header: impl Fn(&Ui<'ui, M>, usize) -> El<'ui, M> + 'ui) {
        let counts: Vec<i32> = counts.iter().map(|n| (*n).max(0)).collect();
        let raw: Vec<u8> = counts.iter().flat_map(|n| n.to_le_bytes()).collect();
        self.arena().set_bytes(self.id, sys::XTK_PROP_GROUPS, &raw);
        let ui = Ui::new(self.arena, self.lift.clone());
        let idx = {
            let mut items = self.arena().items.borrow_mut();
            items.push(Rc::new(move |g| header(&ui, g).id));
            (items.len() - 1) as u32
        };
        self.arena().with(self.id, |d| d.groups = Some((counts, idx)));
    }

    pub(crate) fn items(&self, count: usize, item: impl Fn(&Ui<'ui, M>, usize) -> El<'ui, M> + 'ui) {
        self.prop(sys::XTK_PROP_ITEM_COUNT, Val::I32(count.min(i32::MAX as usize) as i32));
        let ui = Ui::new(self.arena, self.lift.clone());
        let idx = {
            let mut items = self.arena().items.borrow_mut();
            items.push(Rc::new(move |i| item(&ui, i).id));
            (items.len() - 1) as u32
        };
        self.arena().with(self.id, |d| d.items = Some((count, idx)));
    }

    pub(crate) fn kid(&self, kid: u32) {
        self.arena().kid(self.id, kid);
    }
}

pub trait Kids<'ui, M: 'static> {
    fn attach(self, parent: &El<'ui, M>);
}

impl<'ui, M: 'static> Kids<'ui, M> for El<'ui, M> {
    fn attach(self, parent: &El<'ui, M>) {
        parent.kid(self.id);
    }
}

impl<'ui, M: 'static, K: Kids<'ui, M>> Kids<'ui, M> for Option<K> {
    fn attach(self, parent: &El<'ui, M>) {
        if let Some(k) = self {
            k.attach(parent);
        }
    }
}

impl<'ui, M: 'static, K: Kids<'ui, M>> Kids<'ui, M> for Vec<K> {
    fn attach(self, parent: &El<'ui, M>) {
        for k in self {
            k.attach(parent);
        }
    }
}

impl<'ui, M: 'static, K: Kids<'ui, M>, const N: usize> Kids<'ui, M> for [K; N] {
    fn attach(self, parent: &El<'ui, M>) {
        for k in self {
            k.attach(parent);
        }
    }
}

macro_rules! tuple_kids {
    ($($t:ident),+) => {
        impl<'ui, M: 'static, $($t: Kids<'ui, M>),+> Kids<'ui, M> for ($($t,)+) {
            #[allow(non_snake_case)]
            fn attach(self, parent: &El<'ui, M>) {
                let ($($t,)+) = self;
                $($t.attach(parent);)+
            }
        }
    };
}

tuple_kids!(A);
tuple_kids!(A, B);
tuple_kids!(A, B, C);
tuple_kids!(A, B, C, D);
tuple_kids!(A, B, C, D, E);
tuple_kids!(A, B, C, D, E, F);
tuple_kids!(A, B, C, D, E, F, G);
tuple_kids!(A, B, C, D, E, F, G, H);
tuple_kids!(A, B, C, D, E, F, G, H, I);
tuple_kids!(A, B, C, D, E, F, G, H, I, J);
tuple_kids!(A, B, C, D, E, F, G, H, I, J, K);
tuple_kids!(A, B, C, D, E, F, G, H, I, J, K, L);

pub trait Num: Copy {
    fn f32(self) -> f32;
    fn f64(self) -> f64;
}

macro_rules! num {
    ($($t:ty),*) => {$(
        impl Num for $t {
            fn f32(self) -> f32 {
                self as f32
            }
            fn f64(self) -> f64 {
                self as f64
            }
        }
    )*};
}

num!(f32, f64, i8, i16, i32, i64, u8, u16, u32, u64, usize, isize);

#[derive(Default)]
pub struct A11y {
    pub(crate) fields: Vec<(u32, Value)>,
}

impl A11y {
    pub fn new() -> Self {
        A11y::default()
    }

    pub(crate) fn with(mut self, id: u32, v: Value) -> Self {
        self.fields.retain(|(i, _)| *i != id);
        self.fields.push((id, v));
        self
    }
}

pub(crate) unsafe fn text(data: *const core::ffi::c_char, len: u32) -> String {
    if data.is_null() || len == 0 {
        return String::new();
    }
    let bytes = unsafe { core::slice::from_raw_parts(data as *const u8, len as usize) };
    String::from_utf8_lossy(bytes).into_owned()
}

pub(crate) mod payload {
    use super::*;

    pub fn bool_(p: &sys::XtkEventPayload) -> bool {
        unsafe { p.u.b }
    }
    pub fn i32_(p: &sys::XtkEventPayload) -> i32 {
        unsafe { p.u.i32_ }
    }
    pub fn f32_(p: &sys::XtkEventPayload) -> f32 {
        unsafe { p.u.f32_ }
    }
    pub fn f64_(p: &sys::XtkEventPayload) -> f64 {
        unsafe { p.u.f64_ }
    }
    pub fn str_(p: &sys::XtkEventPayload) -> String {
        unsafe { text(p.u.string.data, p.u.string.len) }
    }
    pub fn query(p: &sys::XtkEventPayload) -> (String, i32) {
        unsafe { (text(p.u.query.text, p.u.query.len), p.u.query.index) }
    }
    pub fn rating(p: &sys::XtkEventPayload) -> (f64, i32) {
        unsafe { (p.u.rating.value, p.u.rating.count) }
    }
    pub fn index_bool(p: &sys::XtkEventPayload) -> (i32, bool) {
        unsafe { (p.u.index_bool.index, p.u.index_bool.value) }
    }
    pub fn move_(p: &sys::XtkEventPayload) -> (i32, i32) {
        unsafe { (p.u.move_.from, p.u.move_.to) }
    }
    pub fn range(p: &sys::XtkEventPayload) -> (f32, f32) {
        unsafe { (p.u.range.start, p.u.range.end) }
    }
    pub fn scroll(p: &sys::XtkEventPayload) -> ScrollPos {
        let s = unsafe { p.u.scroll };
        ScrollPos { x: s.x, y: s.y, max_x: s.max_x, max_y: s.max_y }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Style {
    pub bg: Option<u32>,
    pub border: Option<u32>,
    pub radius: Option<f32>,
    pub border_w: Option<f32>,
    pub opacity: Option<f32>,
    pub tx: Option<f32>,
    pub ty: Option<f32>,
    pub sx: Option<f32>,
    pub sy: Option<f32>,
    pub rot: Option<f32>,
}

pub fn styled<'ui, M: 'static>(el: impl Into<El<'ui, M>>, s: Style) -> El<'ui, M> {
    let el = el.into();
    let colors = [(sys::XTK_PROP_STYLE_BG, s.bg), (sys::XTK_PROP_STYLE_BORDER, s.border)];
    for (id, v) in colors {
        if let Some(v) = v {
            el.prop(id, Val::Color(v));
        }
    }
    let floats = [
        (sys::XTK_PROP_STYLE_RADIUS, s.radius),
        (sys::XTK_PROP_STYLE_BORDER_W, s.border_w),
        (sys::XTK_PROP_STYLE_OPACITY, s.opacity),
        (sys::XTK_PROP_STYLE_TX, s.tx),
        (sys::XTK_PROP_STYLE_TY, s.ty),
        (sys::XTK_PROP_STYLE_SX, s.sx),
        (sys::XTK_PROP_STYLE_SY, s.sy),
        (sys::XTK_PROP_STYLE_ROTATION, s.rot),
    ];
    for (id, v) in floats {
        if let Some(v) = v {
            el.prop(id, Val::F32(v));
        }
    }
    el
}

#[derive(Clone, Copy, Default)]
pub struct MotionOpts {
    pub implicit_mask: u32,
    pub opacity_dur: f32,
    pub transform_dur: f32,
    pub brush_dur: f32,
    pub enter_exit: Option<u32>,
}

fn wire(words: &[[u8; 4]]) -> Vec<u8> {
    words.iter().flatten().copied().collect()
}

pub fn motion<'ui, M: 'static>(el: impl Into<El<'ui, M>>, m: MotionOpts) -> El<'ui, M> {
    let el = el.into();
    let raw = wire(&[
        m.implicit_mask.to_le_bytes(),
        m.opacity_dur.to_le_bytes(),
        m.transform_dur.to_le_bytes(),
        m.brush_dur.to_le_bytes(),
    ]);
    el.arena().set_bytes(el.id, sys::XTK_PROP_MOTION_IMPLICIT, &raw);
    if let Some(kind) = m.enter_exit {
        el.prop(sys::XTK_PROP_MOTION_ENTER_EXIT, Val::Enum(kind));
    }
    el
}

pub fn connected<'ui, M: 'static>(el: impl Into<El<'ui, M>>, key: &str, kind: u32) -> El<'ui, M> {
    let el = el.into();
    let raw =
        wire(&[kind.to_le_bytes(), 1u32.to_le_bytes(), 0f32.to_le_bytes(), 0f32.to_le_bytes(), 0f32.to_le_bytes()]);
    el.arena().set_bytes(el.id, sys::XTK_PROP_CONNECTED_CONFIG, &raw);
    el.text(sys::XTK_PROP_CONNECTED_KEY, key);
    el
}

pub fn connected_coord<'ui, M: 'static>(el: impl Into<El<'ui, M>>, key: &str) -> El<'ui, M> {
    let el = el.into();
    el.text(sys::XTK_PROP_CONNECTED_COORD, key);
    el
}
