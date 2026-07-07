use crate::function::Function;
use crate::module::Module;

use crate::r#enum::Enum;
use crate::r#impl::Impl;
use crate::r#struct::Struct;
use crate::r#trait::Trait;
use crate::r#type_alias::TypeAlias;

#[derive(Debug, Clone)]
pub enum Item {
    Module(Module),
    Struct(Struct),
    Function(Function),
    Trait(Trait),
    Enum(Enum),
    Impl(Impl),
    Raw(String),
    /// A verbatim string that participates in the sorted-item ordering instead of being hoisted
    /// to the top like [`Item::Raw`]. `sort_key` is the pre-computed `Type::key_for_sorting` of the
    /// name it should sort as, so the string lands in the `{name}-astruct` slot — exactly where a
    /// struct of that name would (see `Scope::raw_sorted`).
    RawSorted {
        sort_key: String,
        val: String,
    },
    TypeAlias(TypeAlias),
}
