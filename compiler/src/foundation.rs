use crate::hir::{FoundationType, Type};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Module {
    Core,
    Debug,
    Memory,
    Strings,
    Proof,
    Bits,
    Tasks,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CallMode {
    Shared,
    Exclusive,
    Once,
}

impl CallMode {
    pub(crate) fn resolve(module: Module, member: &str) -> Option<Self> {
        match (module, member) {
            (Module::Core, "Call") => Some(Self::Shared),
            (Module::Core, "CallMut") => Some(Self::Exclusive),
            (Module::Core, "CallOnce") => Some(Self::Once),
            _ => None,
        }
    }

    pub(crate) fn allows(self, required: Self) -> bool {
        self == Self::Shared || self == required || required == Self::Once
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Shared => "core.Call",
            Self::Exclusive => "core.CallMut",
            Self::Once => "core.CallOnce",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Call {
    pub(crate) mode: CallMode,
    pub(crate) params: Vec<Type>,
    pub(crate) result: Type,
}

impl Call {
    pub(crate) fn matches(&self, params: &[Type], result: &Type) -> bool {
        self.params == params && self.result == *result
    }

    pub(crate) fn implies(&self, required: &Self) -> bool {
        self.mode.allows(required.mode) && self.matches(&required.params, &required.result)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Capability {
    Copy,
    Send,
    Sync,
    Pure,
    Call(Arc<Call>),
}

impl Capability {
    pub(crate) fn resolve(module: Module, member: &str) -> Option<Self> {
        match (module, member) {
            (Module::Memory, "Copy") => Some(Self::Copy),
            (Module::Tasks, "Send") => Some(Self::Send),
            (Module::Tasks, "Sync") => Some(Self::Sync),
            (Module::Core, "Pure") => Some(Self::Pure),
            _ => None,
        }
    }

    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Copy => "memory.Copy",
            Self::Send => "tasks.Send",
            Self::Sync => "tasks.Sync",
            Self::Pure => "core.Pure",
            Self::Call(call) => call.mode.name(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BitOp {
    And,
    Or,
    Xor,
    Not,
    Shl,
    Shr,
}

impl BitOp {
    pub(crate) fn arity(self) -> usize {
        if self == Self::Not { 1 } else { 2 }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::And => "bits.and",
            Self::Or => "bits.or",
            Self::Xor => "bits.xor",
            Self::Not => "bits.not",
            Self::Shl => "bits.shl",
            Self::Shr => "bits.shr",
        }
    }

    pub(crate) fn operator(self) -> &'static str {
        match self {
            Self::And => "&",
            Self::Or => "|",
            Self::Xor => "^",
            Self::Not => "~",
            Self::Shl => "shl",
            Self::Shr => "shr",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Descriptor {
    Always,
    Never,
    Indeterminable,
    Result,
    Flags,
}

impl Descriptor {
    pub(crate) fn resolve(module: Module, name: &str) -> Option<Self> {
        if module != Module::Proof {
            return None;
        }
        Some(match name {
            "Always" => Self::Always,
            "Never" => Self::Never,
            "Indeterminable" => Self::Indeterminable,
            "Result" => Self::Result,
            "Flags" => Self::Flags,
            _ => return None,
        })
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Always => "proof.Always",
            Self::Never => "proof.Never",
            Self::Indeterminable => "proof.Indeterminable",
            Self::Result => "proof.Result",
            Self::Flags => "proof.Flags",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    Literal,
    Type(FoundationType),
    Heap,
    StringCopy,
    CanCopy,
    Bits(BitOp),
}

impl Module {
    pub(crate) fn known(name: &str) -> bool {
        Self::resolve(name).is_some()
            || matches!(
                name,
                "errors"
                    | "testing"
                    | "bytes"
                    | "unicode"
                    | "fmt"
                    | "numbers"
                    | "math"
                    | "random"
                    | "encoding"
                    | "hash"
                    | "json"
                    | "values"
                    | "dynamic"
                    | "collections"
                    | "iter"
                    | "time"
                    | "date"
                    | "calendars"
                    | "channel"
                    | "io"
                    | "path"
                    | "fs"
                    | "env"
                    | "process"
                    | "net"
                    | "tls"
                    | "cli"
                    | "ffi"
            )
    }

    pub(crate) fn resolve(name: &str) -> Option<Self> {
        match name {
            "core" => Some(Self::Core),
            "debug" => Some(Self::Debug),
            "memory" => Some(Self::Memory),
            "strings" => Some(Self::Strings),
            "proof" => Some(Self::Proof),
            "bits" => Some(Self::Bits),
            "tasks" => Some(Self::Tasks),
            _ => None,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Core => "core",
            Self::Debug => "debug",
            Self::Memory => "memory",
            Self::Strings => "strings",
            Self::Proof => "proof",
            Self::Bits => "bits",
            Self::Tasks => "tasks",
        }
    }

    pub(crate) fn partial(self) -> bool {
        matches!(
            self,
            Self::Memory | Self::Strings | Self::Proof | Self::Bits | Self::Tasks
        )
    }

    pub(crate) fn item(self, name: &str) -> Option<Item> {
        match (self, name) {
            (Self::Core, "literal") => Some(Item::Literal),
            (Self::Bits, "and") => Some(Item::Bits(BitOp::And)),
            (Self::Bits, "or") => Some(Item::Bits(BitOp::Or)),
            (Self::Bits, "xor") => Some(Item::Bits(BitOp::Xor)),
            (Self::Bits, "not") => Some(Item::Bits(BitOp::Not)),
            (Self::Bits, "shl") => Some(Item::Bits(BitOp::Shl)),
            (Self::Bits, "shr") => Some(Item::Bits(BitOp::Shr)),
            (Self::Proof, "can_copy") => Some(Item::CanCopy),
            (Self::Memory, "Allocator") => Some(Item::Type(FoundationType::Allocator)),
            (Self::Memory, "AllocationFailure") => {
                Some(Item::Type(FoundationType::AllocationFailure))
            }
            (Self::Memory, "heap") => Some(Item::Heap),
            (Self::Strings, "Owned") => Some(Item::Type(FoundationType::OwnedString)),
            (Self::Strings, "copy") => Some(Item::StringCopy),
            _ => None,
        }
    }
}

impl Item {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Literal => "core.literal",
            Self::Type(ty) => ty.name(),
            Self::Heap => "memory.heap",
            Self::StringCopy => "strings.copy",
            Self::CanCopy => "proof.can_copy",
            Self::Bits(op) => op.name(),
        }
    }
}
