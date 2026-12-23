use crate::Value;
use crate::ui::{Buffers, Val};
use oxent_sys as sys;

pub(crate) fn existing(ctrl: sys::XtkCtrl) -> sys::XtkNodeRef {
    sys::XtkNodeRef { kind: sys::XTK_REF_EXISTING, u: sys::XtkNodeRef__bindgen_ty_1 { existing: ctrl } }
}

pub(crate) fn local(id: sys::XtkLocalId) -> sys::XtkNodeRef {
    sys::XtkNodeRef { kind: sys::XTK_REF_LOCAL, u: sys::XtkNodeRef__bindgen_ty_1 { local: id } }
}

pub(crate) fn none() -> sys::XtkNodeRef {
    sys::XtkNodeRef { kind: sys::XTK_REF_NONE, u: sys::XtkNodeRef__bindgen_ty_1 { existing: 0 } }
}

pub(crate) fn text(s: sys::XtkValue__bindgen_ty_1__bindgen_ty_1) -> String {
    let bytes = unsafe { std::slice::from_raw_parts(s.data.cast::<u8>(), s.len as usize) };
    String::from_utf8_lossy(bytes).into_owned()
}

fn string(s: &str) -> sys::XtkValue {
    sys::XtkValue {
        kind: sys::XTK_VALUE_STRING,
        u: sys::XtkValue__bindgen_ty_1 {
            string: sys::XtkValue__bindgen_ty_1__bindgen_ty_1 { data: s.as_ptr() as *mut _, len: s.len() as u32 },
        },
    }
}

fn bytes(b: &[u8]) -> sys::XtkValue {
    sys::XtkValue {
        kind: sys::XTK_VALUE_BYTES,
        u: sys::XtkValue__bindgen_ty_1 {
            bytes: sys::XtkValue__bindgen_ty_1__bindgen_ty_2 { data: b.as_ptr() as *mut _, len: b.len() as u32 },
        },
    }
}

fn scalar(kind: sys::XtkValueKind, u: sys::XtkValue__bindgen_ty_1) -> sys::XtkValue {
    sys::XtkValue { kind, u }
}

pub(crate) fn value(v: &Value) -> sys::XtkValue {
    use sys::XtkValue__bindgen_ty_1 as U;
    match v {
        Value::Bool(b) => scalar(sys::XTK_VALUE_BOOL, U { b: *b }),
        Value::I32(i) => scalar(sys::XTK_VALUE_I32, U { i32_: *i }),
        Value::F32(f) => scalar(sys::XTK_VALUE_F32, U { f32_: *f }),
        Value::F64(f) => scalar(sys::XTK_VALUE_F64, U { f64_: *f }),
        Value::Enum(e) => scalar(sys::XTK_VALUE_ENUM, U { u32_: *e }),
        Value::Color(c) => scalar(sys::XTK_VALUE_COLOR, U { color: sys::XtkColor { rgba: *c } }),
        Value::Resource(r) => scalar(sys::XTK_VALUE_RESOURCE, U { resource: *r }),
        Value::Str(s) => string(s),
        Value::Bytes(b) => bytes(b),
    }
}

pub(crate) fn val(v: Val, buf: &Buffers) -> sys::XtkValue {
    use sys::XtkValue__bindgen_ty_1 as U;
    match v {
        Val::Bool(b) => scalar(sys::XTK_VALUE_BOOL, U { b }),
        Val::I32(i) => scalar(sys::XTK_VALUE_I32, U { i32_: i }),
        Val::F32(f) => scalar(sys::XTK_VALUE_F32, U { f32_: f }),
        Val::F64(f) => scalar(sys::XTK_VALUE_F64, U { f64_: f }),
        Val::Enum(e) => scalar(sys::XTK_VALUE_ENUM, U { u32_: e }),
        Val::Color(c) => scalar(sys::XTK_VALUE_COLOR, U { color: sys::XtkColor { rgba: c } }),
        Val::Resource(r) => scalar(sys::XTK_VALUE_RESOURCE, U { resource: r }),
        Val::Str(start, len) => string(buf.str(start, len)),
        Val::Bytes(start, len) => bytes(buf.bytes(start, len)),
    }
}

pub(crate) fn owned(v: Val, buf: &Buffers) -> Value {
    match v {
        Val::Bool(b) => Value::Bool(b),
        Val::I32(i) => Value::I32(i),
        Val::F32(f) => Value::F32(f),
        Val::F64(f) => Value::F64(f),
        Val::Enum(e) => Value::Enum(e),
        Val::Color(c) => Value::Color(c),
        Val::Resource(r) => Value::Resource(r),
        Val::Str(start, len) => Value::Str(buf.str(start, len).to_owned()),
        Val::Bytes(start, len) => Value::Bytes(buf.bytes(start, len).to_vec()),
    }
}

pub(crate) fn same(old: &Value, v: Val, buf: &Buffers) -> bool {
    match (old, v) {
        (Value::F32(a), Val::F32(b)) => a.to_bits() == b.to_bits(),
        (Value::F64(a), Val::F64(b)) => a.to_bits() == b.to_bits(),
        (Value::Bool(a), Val::Bool(b)) => *a == b,
        (Value::I32(a), Val::I32(b)) => *a == b,
        (Value::Enum(a), Val::Enum(b)) | (Value::Color(a), Val::Color(b)) => *a == b,
        (Value::Resource(a), Val::Resource(b)) => *a == b,
        (Value::Str(a), Val::Str(start, len)) => a == buf.str(start, len),
        (Value::Bytes(a), Val::Bytes(start, len)) => a == buf.bytes(start, len),
        _ => false,
    }
}
